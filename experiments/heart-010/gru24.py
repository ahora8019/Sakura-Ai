#!/usr/bin/env python3
"""Dependency-free reference port of Sakura HEART-008 GRU-24."""
import math
import time

VOCAB, TOK_EMB, TASK_EMB, HIDDEN, CLASSES = 16, 4, 2, 24, 8
INPUT = TOK_EMB + TASK_EMB + 1
TOKEN_START = 0
TASK_START = VOCAB * TOK_EMB
WZ = TASK_START + 3 * TASK_EMB
WI, WH = INPUT * HIDDEN, HIDDEN * HIDDEN
UZ, BZ = WZ + WI, WZ + WI + WH
WR, UR, BR = BZ + HIDDEN, BZ + HIDDEN + WI, BZ + HIDDEN + WI + WH
WN, UN, BN = BR + HIDDEN, BR + HIDDEN + WI, BR + HIDDEN + WI + WH
WO, BO = BN + HIDDEN, BN + HIDDEN + HIDDEN * CLASSES
PARAMS = BO + CLASSES
assert PARAMS == 2574

MASK = (1 << 64) - 1
class SplitMix64:
    def __init__(self, seed):
        self.state = (seed ^ 0xD1B54A32D192ED03) & MASK
    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return (z ^ (z >> 31)) & MASK
    def symmetric(self, bound):
        unit = (self.next() >> 11) / float(1 << 53)
        return (unit * 2.0 - 1.0) * bound

def target(task, seq):
    if task == 0: return sum(seq) % 8
    if task == 1: return sum(v if i % 2 == 0 else -v for i, v in enumerate(seq)) % 8
    state = 1
    for i, value in enumerate(seq): state = (state * (value + 1) + i) % 8
    return state

def make_rows():
    rows = []
    for i in range(24):
        task = i % 3
        length = 3 + (i % 6)
        seq = [((i * 7 + j * 11 + task * 3) ^ (j * 5)) % VOCAB for j in range(length)]
        rows.append((task, seq, target(task, seq)))
    return rows

