//! Public obfuscation response, deliberately excluding seed, paths and raw tool output.
use super::mapping::{exit_name, protocol_error_body};
use super::message::ProtocolResponse;
use crate::ExitCode;
use serde_json::json;
use std::collections::BTreeMap;
use xiao_codegen_llvm::{
    NativeArtifact,
    obfuscation::{DOMAIN, digest},
};

pub(super) fn published_response(
    request_id: String,
    artifact: &NativeArtifact,
) -> ProtocolResponse {
    // Use this transaction's verified identity, never a path another build can replace.
    let identity = match &artifact.obfuscation_identity {
        Some(value) => value,
        _ => {
            return ProtocolResponse::Error {
                request_id: Some(request_id),
                error: protocol_error_body(
                    "X11-CLI-OBF-010",
                    "x11.obfuscation.identity",
                    "已发布 EXE 身份读取失败".to_owned(),
                    Some("published-identity-read".to_owned()),
                    None,
                    BTreeMap::new(),
                ),
                report: None,
                exit_code: ExitCode::ArtifactRejected.as_process_code(),
            };
        }
    };
    let summary = json!({"domain":DOMAIN,"passes":identity["config"]["passes"],"parameters_version":identity["parameters_version"],
        "pipeline":identity["pipeline"],"identity_sha256":digest(&serde_json::to_vec(&identity).unwrap_or_default()),"published":true,"cache_hit":artifact.obfuscation_cache_hit});
    ProtocolResponse::Result {
        request_id,
        operation: "build".to_owned(),
        exit_code: 0,
        exit_name: exit_name(ExitCode::Success).to_owned(),
        diagnostics: Vec::new(),
        report: None,
        events: Vec::new(),
        metrics: None,
        value: Some(super::message::ProtocolValue {
            kind: "obfuscation".to_owned(),
            value: summary.to_string(),
        }),
        artifact: None,
        audit: None,
        cache: None,
    }
}

/// Public protocol never exposes request values or third-party diagnostics for this branch.
pub(super) fn sanitize(response: ProtocolResponse) -> ProtocolResponse {
    match response {
        ProtocolResponse::Error {
            request_id,
            mut error,
            exit_code,
            ..
        } => {
            error.message = "混淆构建失败；本次未报告发布成功".to_owned();
            error.text = None;
            error.details.clear();
            error.next_step = None;
            ProtocolResponse::Error {
                request_id,
                error,
                exit_code,
                report: None,
            }
        }
        ProtocolResponse::Result {
            request_id,
            operation,
            exit_code,
            exit_name,
            value,
            ..
        } => ProtocolResponse::Result {
            request_id,
            operation,
            exit_code,
            exit_name,
            value,
            diagnostics: Vec::new(),
            report: None,
            events: Vec::new(),
            metrics: None,
            artifact: None,
            audit: None,
            cache: None,
        },
        other => other,
    }
}
