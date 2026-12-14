use sakura_core::integration::{
    BoundaryError, BoundaryErrorCode, BudgetLimits, CancellationToken, ComponentId,
    ConfirmationBinding, ContractVersion, Provenance, RequestEnvelope, ResponseEnvelope,
};

fn budget() -> BudgetLimits {
    BudgetLimits {
        max_input_bytes: 4096,
        max_context_tokens: 1024,
        max_output_tokens: 256,
        max_actions: 8,
        max_wall_time_ms: 10_000,
        max_memory_bytes: 16 * 1024 * 1024,
    }
}

fn request() -> RequestEnvelope<serde_json::Value> {
    RequestEnvelope {
        contract_version: ContractVersion::new(1, 0),
        request_id: "req-1".into(),
        session_id: "session-1".into(),
        trace_id: "trace-1".into(),
        parent_request_id: None,
        source_component: ComponentId::new("core").unwrap(),
        target_component: ComponentId::new("model").unwrap(),
        capability_id: "model.infer".into(),
        deadline_unix_ms: Some(50_000),
        budget: budget(),
        payload: serde_json::json!({"tokens":[1,2,3]}),
    }
}

#[test]
fn contract_versions_accept_same_major_supported_minor_range() {
    let current = ContractVersion::new(1, 2);
    assert!(current.is_compatible_with(ContractVersion::new(1, 0), ContractVersion::new(1, 3)));
    assert!(!current.is_compatible_with(ContractVersion::new(2, 0), ContractVersion::new(2, 3)));
}

#[test]
fn request_validation_rejects_empty_identity_and_capability() {
    let mut invalid = request();
    invalid.request_id.clear();
    assert_eq!(
        invalid.validate().unwrap_err().code,
        BoundaryErrorCode::InvalidInput
    );

    let mut invalid = request();
    invalid.capability_id = "  ".into();
    assert_eq!(
        invalid.validate().unwrap_err().code,
        BoundaryErrorCode::InvalidInput
    );
}

#[test]
fn child_budget_cannot_exceed_parent_limits() {
    let parent = budget();
    let mut child = budget();
    child.max_output_tokens += 1;
    assert!(!child.is_within(&parent));
    child.max_output_tokens -= 1;
    child.max_actions = 1;
    assert!(child.is_within(&parent));
}

#[test]
fn response_round_trip_preserves_correlation_and_provenance() {
    let req = request();
    let response = ResponseEnvelope::success(
        &req,
        ComponentId::new("model").unwrap(),
        serde_json::json!({"token":7}),
        Provenance {
            component_version: Some("0.1.0".into()),
            model_id: Some("heart.gru".into()),
            model_version: Some("0.7".into()),
            checkpoint_digest: Some("sha256:abc".into()),
            tokenizer_digest: None,
            policy_version: None,
            capability_id: Some("model.infer".into()),
            result_digest: None,
        },
    );
    let encoded = serde_json::to_vec(&response).unwrap();
    let decoded: ResponseEnvelope<serde_json::Value> = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(decoded.request_id, req.request_id);
    assert_eq!(decoded.session_id, req.session_id);
    assert_eq!(decoded.trace_id, req.trace_id);
    assert_eq!(decoded.provenance.model_id.as_deref(), Some("heart.gru"));
    assert_eq!(decoded.result.unwrap()["token"], 7);
}

#[test]
fn typed_boundary_errors_have_stable_codes() {
    let error = BoundaryError::new(
        BoundaryErrorCode::DeadlineExceeded,
        "deadline reached",
        true,
    );
    assert_eq!(error.code.as_str(), "deadline_exceeded");
    let encoded = serde_json::to_string(&error).unwrap();
    let decoded: BoundaryError = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, error);
}

#[test]
fn request_rejects_unsupported_versions_and_expired_deadlines() {
    let req = request();
    assert_eq!(
        req.validate_version(ContractVersion::new(1, 0), ContractVersion::new(1, 4)),
        Ok(())
    );
    assert_eq!(
        req.validate_version(ContractVersion::new(2, 0), ContractVersion::new(2, 4))
            .unwrap_err()
            .code,
        BoundaryErrorCode::UnsupportedVersion
    );
    assert_eq!(
        req.check_deadline(50_000).unwrap_err().code,
        BoundaryErrorCode::DeadlineExceeded
    );
    assert_eq!(req.check_deadline(49_999), Ok(()));
}

#[test]
fn child_request_preserves_correlation_and_cannot_escalate_budget() {
    let parent = request();
    let child = parent
        .child(
            "req-2",
            ComponentId::new("core").unwrap(),
            ComponentId::new("tokenizer").unwrap(),
            "tokenizer.encode",
            budget(),
            serde_json::json!({"text":"hello"}),
        )
        .unwrap();
    assert_eq!(child.session_id, parent.session_id);
    assert_eq!(child.trace_id, parent.trace_id);
    assert_eq!(child.parent_request_id.as_deref(), Some("req-1"));

    let mut excessive = budget();
    excessive.max_memory_bytes += 1;
    assert_eq!(
        parent
            .child(
                "req-3",
                ComponentId::new("core").unwrap(),
                ComponentId::new("model").unwrap(),
                "model.infer",
                excessive,
                (),
            )
            .unwrap_err()
            .code,
        BoundaryErrorCode::ResourceExhausted
    );
}

#[test]
fn cancellation_is_shared_and_returns_a_typed_error() {
    let token = CancellationToken::new();
    let observer = token.clone();
    assert_eq!(observer.check(), Ok(()));
    token.cancel();
    assert!(observer.is_cancelled());
    assert_eq!(
        observer.check().unwrap_err().code,
        BoundaryErrorCode::Cancelled
    );
}

#[test]
fn confirmation_is_bound_to_the_exact_request_and_action_digest() {
    let binding = ConfirmationBinding {
        request_id: "req-1".into(),
        action_digest: "sha256:action".into(),
    };
    assert_eq!(binding.validate_for("req-1", "sha256:action"), Ok(()));
    assert_eq!(
        binding
            .validate_for("req-1", "sha256:other")
            .unwrap_err()
            .code,
        BoundaryErrorCode::PolicyDenied
    );
}