class Gru24:
    def __init__(self, seed=42, learning_rate=3e-3, weight_decay=1e-2):
        self.lr, self.wd, self.steps = learning_rate, weight_decay, 0
        self.p = [0.0] * PARAMS
        self.m = [0.0] * PARAMS
        self.v = [0.0] * PARAMS
        rng = SplitMix64(seed)
        for i in range(TASK_START): self.p[i] = rng.symmetric(0.15)
        for i in range(TASK_START, WZ): self.p[i] = rng.symmetric(0.15)
        for start, fan_in, fan_out, count in (
            (WZ, INPUT, HIDDEN, WI), (UZ, HIDDEN, HIDDEN, WH),
            (WR, INPUT, HIDDEN, WI), (UR, HIDDEN, HIDDEN, WH),
            (WN, INPUT, HIDDEN, WI), (UN, HIDDEN, HIDDEN, WH),
            (WO, HIDDEN, CLASSES, HIDDEN * CLASSES),
        ):
            limit = math.sqrt(6.0 / (fan_in + fan_out))
            for i in range(start, start + count): self.p[i] = rng.symmetric(limit)

    def _gate(self, x, prev, wi, wh, bias, sigmoid):
        out = [0.0] * HIDDEN
        for j in range(HIDDEN):
            value = self.p[bias+j]
            for i in range(INPUT): value += x[i] * self.p[wi+i*HIDDEN+j]
            for i in range(HIDDEN): value += prev[i] * self.p[wh+i*HIDDEN+j]
            if sigmoid:
                out[j] = 1.0/(1.0+math.exp(-value)) if value >= 0 else math.exp(value)/(1.0+math.exp(value))
            else: out[j] = math.tanh(value)
        return out

    def _forward(self, row):
        task, symbols, wanted = row
        if task not in range(3) or not 3 <= len(symbols) <= 8 or any(x not in range(16) for x in symbols) or wanted not in range(8):
            raise ValueError("invalid GRU-24 example")
        state = [0.0] * HIDDEN
        caches = []
        for pos, token in enumerate(symbols):
            x = self.p[token* TOK_EMB:token*TOK_EMB+TOK_EMB] + self.p[TASK_START+task*TASK_EMB:TASK_START+(task+1)*TASK_EMB] + ([1.0 if pos%2==0 else -1.0])
            prev = state[:]
            z = self._gate(x, prev, WZ, UZ, BZ, True)
            r = self._gate(x, prev, WR, UR, BR, True)
            reset_state = [r[i]*prev[i] for i in range(HIDDEN)]
            n = [0.0]*HIDDEN
            for j in range(HIDDEN):
                value = self.p[BN+j]
                for i in range(INPUT): value += x[i]*self.p[WN+i*HIDDEN+j]
                for i in range(HIDDEN): value += reset_state[i]*self.p[UN+i*HIDDEN+j]
                n[j] = math.tanh(value)
            state = [(1-z[i])*prev[i]+z[i]*n[i] for i in range(HIDDEN)]
            caches.append((x,prev,z,r,n,state[:],token))
        logits = []
        for c in range(CLASSES):
            value = self.p[BO+c]
            for h in range(HIDDEN): value += state[h]*self.p[WO+h*CLASSES+c]
            logits.append(value)
        return logits, caches

    def probabilities(self, row):
        logits, _ = self._forward(row)
        top = max(logits)
        exps = [math.exp(v-top) for v in logits]
        total = sum(exps)
        return [v/total for v in exps]

    def _loss_grad(self, row):
        logits, caches = self._forward(row)
        top = max(logits)
        exps = [math.exp(v-top) for v in logits]
        total = sum(exps)
        probs = [v/total for v in exps]
        loss = top + math.log(total) - logits[row[2]]
        probs[row[2]] -= 1.0
        g = [0.0]*PARAMS
        dh = [0.0]*HIDDEN
        final = caches[-1][5]
        for c in range(CLASSES):
            g[BO+c] += probs[c]
            for h in range(HIDDEN):
                g[WO+h*CLASSES+c] += final[h]*probs[c]
                dh[h] += self.p[WO+h*CLASSES+c]*probs[c]
        task = row[0]
        for x, prev, z, r, n, state, token in reversed(caches):
            dprev, dzp, drp, dnp, drs = ([0.0]*HIDDEN for _ in range(5))
            for h in range(HIDDEN):
                dc = dh[h]*z[h]
                dzp[h] = dh[h]*(n[h]-prev[h])*z[h]*(1-z[h])
                dprev[h] = dh[h]*(1-z[h])
                dnp[h] = dc*(1-n[h]*n[h])
            for h in range(HIDDEN):
                g[BN+h] += dnp[h]
                for i in range(INPUT): g[WN+i*HIDDEN+h] += x[i]*dnp[h]
                for rec in range(HIDDEN):
                    g[UN+rec*HIDDEN+h] += r[rec]*prev[rec]*dnp[h]
                    drs[rec] += self.p[UN+rec*HIDDEN+h]*dnp[h]
            for rec in range(HIDDEN):
                dreset = drs[rec]*prev[rec]
                dprev[rec] += drs[rec]*r[rec]
                drp[rec] = dreset*r[rec]*(1-r[rec])
            for h in range(HIDDEN):
                g[BZ+h] += dzp[h]; g[BR+h] += drp[h]
                for i in range(INPUT):
                    g[WZ+i*HIDDEN+h] += x[i]*dzp[h]
                    g[WR+i*HIDDEN+h] += x[i]*drp[h]
                for rec in range(HIDDEN):
                    g[UZ+rec*HIDDEN+h] += prev[rec]*dzp[h]
                    g[UR+rec*HIDDEN+h] += prev[rec]*drp[h]
                    dprev[rec] += self.p[UZ+rec*HIDDEN+h]*dzp[h] + self.p[UR+rec*HIDDEN+h]*drp[h]
            toff = token*TOK_EMB
            for i in range(TOK_EMB):
                for h in range(HIDDEN):
                    g[toff+i] += self.p[WZ+i*HIDDEN+h]*dzp[h] + self.p[WR+i*HIDDEN+h]*drp[h] + self.p[WN+i*HIDDEN+h]*dnp[h]
            taskoff = TASK_START+task*TASK_EMB
            for i in range(TASK_EMB):
                ii = TOK_EMB+i
                for h in range(HIDDEN):
                    g[taskoff+i] += self.p[WZ+ii*HIDDEN+h]*dzp[h] + self.p[WR+ii*HIDDEN+h]*drp[h] + self.p[WN+ii*HIDDEN+h]*dnp[h]
            dh = dprev
        return loss, g

    def train_batch(self, rows):
        if not rows: raise ValueError("empty batch")
        grad = [0.0]*PARAMS
        for row in rows:
            _, sample = self._loss_grad(row)
            for i, value in enumerate(sample): grad[i] += value
        scale = 1.0/len(rows)
        grad = [x*scale for x in grad]
        norm = math.sqrt(sum(x*x for x in grad))
        if norm > 1.0: grad = [x/norm for x in grad]
        self.steps += 1
        correction1 = 1.0-0.9**self.steps
        correction2 = 1.0-0.999**self.steps
        for i, value in enumerate(grad):
            self.m[i] = 0.9*self.m[i]+0.1*value
            self.v[i] = 0.999*self.v[i]+0.001*value*value
            first, second = self.m[i]/correction1, self.v[i]/correction2
            self.p[i] -= self.lr*first/(math.sqrt(second)+1e-8)
            is_weight = (0 <= i < WZ) or (WZ <= i < BZ) or (WR <= i < BR) or (WN <= i < BN) or (WO <= i < BO)
            if is_weight: self.p[i] *= 1.0-self.lr*self.wd

def main():
    rows = make_rows()
    model = Gru24(42)
    # Warm-up both paths before timing.
    for row in rows[:4]: model.probabilities(row)
    infer_n = 2000
    start = time.perf_counter()
    checksum = 0.0
    for i in range(infer_n): checksum += model.probabilities(rows[i % len(rows)])[i % CLASSES]
    infer_s = time.perf_counter()-start
    train_steps, batch_size = 12, 8
    start = time.perf_counter()
    for step in range(train_steps):
        batch = [rows[(step*batch_size+j) % len(rows)] for j in range(batch_size)]
        model.train_batch(batch)
    train_s = time.perf_counter()-start
    print(f"language=python implementation=pure-python parameters={PARAMS}")
    print(f"inference_calls={infer_n} inference_seconds={infer_s:.6f} inference_per_second={infer_n/infer_s:.2f} checksum={checksum:.12f}")
    print(f"training_steps={train_steps} batch_size={batch_size} examples={train_steps*batch_size} training_seconds={train_s:.6f} updates_per_second={train_steps/train_s:.4f}")
    print(f"final_probe_probability={model.probabilities(rows[0])[0]:.12f}")

if __name__ == "__main__": main()
