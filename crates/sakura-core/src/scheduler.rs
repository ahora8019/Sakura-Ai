//! Bounded FIFO task scheduler with explicit backpressure and lifecycle control.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::worker_request::WorkerRequest;
use crate::{ConfigError, RuntimeConfig, TaskError, TaskRecord};

/// Coordinates queued and active tasks without spawning threads or processes.
/// A host runtime owns worker execution and calls the lifecycle methods below.
#[derive(Debug)]
pub struct Scheduler {
    config: RuntimeConfig,
    max_queued_tasks: usize,
    queue: VecDeque<String>,
    active: BTreeSet<String>,
    tasks: BTreeMap<String, TaskRecord>,
    work_requests: BTreeMap<String, WorkerRequest>,
    dependencies: BTreeMap<String, Vec<String>>,
}

impl Scheduler {
    /// Construct a scheduler after validating runtime limits.
    pub fn new(config: RuntimeConfig, max_queued_tasks: usize) -> Result<Self, SchedulerError> {
        config.validate().map_err(SchedulerError::InvalidConfig)?;
        if max_queued_tasks == 0 {
            return Err(SchedulerError::ZeroQueueCapacity);
        }

        Ok(Self {
            config,
            max_queued_tasks,
            queue: VecDeque::new(),
            active: BTreeSet::new(),
            tasks: BTreeMap::new(),
            work_requests: BTreeMap::new(),
            dependencies: BTreeMap::new(),
        })
    }

    /// Accept a task without assigning a worker request.
    pub fn submit(&mut self, task: TaskRecord) -> Result<(), SchedulerError> {
        self.submit_inner(task, None)
    }

    /// Atomically accept a complete batch of tasks and their worker requests.
    ///
    /// The scheduler is unchanged if capacity, identity, or lifecycle validation
    /// rejects any member of the batch.
    pub fn submit_work_batch(
        &mut self,
        items: Vec<(TaskRecord, WorkerRequest)>,
    ) -> Result<(), SchedulerError> {
        self.submit_work_batch_with_dependencies(items, BTreeMap::new())
    }

    /// Atomically submit a batch with prerequisite task IDs.
    pub(crate) fn submit_work_batch_with_dependencies(
        &mut self,
        items: Vec<(TaskRecord, WorkerRequest)>,
        dependencies: BTreeMap<String, Vec<String>>,
    ) -> Result<(), SchedulerError> {
        let batch_ids: BTreeSet<String> =
            items.iter().map(|(task, _)| task.id().to_owned()).collect();
        for (task_id, prerequisites) in &dependencies {
            if !batch_ids.contains(task_id) {
                return Err(SchedulerError::InvalidDependency {
                    task_id: task_id.clone(),
                });
            }
            let mut seen = BTreeSet::new();
            for prerequisite in prerequisites {
                if !batch_ids.contains(prerequisite)
                    || prerequisite == task_id
                    || !seen.insert(prerequisite)
                {
                    return Err(SchedulerError::InvalidDependency {
                        task_id: task_id.clone(),
                    });
                }
            }
        }

        let available = self.max_queued_tasks.saturating_sub(self.queue.len());
        if items.len() > available {
            return Err(SchedulerError::BatchQueueFull {
                requested: items.len(),
                available,
            });
        }

        let mut seen = BTreeSet::new();
        let mut staged = Vec::with_capacity(items.len());
        for (mut task, request) in items {
            let id = task.id().to_owned();
            if self.tasks.contains_key(&id) || !seen.insert(id.clone()) {
                return Err(SchedulerError::DuplicateTaskId { id });
            }
            task.queue("accepted as part of an agent plan")
                .map_err(SchedulerError::Task)?;
            staged.push((id, task, request));
        }

        for (id, task, request) in staged {
            self.queue.push_back(id.clone());
            self.tasks.insert(id.clone(), task);
            self.work_requests.insert(id, request);
        }
        self.dependencies.extend(dependencies);
        Ok(())
    }

    /// Accept a task together with the capability and input required by a worker.
    pub fn submit_work(
        &mut self,
        task: TaskRecord,
        request: WorkerRequest,
    ) -> Result<(), SchedulerError> {
        self.submit_inner(task, Some(request))
    }

    fn submit_inner(
        &mut self,
        mut task: TaskRecord,
        request: Option<WorkerRequest>,
    ) -> Result<(), SchedulerError> {
        let id = task.id().to_owned();
        if self.tasks.contains_key(&id) {
            return Err(SchedulerError::DuplicateTaskId { id });
        }
        if self.queue.len() >= self.max_queued_tasks {
            return Err(SchedulerError::QueueFull { task, request });
        }

        task.queue("accepted by scheduler")
            .map_err(SchedulerError::Task)?;
        self.queue.push_back(id.clone());
        self.tasks.insert(id.clone(), task);
        if let Some(request) = request {
            self.work_requests.insert(id, request);
        }
        Ok(())
    }

