//! Native assistant API backed by the managed OpenCode runtime.
//!
//! These routes are the product surface the sidebar/PWA talks to. They keep
//! OpenCode credentials inside the backend and normalize the wire shapes so the
//! UI never depends on OpenCode internals.

use super::{error, internal};
use crate::{
    AppState,
    error::{CanonicalError, RequestId},
    services::opencode_assistant::{
        AssistantEvent, AssistantMode, CreateAssistantSessionRequest, OpenCodeAssistantClient,
        OpenCodeModelRef, PermissionDecision, SendMessageRequest,
    },
};
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::Stream;
use serde::Deserialize;
use std::{convert::Infallible, time::Duration};

async fn client_for(state: &AppState) -> Result<OpenCodeAssistantClient, crate::error::AppError> {
    let (base_url, password) = state.opencode.connection_info(&state.config).await?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| {
            crate::error::AppError::Internal(format!("failed to build OpenCode HTTP client: {e}"))
        })?;
    Ok(OpenCodeAssistantClient::new(http, base_url, password))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CreateSessionBody {
    pub title: Option<String>,
    pub agent: Option<String>,
    pub model: Option<OpenCodeModelRef>,
    pub directory: Option<String>,
    pub mode: Option<AssistantMode>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SendMessageBody {
    pub text: String,
    pub files: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ListSessionsQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RenameSessionBody {
    pub title: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SelectModelBody {
    pub model: OpenCodeModelRef,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SelectAgentBody {
    pub agent: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ReplyPermissionBody {
    pub decision: PermissionDecision,
    pub message: Option<String>,
}

pub(super) async fn list_sessions(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Query(query): Query<ListSessionsQuery>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let sessions = client
        .list_sessions(query.search.as_deref(), query.limit)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": sessions })))
}

pub(super) async fn create_session(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    payload: Result<Json<CreateSessionBody>, axum::extract::rejection::JsonRejection>,
) -> Result<(StatusCode, Json<serde_json::Value>), CanonicalError> {
    let Json(body) = payload.map_err(|_| {
        error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid assistant session request body",
        )
    })?;
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let session = client
        .create_session(CreateAssistantSessionRequest {
            title: body.title,
            agent: body.agent,
            model_ref: body.model,
            directory: body.directory,
            mode: body.mode,
        })
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "data": session }))))
}

pub(super) async fn get_session(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let session = client
        .get_session(&session_id)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": session })))
}

pub(super) async fn rename_session(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    payload: Result<Json<RenameSessionBody>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let Json(body) = payload.map_err(|_| {
        error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "title is required",
        )
    })?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "title must not be empty",
        ));
    }
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    client
        .rename_session(&session_id, title)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": { "id": session_id, "title": title } })))
}

pub(super) async fn delete_session(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<StatusCode, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    client
        .delete_session(&session_id)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn messages(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let messages = client
        .messages(&session_id)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": messages })))
}

pub(super) async fn send_message(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    payload: Result<Json<SendMessageBody>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let Json(body) = payload.map_err(|_| {
        error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "text is required",
        )
    })?;
    if body.text.trim().is_empty() {
        return Err(error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "text must not be empty",
        ));
    }
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let result = client
        .send_prompt(
            &session_id,
            SendMessageRequest {
                text: body.text,
                files: body.files,
                ..Default::default()
            },
        )
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": result })))
}

pub(super) async fn interrupt(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let interrupted = client
        .interrupt(&session_id)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": { "interrupted": interrupted } })))
}

pub(super) async fn select_model(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    payload: Result<Json<SelectModelBody>, axum::extract::rejection::JsonRejection>,
) -> Result<StatusCode, CanonicalError> {
    let Json(body) = payload.map_err(|_| {
        error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "model is required",
        )
    })?;
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    client
        .set_model(&session_id, &body.model)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn select_agent(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    payload: Result<Json<SelectAgentBody>, axum::extract::rejection::JsonRejection>,
) -> Result<StatusCode, CanonicalError> {
    let Json(body) = payload.map_err(|_| {
        error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "agent is required",
        )
    })?;
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    client
        .set_agent(&session_id, &body.agent)
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn permissions(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let requests = client
        .pending_permissions()
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": requests })))
}

pub(super) async fn reply_permission(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path((session_id, request_id_param)): Path<(String, String)>,
    payload: Result<Json<ReplyPermissionBody>, axum::extract::rejection::JsonRejection>,
) -> Result<StatusCode, CanonicalError> {
    let Json(body) = payload.map_err(|_| {
        error(
            &request_id,
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "decision is required",
        )
    })?;
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    client
        .reply_permission(
            &session_id,
            &request_id_param,
            body.decision,
            body.message,
        )
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn models(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let models = client
        .list_models()
        .await
        .map_err(|e| internal(&request_id, e))?;
    Ok(Json(serde_json::json!({ "data": models })))
}

pub(super) async fn events(
    Extension(request_id): Extension<RequestId>,
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, CanonicalError> {
    let client = client_for(&state).await.map_err(|e| internal(&request_id, e))?;
    let rx = client
        .subscribe_session_events(session_id.clone())
        .await
        .map_err(|e| internal(&request_id, e))?;

    let stream = futures_util::stream::unfold(rx, |mut rx| async move {
        let item = rx.recv().await?;
        let event = match item {
            Ok(evt) => event_to_sse(evt),
            Err(err) => Event::default()
                .event("error")
                .data(serde_json::json!({"message": err.to_string()}).to_string()),
        };
        Some((Ok(event), rx))
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

fn event_to_sse(event: AssistantEvent) -> Event {
    let name = match &event {
        AssistantEvent::Connected => "connected",
        AssistantEvent::TextStarted { .. } => "text_started",
        AssistantEvent::TextDelta { .. } => "text_delta",
        AssistantEvent::TextEnded { .. } => "text_ended",
        AssistantEvent::ReasoningStarted { .. } => "reasoning_started",
        AssistantEvent::ReasoningDelta { .. } => "reasoning_delta",
        AssistantEvent::ReasoningEnded { .. } => "reasoning_ended",
        AssistantEvent::ToolCalled { .. } => "tool_called",
        AssistantEvent::ToolResult { .. } => "tool_result",
        AssistantEvent::PermissionAsked { .. } => "permission_asked",
        AssistantEvent::Completed { .. } => "completed",
        AssistantEvent::Failed { .. } => "failed",
        AssistantEvent::Interrupted { .. } => "interrupted",
    };
    Event::default()
        .event(name)
        .data(serde_json::to_string(&event).unwrap_or_else(|_| "{}".to_string()))
}
