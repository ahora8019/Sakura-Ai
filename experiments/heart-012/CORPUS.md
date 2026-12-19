# HEART-012 Public Documentation Corpus

## Scope and provenance

This corpus contains public documentation from two upstream repositories. The original source set is **36 files** totaling **479,186 bytes** before section splitting.

### Python Tutorial

- Repository: [python/cpython](https://github.com/python/cpython)
- Pinned revision: `f4502dd5253232a41af6d4d45d400dc089aa27ee`
- Source directory: `Doc/tutorial/`
- Source files: **17**
- Original source bytes: **267,911**
- License: **PSF License Version 2**. Documentation examples are additionally identified as **Zero-Clause BSD** where applicable.
- Attribution: Python Software Foundation and the CPython documentation contributors. Source content is reproduced from the pinned CPython revision; see the upstream repository's LICENSE and documentation licensing notices.

### The Rust Programming Language (The Rust Book)

- Repository: [rust-lang/book](https://github.com/rust-lang/book)
- Pinned revision: `c976903459e37407cfa6964530ea3469957b3549`
- Source directory: `src/`, chapters 1–5 (`ch01` through `ch05`)
- Source files: **19**
- Original source bytes: **211,275**
- License: **MIT OR Apache-2.0**
- Attribution: The Rust Project and the Rust Book contributors. Source content is reproduced from the pinned rust-lang/book revision under its dual license.

## Corpus output

- Corpus identifier: `heart-012-public-docs`
- Final manifest documents: **277**
- Final text documents: **277**
- Final corpus file bytes: **478,938**
- File format: UTF-8 `.txt`; original Markdown and reStructuredText markup is retained.
- Manifest: `manifest.json`
- Corpus root: `corpus/`

The output byte total is the exact sum of the corpus files in this build. Splitting and merging below preserve source text bytes; they change document boundaries, not source content.

## Splitting and document identity

The corpus is segmented using source structure rather than arbitrary character slicing:

1. Markdown uses heading levels H2/H3 as section boundaries.
2. reStructuredText uses its section-heading hierarchy.
3. Paragraphs remain with their associated headings.
4. Fenced and indented code blocks are kept whole.
5. Sections below 500 characters are merged with a logically adjacent section when the short fragment is an artificial cut; naturally short complete sections or fragments remain separate.
6. Sections above 3,000 characters are split only at paragraph or complete code-block boundaries.
7. The target range is 500–3,000 characters per document, not a hard constraint where preserving a complete semantic unit requires an exception.

Document IDs use the stable source-family prefixes `python-XXX` and `rust-XXX`. The corresponding corpus paths are `python-tutorial/doc-XXX.txt` and `rust-book/doc-XXX.txt`. Manifest `source_uri` values point to the exact upstream file at its pinned commit SHA.

### Size exceptions and adjustments

The initial split produced 22 files below 500 bytes. **21 are retained** because each carries a complete short paragraph, code example, chapter introduction, summary, footnote, or other source-structured unit. They are not padded or merged across unrelated section boundaries.

Naturally short files retained (21):

- Python: `doc-012`, `doc-041`, `doc-045`, `doc-062`, `doc-075`, `doc-083`, `doc-090`, `doc-099`, `doc-113`, `doc-119`, `doc-124`, `doc-134`, `doc-161`.
- Rust: `doc-001`, `doc-033`, `doc-035`, `doc-042`, `doc-049`, `doc-060`, `doc-069`, `doc-071`.

One undersized file was an artificial split: Python `doc-107` contained only the `tut-argpassing` anchor. That anchor is joined to the following Argument Passing section in `doc-108`, preserving the anchor immediately before its section heading. This removes one standalone document without dropping bytes.

The initial oversized file was Rust `doc-073` (3,983 bytes). It is split into two documents at a paragraph boundary; the original heading and complete Markdown blockquote structure are preserved. No code block is divided.

After these adjustments the corpus contains **277 documents** and **478,938 bytes**.

## Reproducibility

To reproduce the corpus:

1. Check out CPython at `f4502dd5253232a41af6d4d45d400dc089aa27ee` and use the 17 RST files under `Doc/tutorial/`.
2. Check out rust-lang/book at `c976903459e37407cfa6964530ea3469957b3549` and use the 19 Markdown files in chapters 1–5.
3. Apply the heading-based segmentation rules above, retaining markup and complete code blocks.
4. Apply the documented short-fragment merge and oversized-section paragraph split.
5. Recompute each output file's SHA-256 over its exact UTF-8 bytes and record it in `manifest.json`.

The manifest is the integrity contract consumed by the M5d-b corpus loader. It contains document identity, relative path, pinned source URI, license reference, and exact-byte SHA-256. The loader verifies every file's checksum before corpus use.

## License and attribution notices

Python tutorial material remains subject to the PSF License Version 2, with Zero-Clause BSD applying to documentation examples where designated by the upstream project. Rust Book material is made available under either the MIT License or Apache License, Version 2.0. These notices identify upstream licensing; they do not relicense the upstream works. Consult the respective pinned repositories for the complete license texts and notices.