    /// Return the immutable worker request attached to a task, if present.
    #[must_use]
    pub fn work_request(&self, id: &str) -> Option<&WorkerRequest> {
        self.work_requests.get(id)
    }

    /// Start queued tasks in FIFO order until the configured active limit is met.
    /// Returned IDs are leases for the host to hand to its worker executor.
    pub fn dispatch_ready(&mut self) -> Vec<String> {
        let mut dispatched = Vec::new();
        let scan_count = self.queue.len();
        for _ in 0..scan_count {
            if self.active.len() >= self.config.max_concurrent_tasks {
                break;
            }
            let Some(id) = self.queue.pop_front() else {
                break;
            };
            let ready = self.dependencies.get(&id).map_or(true, |prerequisites| {
                prerequisites.iter().all(|prerequisite| {
                    self.tasks
                        .get(prerequisite)
                        .is_some_and(|task| task.status() == crate::TaskStatus::Completed)
                })
            });
            if !ready {
                self.queue.push_back(id);
                continue;
            }
            let Some(task) = self.tasks.get_mut(&id) else {
                continue;
            };
            if task
                .start("all dependencies completed; dispatched by scheduler")
                .is_ok()
            {
                self.active.insert(id.clone());
                dispatched.push(id);
            }
        }
        dispatched
    }

    /// Fail queued tasks whose prerequisite has failed or been cancelled.
    /// Returned IDs should be emitted as TaskFailed audit events by the executor.
    pub fn fail_blocked_dependencies(&mut self) -> Vec<String> {
        let mut all_blocked = Vec::new();

        loop {
            let newly_blocked: Vec<String> = self
                .queue
                .iter()
                .filter_map(|id| {
                    let failed = self.dependencies.get(id).is_some_and(|prerequisites| {
                        prerequisites.iter().any(|prerequisite| {
                            self.tasks.get(prerequisite).is_some_and(|task| {
                                matches!(
                                    task.status(),
                                    crate::TaskStatus::Failed | crate::TaskStatus::Cancelled
                                )
                            })
                        })
                    });
                    failed.then(|| id.clone())
                })
                .collect();

            if newly_blocked.is_empty() {
                break;
            }

            for id in newly_blocked {
                let _ = self.fail_queued(&id, "dependency failed or was cancelled");
                all_blocked.push(id);
            }
        }

        all_blocked
    }

    /// Return only queued tasks whose prerequisites have all completed.
    #[must_use]
    pub fn ready_queued_task_ids(&self) -> Vec<String> {
        self.queue
            .iter()
            .filter(|id| {
                self.dependencies.get(*id).map_or(true, |prerequisites| {
                    prerequisites.iter().all(|prerequisite| {
                        self.tasks
                            .get(prerequisite)
                            .is_some_and(|task| task.status() == crate::TaskStatus::Completed)
                    })
                })
            })
            .cloned()
            .collect()
    }

    /// Return queued task IDs in FIFO order without leasing them.
    #[must_use]
    pub fn queued_task_ids(&self) -> Vec<String> {
        self.queue.iter().cloned().collect()
    }

    /// Return the number of execution slots currently available.
    #[must_use]
    pub fn available_slots(&self) -> usize {
        self.config
            .max_concurrent_tasks
            .saturating_sub(self.active.len())
    }

    /// Fail a queued task before it is ever leased to a worker.
    pub fn fail_queued(
        &mut self,
        id: &str,
        reason: impl Into<String>,
    ) -> Result<(), SchedulerError> {
        self.ensure_queued(id)?;
        self.tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?
            .fail(reason)
            .map_err(SchedulerError::Task)?;
        self.queue.retain(|queued_id| queued_id != id);
        Ok(())
    }

    /// Pause a queued task for confirmation without acquiring an execution slot.
    pub fn request_confirmation_queued(
        &mut self,
        id: &str,
        reason: impl Into<String>,
    ) -> Result<(), SchedulerError> {
        self.ensure_queued(id)?;
        self.tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?
            .request_confirmation(reason)
            .map_err(SchedulerError::Task)?;
        self.queue.retain(|queued_id| queued_id != id);
        Ok(())
    }

    /// Consume one execution step for an active task.
    pub fn consume_step(&mut self, id: &str) -> Result<(), SchedulerError> {
        self.ensure_active(id)?;
        self.tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?
            .consume_step()
            .map_err(SchedulerError::Task)
    }

    /// Mark an active task complete and release its execution slot.
    pub fn complete(&mut self, id: &str, reason: impl Into<String>) -> Result<(), SchedulerError> {
        self.ensure_active(id)?;
        self.tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?
            .complete(reason)
            .map_err(SchedulerError::Task)?;
        self.active.remove(id);
        Ok(())
    }

