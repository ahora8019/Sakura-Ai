//! Deterministic task state machine and in-memory audit trail.

/// Lifecycle state of one bounded unit of work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Created,
    Queued,
    Running,
    AwaitingConfirmation,
    Completed,
    Failed,
    Cancelled,
}

impl TaskStatus {
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// One immutable state transition in a task's audit history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskEvent {
    pub sequence: u64,
    pub from: TaskStatus,
    pub to: TaskStatus,
    pub reason: String,
}

/// A task with explicit lifecycle, step budget, and ordered transition events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRecord {
    id: String,
    status: TaskStatus,
    max_steps: u32,
    steps_used: u32,
    events: Vec<TaskEvent>,
}

impl TaskRecord {
    pub fn new(id: impl Into<String>, max_steps: u32) -> Result<Self, TaskError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(TaskError::EmptyId);
        }
        if max_steps == 0 {
            return Err(TaskError::ZeroStepBudget);
        }

        Ok(Self {
            id,
            status: TaskStatus::Created,
            max_steps,
            steps_used: 0,
            events: Vec::new(),
        })
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub const fn status(&self) -> TaskStatus {
        self.status
    }

    #[must_use]
    pub const fn steps_used(&self) -> u32 {
        self.steps_used
    }

    #[must_use]
    pub const fn step_budget(&self) -> u32 {
        self.max_steps
    }

    #[must_use]
    pub fn events(&self) -> &[TaskEvent] {
        &self.events
    }

    pub fn queue(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::Queued, reason)
    }

    pub fn start(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::Running, reason)
    }

    pub fn request_confirmation(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::AwaitingConfirmation, reason)
    }

    pub fn resume(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::Running, reason)
    }

    pub fn complete(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::Completed, reason)
    }

    pub fn fail(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::Failed, reason)
    }

    pub fn cancel(&mut self, reason: impl Into<String>) -> Result<(), TaskError> {
        self.transition(TaskStatus::Cancelled, reason)
    }

    /// Consume one unit of work. A failed budget check never increments usage.
    pub fn consume_step(&mut self) -> Result<(), TaskError> {
        if self.status != TaskStatus::Running {
            return Err(TaskError::NotRunning);
        }
        if self.steps_used >= self.max_steps {
            return Err(TaskError::StepBudgetExceeded {
                limit: self.max_steps,
            });
        }
        self.steps_used += 1;
        Ok(())
    }

    fn transition(&mut self, next: TaskStatus, reason: impl Into<String>) -> Result<(), TaskError> {
        let allowed = match self.status {
            TaskStatus::Created => matches!(next, TaskStatus::Queued | TaskStatus::Cancelled),
            TaskStatus::Queued => {
                matches!(
                    next,
                    TaskStatus::Running | TaskStatus::Failed | TaskStatus::Cancelled
                )
            }
            TaskStatus::Running => matches!(
                next,
                TaskStatus::AwaitingConfirmation
                    | TaskStatus::Completed
                    | TaskStatus::Failed
                    | TaskStatus::Cancelled
            ),
            TaskStatus::AwaitingConfirmation => {
                matches!(
                    next,
                    TaskStatus::Running | TaskStatus::Failed | TaskStatus::Cancelled
                )
            }
            TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled => false,
        };

        if !allowed {
            return Err(TaskError::InvalidTransition {
                from: self.status,
                to: next,
            });
        }

        let sequence = u64::try_from(self.events.len())
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        self.events.push(TaskEvent {
            sequence,
            from: self.status,
            to: next,
            reason: reason.into(),
        });
        self.status = next;
        Ok(())
    }
}

/// A rejected task operation with a stable error code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskError {
    EmptyId,
    ZeroStepBudget,
    InvalidTransition { from: TaskStatus, to: TaskStatus },
    NotRunning,
    StepBudgetExceeded { limit: u32 },
}

impl TaskError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyId => "task.empty_id",
            Self::ZeroStepBudget => "task.zero_step_budget",
            Self::InvalidTransition { .. } => "task.invalid_transition",
            Self::NotRunning => "task.not_running",
            Self::StepBudgetExceeded { .. } => "task.step_budget_exceeded",
        }
    }
}

impl std::fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for TaskError {}
