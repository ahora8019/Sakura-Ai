//! Tool authorization contracts.

/// A capability that must be explicitly granted before a tool can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionScope {
    ReadFiles,
    WriteFiles,
    ExecuteProcess,
    NetworkAccess,
    PublishExternally,
}

/// The broadest side-effect class a tool may produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideEffect {
    ReadOnly,
    LocalMutation,
    ExternalMutation,
    Destructive,
}

/// Reviewed metadata describing a tool's identity and permission requirements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolDescriptor {
    pub id: String,
    pub version: String,
    pub required_permissions: Vec<PermissionScope>,
    pub side_effect: SideEffect,
}

/// Permissions granted to one bounded tool invocation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolContext {
    pub granted_permissions: Vec<PermissionScope>,
}

/// A failure to authorize or execute a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolError {
    PermissionDenied { missing: PermissionScope },
    ExecutionFailed { code: String },
}

/// A statically typed tool contract.
///
/// Associated input/output types avoid forcing a serialization format before
/// the runtime and plugin boundary are designed.
pub trait Tool {
    type Input;
    type Output;

    fn descriptor(&self) -> ToolDescriptor;

    fn execute(&self, input: Self::Input, context: &ToolContext)
        -> Result<Self::Output, ToolError>;
}

/// Authorizes a tool against the invocation context before calling it.
///
/// Tool metadata must come from a reviewed/registered tool implementation.
/// This gate does not replace process isolation or validation of tool output.
pub fn execute_tool<T: Tool>(
    tool: &T,
    input: T::Input,
    context: &ToolContext,
) -> Result<T::Output, ToolError> {
    let descriptor = tool.descriptor();

    if let Some(missing) = descriptor
        .required_permissions
        .iter()
        .copied()
        .find(|permission| !context.granted_permissions.contains(permission))
    {
        return Err(ToolError::PermissionDenied { missing });
    }

    tool.execute(input, context)
}

#[cfg(test)]
mod tool_contract_tests {
    use std::cell::Cell;

    use super::{
        execute_tool, PermissionScope, SideEffect, Tool, ToolContext, ToolDescriptor, ToolError,
    };

    struct EchoTool {
        executed: Cell<bool>,
        required_permissions: Vec<PermissionScope>,
    }

    impl Tool for EchoTool {
        type Input = String;
        type Output = String;

        fn descriptor(&self) -> ToolDescriptor {
            ToolDescriptor {
                id: "test.echo".to_owned(),
                version: "0.1.0".to_owned(),
                required_permissions: self.required_permissions.clone(),
                side_effect: SideEffect::ReadOnly,
            }
        }

        fn execute(
            &self,
            input: Self::Input,
            _context: &ToolContext,
        ) -> Result<Self::Output, ToolError> {
            self.executed.set(true);
            Ok(input)
        }
    }

    #[test]
    fn tool_is_not_invoked_when_any_required_permission_is_missing() {
        let tool = EchoTool {
            executed: Cell::new(false),
            required_permissions: vec![PermissionScope::ReadFiles, PermissionScope::ExecuteProcess],
        };
        let context = ToolContext {
            granted_permissions: vec![PermissionScope::ReadFiles],
        };

        let result = execute_tool(&tool, "payload".to_owned(), &context);

        assert_eq!(
            result,
            Err(ToolError::PermissionDenied {
                missing: PermissionScope::ExecuteProcess,
            })
        );
        assert!(!tool.executed.get());
    }

    #[test]
    fn tool_runs_when_all_required_permissions_are_granted() {
        let tool = EchoTool {
            executed: Cell::new(false),
            required_permissions: vec![PermissionScope::ReadFiles],
        };
        let context = ToolContext {
            granted_permissions: vec![PermissionScope::ReadFiles],
        };

        let result = execute_tool(&tool, "payload".to_owned(), &context);

        assert_eq!(result, Ok("payload".to_owned()));
        assert!(tool.executed.get());
    }

    #[test]
    fn tool_without_required_permissions_can_run_with_empty_context() {
        let tool = EchoTool {
            executed: Cell::new(false),
            required_permissions: Vec::new(),
        };
        let context = ToolContext {
            granted_permissions: Vec::new(),
        };

        let result = execute_tool(&tool, "payload".to_owned(), &context);

        assert_eq!(result, Ok("payload".to_owned()));
        assert!(tool.executed.get());
    }
}