    /// Mark an active task failed and release its execution slot.
    pub fn fail(&mut self, id: &str, reason: impl Into<String>) -> Result<(), SchedulerError> {
        self.ensure_active(id)?;
        self.tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?
            .fail(reason)
            .map_err(SchedulerError::Task)?;
        self.active.remove(id);
        Ok(())
    }

    /// Pause an active task for confirmation and release its execution slot.
    pub fn request_confirmation(
        &mut self,
        id: &str,
        reason: impl Into<String>,
    ) -> Result<(), SchedulerError> {
        self.ensure_active(id)?;
        self.tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?
            .request_confirmation(reason)
            .map_err(SchedulerError::Task)?;
        self.active.remove(id);
        Ok(())
    }

    /// Resume a confirmation-paused task if an execution slot is available.
    pub fn resume(&mut self, id: &str, reason: impl Into<String>) -> Result<(), SchedulerError> {
        if self.active.len() >= self.config.max_concurrent_tasks {
            return Err(SchedulerError::CapacityFull);
        }
        let task = self
            .tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?;
        task.resume(reason).map_err(SchedulerError::Task)?;
        self.active.insert(id.to_owned());
        Ok(())
    }

    /// Cancel a created/queued/running/paused task and release any queue or slot.
    pub fn cancel(&mut self, id: &str, reason: impl Into<String>) -> Result<(), SchedulerError> {
        let task = self
            .tasks
            .get_mut(id)
            .ok_or_else(|| SchedulerError::UnknownTask { id: id.to_owned() })?;
        task.cancel(reason).map_err(SchedulerError::Task)?;
        self.queue.retain(|queued_id| queued_id != id);
        self.active.remove(id);
        Ok(())
    }

    /// Inspect a task record, including terminal records and its audit history.
    #[must_use]
    pub fn task(&self, id: &str) -> Option<&TaskRecord> {
        self.tasks.get(id)
    }

    #[must_use]
    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    #[must_use]
    pub fn queued_count(&self) -> usize {
        self.queue.len()
    }

    #[must_use]
    pub const fn max_concurrent_tasks(&self) -> usize {
        self.config.max_concurrent_tasks
    }

    #[must_use]
    pub const fn max_queued_tasks(&self) -> usize {
        self.max_queued_tasks
    }

    fn ensure_queued(&self, id: &str) -> Result<(), SchedulerError> {
        if !self.tasks.contains_key(id) {
            return Err(SchedulerError::UnknownTask { id: id.to_owned() });
        }
        if !self.queue.iter().any(|queued_id| queued_id == id) {
            return Err(SchedulerError::TaskNotQueued { id: id.to_owned() });
        }
        Ok(())
    }

    fn ensure_active(&self, id: &str) -> Result<(), SchedulerError> {
        if !self.tasks.contains_key(id) {
            return Err(SchedulerError::UnknownTask { id: id.to_owned() });
        }
        if !self.active.contains(id) {
            return Err(SchedulerError::TaskNotActive { id: id.to_owned() });
        }
        Ok(())
    }
}

/// Stable scheduler failures. Queue overflow returns ownership of the rejected task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulerError {
    InvalidConfig(ConfigError),
    ZeroQueueCapacity,
    QueueFull {
        task: TaskRecord,
        request: Option<WorkerRequest>,
    },
    BatchQueueFull {
        requested: usize,
        available: usize,
    },
    DuplicateTaskId {
        id: String,
    },
    InvalidDependency {
        task_id: String,
    },
    CapacityFull,
    UnknownTask {
        id: String,
    },
    TaskNotActive {
        id: String,
    },
    TaskNotQueued {
        id: String,
    },
    Task(TaskError),
}

impl SchedulerError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidConfig(error) => error.code(),
            Self::ZeroQueueCapacity => "scheduler.zero_queue_capacity",
            Self::QueueFull { .. } => "scheduler.queue_full",
            Self::BatchQueueFull { .. } => "scheduler.batch_queue_full",
            Self::DuplicateTaskId { .. } => "scheduler.duplicate_task_id",
            Self::InvalidDependency { .. } => "scheduler.invalid_dependency",
            Self::CapacityFull => "scheduler.capacity_full",
            Self::UnknownTask { .. } => "scheduler.unknown_task",
            Self::TaskNotActive { .. } => "scheduler.task_not_active",
            Self::TaskNotQueued { .. } => "scheduler.task_not_queued",
            Self::Task(error) => error.code(),
        }
    }

    /// Recover the task rejected by queue backpressure, if this is that error.
    #[must_use]
    pub fn into_task(self) -> Option<TaskRecord> {
        self.into_parts().map(|(task, _request)| task)
    }

    /// Recover both the rejected task and its optional worker input.
    #[must_use]
    pub fn into_parts(self) -> Option<(TaskRecord, Option<WorkerRequest>)> {
        match self {
            Self::QueueFull { task, request } => Some((task, request)),
            _ => None,
        }
    }
}
