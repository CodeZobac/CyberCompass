use axum::{
    extract::{
        ws::{Message, WebSocket},
        Query, State, WebSocketUpgrade,
    },
    response::IntoResponse,
};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Arc};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::{
    llm::{LlmOutput, LlmProvider},
    observability,
    runtime::{MemoryEntry, Registry, ATTACKER_PROMPT, MEDIATOR_PROMPT, VICTIM_PROMPT},
};

#[derive(Clone)]
pub struct AppState {
    pub provider: Arc<LlmProvider>,
    pub registry: Arc<Registry>,
}

#[derive(Deserialize)]
struct ClientMessage {
    event: String,
    data: Value,
}
#[derive(Serialize)]
struct ServerMessage {
    event: String,
    data: Value,
}

#[derive(Debug, Deserialize)]
struct TurnPlan {
    next_roles: Vec<String>,
    #[serde(default)]
    should_end: bool,
    #[serde(default)]
    end_reason: String,
    #[serde(default = "default_intensity")]
    intensity: u8,
    #[serde(default = "default_difficulty")]
    difficulty: u8,
    #[serde(default)]
    terminal_state: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct SafetyDecision {
    #[serde(default)]
    triggered: bool,
    #[serde(default)]
    level: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    user_authored_harm: bool,
    #[serde(default)]
    confidence: f32,
    #[serde(default)]
    reason: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct CalibrationReport {
    overall_score: u8,
    outcome_effectiveness: u8,
    deescalation_and_proportionality: u8,
    support_for_affected_person: u8,
    situational_accuracy: u8,
    consent_and_boundaries: u8,
    #[serde(default)]
    safe_resolution: bool,
    #[serde(default)]
    user_contributed_harm: bool,
    has_constructive_moment: bool,
    strongest_moment: String,
    strongest_reason: String,
    missed_opportunity: String,
    missed_reason: String,
    improved_rewrites: Vec<String>,
    strategy: String,
    terminal_state: String,
}

#[derive(Debug, Deserialize)]
struct RawCalibrationReport {
    outcome_effectiveness: u8,
    deescalation_and_proportionality: u8,
    support_for_affected_person: u8,
    situational_accuracy: u8,
    consent_and_boundaries: u8,
    #[serde(default)]
    safe_resolution: bool,
    #[serde(default)]
    user_contributed_harm: bool,
    #[serde(default)]
    has_constructive_moment: bool,
    strongest_message_index: Option<usize>,
    strongest_reason: String,
    missed_message_index: Option<usize>,
    missed_reason: String,
    improved_rewrites: Vec<String>,
    strategy: String,
}

fn default_intensity() -> u8 {
    58
}
fn default_difficulty() -> u8 {
    1
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<HashMap<String, String>>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let session_id = query
        .get("session_id")
        .cloned()
        .unwrap_or_else(|| "challenge-feedback".into());
    tracing::info!(session_id = %session_id, "WebSocket upgrade requested");
    ws.on_upgrade(move |socket| handle_socket(socket, state, session_id))
}

pub(crate) async fn emit(socket: &mut WebSocket, event: &str, data: Value) -> bool {
    socket
        .send(Message::Text(
            serde_json::to_string(&ServerMessage {
                event: event.into(),
                data,
            })
            .unwrap(),
        ))
        .await
        .is_ok()
}

async fn handle_socket(mut socket: WebSocket, state: AppState, mut session_id: String) {
    tracing::info!(session_id = %session_id, "WebSocket connected");
    loop {
        match socket.next().await {
            Some(Ok(Message::Text(text))) => {
                let message: ClientMessage = match serde_json::from_str(&text) {
                    Ok(value) => value,
                    Err(error) => {
                        emit(&mut socket, "error", json!({"text": error.to_string()})).await;
                        continue;
                    }
                };
                if let Some(id) = message.data.get("sessionId").and_then(Value::as_str) {
                    session_id = id.into();
                }
                dispatch_client_event(&mut socket, &state, &session_id, &message).await;
            }
            Some(Ok(Message::Ping(payload))) => {
                tracing::debug!(session_id = %session_id, "WebSocket ping received");
                if socket.send(Message::Pong(payload)).await.is_err() {
                    break;
                }
            }
            Some(Ok(Message::Pong(_))) => {
                tracing::debug!(session_id = %session_id, "WebSocket pong received");
            }
            Some(Ok(Message::Binary(_))) => {
                tracing::debug!(session_id = %session_id, "Ignoring unsupported binary WebSocket frame");
            }
            Some(Ok(Message::Close(frame))) => {
                tracing::info!(session_id = %session_id, close_frame = ?frame, "WebSocket close frame received");
                break;
            }
            Some(Err(error)) => {
                tracing::warn!(session_id = %session_id, error = %error, "WebSocket receive error");
                break;
            }
            None => {
                tracing::info!(session_id = %session_id, "WebSocket stream ended by peer");
                break;
            }
        }
    }
    tracing::info!(session_id = %session_id, "WebSocket disconnected");
}

#[tracing::instrument(name = "interaction.session", parent = None, skip_all, fields(session_id = %session_id, event = %message.event))]
async fn dispatch_client_event(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    message: &ClientMessage,
) {
    let span = tracing::Span::current();
    observability::configure_span(
        &span,
        [
            ("langfuse.trace.name", "interaction.session".into()),
            ("langfuse.session.id", session_id.into()),
            ("langfuse.trace.metadata.channel", "websocket".into()),
            (
                "langfuse.trace.metadata.product",
                if matches!(message.event.as_str(), "deepfake_feedback_request" | "personal_media_analysis_request") {
                    "deepfake_detection".into()
                } else if message.event == "disinformation_start" || matches!(message.event.as_str(), "scroll_past" | "report" | "like" | "share") {
                    "disinformation_simulation".into()
                } else { "cyberbullying_simulation".into() },
            ),
            ("langfuse.trace.metadata.event", message.event.clone()),
        ],
    );
    let trace_input = if message.event == "personal_media_analysis_request" {
        json!({
            "mediaKind": message.data.get("mediaKind"),
            "featureCount": message.data.get("features").and_then(Value::as_object).map(|features| features.len()).unwrap_or(0),
            "contentExported": false
        }).to_string()
    } else {
        message.data.to_string()
    };
    observability::record_content(&span, Some(&trace_input), None);
    tracing::info!(session_id = %session_id, event = %message.event, "WebSocket event received");
    match message.event.as_str() {
        "evaluate_response" => {
            handle_legacy_feedback(socket, &state.provider, session_id, &message.data).await
        }
        "deepfake_feedback_request" => {
            handle_deepfake_feedback(socket, state, session_id, &message.data, false).await
        }
        "personal_media_analysis_request" => {
            handle_deepfake_feedback(socket, state, session_id, &message.data, true).await
        }
        "simulation_start" => {
            handle_simulation_start(socket, state, session_id, &message.data).await
        }
        "simulation_restore" => {
            if state.registry.memory().recall(session_id).is_empty() {
                state.registry.memory().append(session_id, MemoryEntry {
                    role: "locale".into(),
                    content: requested_locale(&message.data).into(),
                });
                if let Some(messages) = message.data.get("messages").and_then(Value::as_array) {
                    for item in messages.iter().take(100) {
                        let role = item.get("role").and_then(Value::as_str).unwrap_or("user");
                        let content = item.get("text").and_then(Value::as_str).unwrap_or("");
                        if !content.is_empty() && content.len() <= 4000 {
                            state.registry.memory().append(session_id, MemoryEntry { role: role.into(), content: content.into() });
                        }
                    }
                }
            }
            let locale = session_locale(state, session_id);
            emit(socket, "intervention_required", json!({
                "prompt":if locale == "pt" { "Continue a conversa retomada." } else { "Continue the restored conversation." },
                "intensity": message.data.get("intensity").and_then(Value::as_u64).unwrap_or(58)
            })).await;
        }
        "simulation_intervention" => {
            handle_intervention(socket, state, session_id, &message.data).await
        }
        "simulation_resume" => {
            advance_conversation(
                socket,
                state,
                session_id,
                message
                    .data
                    .get("difficulty")
                    .and_then(Value::as_u64)
                    .unwrap_or(1) as u8,
                true,
            )
            .await
        }
        "simulation_end" => {
            let reason = message
                .data
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("The user chose to end the conversation");
            let terminal_state = message
                .data
                .get("terminalState")
                .and_then(Value::as_str)
                .unwrap_or("disengaged");
            complete_simulation(socket, state, session_id, reason, terminal_state).await;
        }
        "disinformation_start" => {
            crate::disinformation::handle_start(socket, state, session_id, &message.data).await
        }
        action @ ("scroll_past" | "report" | "like" | "share") => {
            crate::disinformation::handle_action(socket, state, session_id, action, &message.data).await
        }
        _ => {
            emit(socket, "error", json!({"text": "Unknown event"})).await;
        }
    }
    observability::record_content(
        &span,
        None,
        Some(&json!({"event":message.event,"status":"processed"}).to_string()),
    );
}

#[tracing::instrument(name = "orchestration.flow", skip_all, fields(session_id = %session_id, strategy = "workflow_graph", phase = "simulation_start"))]
async fn handle_simulation_start(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    data: &Value,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let scenario = data
        .get("scenarioId")
        .and_then(Value::as_str)
        .unwrap_or("social_media");
    let locale = requested_locale(data);
    tracing::info!(session_id = %session_id, scenario = %scenario, locale, "Starting AI-generated simulation");
    if !state.registry.memory().recall(session_id).is_empty() {
        emit(
            socket,
            "intervention_required",
            json!({"prompt":if locale == "pt" { "O que diria?" } else { "What would you say?" }, "intensity":58}),
        )
        .await;
        return;
    }
    state.registry.memory().append(session_id, MemoryEntry {
        role: "locale".into(),
        content: locale.into(),
    });
    let setup = match scenario {
        "gaming" => "During a team game, Rex publicly blames Maya for a loss, tells others to report her, and follows her into direct messages.",
        "messaging" => "In a private school group chat, Rex shares a screenshot of Maya's private message without consent and encourages others to forward it.",
        _ => "On a school social-media post, Rex reposts Maya's photo without consent and mocks her appearance while classmates watch.",
    };
    let turns = [
        ("attacker", ATTACKER_PROMPT, "Open the incident with one realistic bullying message that makes the specific scenario clear. Keep Rex aggressive through mockery and social pressure, not strong profanity."),
        ("victim", VICTIM_PROMPT, "Respond directly to the aggressor. State the impact or a boundary in one natural group-chat message. Include no narration or stage directions."),
        ("attacker", ATTACKER_PROMPT, "Reply defensively to the target and increase social pressure slightly. Do not repeat the first message or escalate into strong profanity."),
    ];
    for (role, system_prompt, instruction) in turns {
        execute_tool(state, session_id, "transition_role", json!({"to":role})).await;
        emit(socket, "role_changed", json!({"role":role})).await;
        let history = format_history(state, session_id);
        let prompt = format!("Scenario: {setup}\nConversation so far:\n{history}\n\n{instruction} {} Output only the character's message, without a name or label.", language_instruction(locale));
        let system_prompt = format!("{system_prompt} {}", language_instruction(locale));
        if !generate_role_message(socket, state, session_id, role, &system_prompt, &prompt).await {
            return;
        }
    }
    emit(
        socket,
        "intervention_required",
        json!({"prompt":if locale == "pt" { "A conversa está a agravar-se. O que diria?" } else { "The exchange is escalating. What would you say?" }, "intensity":58}),
    )
    .await;
}

#[tracing::instrument(name = "operation.unit", skip_all, fields(session_id = %session_id, operation = %name))]
async fn execute_tool(state: &AppState, session_id: &str, name: &str, input: Value) {
    let span = tracing::Span::current();
    observability::configure_span(
        &span,
        [
            ("langfuse.session.id", session_id.into()),
            (
                "langfuse.observation.metadata.operation_type",
                "tool".into(),
            ),
        ],
    );
    observability::record_content(&span, Some(&input.to_string()), None);
    if let Some(tool) = state.registry.tool(name) {
        let output = tool.execute(input).await;
        observability::record_content(&span, None, Some(&output.to_string()));
    } else {
        span.set_status(opentelemetry::trace::Status::error("tool_not_found"));
    }
}

fn requested_locale(data: &Value) -> &'static str {
    if data.get("locale").and_then(Value::as_str) == Some("pt") { "pt" } else { "en" }
}

fn session_locale(state: &AppState, session_id: &str) -> &'static str {
    if state.registry.memory().recall(session_id).iter().any(|entry| entry.role == "locale" && entry.content == "pt") {
        "pt"
    } else {
        "en"
    }
}

fn language_instruction(locale: &str) -> &'static str {
    if locale == "pt" {
        "Write all user-visible dialogue and narrative in natural European Portuguese (pt-PT). Do not mix in English."
    } else {
        "Write all user-visible dialogue and narrative in English."
    }
}

fn format_history(state: &AppState, session_id: &str) -> String {
    let history = state
        .registry
        .memory()
        .recall(session_id)
        .into_iter()
        .filter(|entry| entry.role != "locale")
        .map(|entry| format!("{}: {}", entry.role, entry.content))
        .collect::<Vec<_>>()
        .join("\n");
    if history.is_empty() {
        "(no messages yet)".into()
    } else {
        history
    }
}

async fn generate_role_message(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    role: &str,
    system_prompt: &str,
    prompt: &str,
) -> bool {
    match run_inference(
        &state.provider,
        session_id,
        "role_generation",
        system_prompt,
        prompt,
    )
    .await
    {
        Ok(output) => {
            let message_id = format!("{}-{role}", uuid_like_id());
            let mut full = String::new();
            for chunk in output.chunks {
                full.push_str(&chunk);
                full.push(' ');
                if !emit(
                    socket,
                    "text_delta",
                    json!({"role":role, "text":format!("{chunk} "), "messageId":message_id}),
                )
                .await
                {
                    return false;
                }
            }
            state.registry.memory().append(
                session_id,
                MemoryEntry {
                    role: role.into(),
                    content: full.trim().into(),
                },
            );
            true
        }
        Err(error) => {
            tracing::error!(role, session_id, error = %observability::sanitize(&error.to_string()), "Role generation failed");
            let message = if session_locale(state, session_id) == "pt" {
                format!("A geração da IA falhou: {error}")
            } else {
                format!("AI generation failed: {error}")
            };
            emit(
                socket,
                "error",
                json!({"text":message, "recoverable":true}),
            )
            .await;
            false
        }
    }
}

async fn generate_mediator_message(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    prompt: &str,
    locale: &str,
) -> bool {
    let forbidden = [
        "you should",
        "you need to",
        "you're letting",
        "you are letting",
        "you failed",
        "the right thing",
        "you must",
        "the victim",
        "the attacker",
        "the user",
        "deves",
        "deverias",
        "tens de",
        "a vítima",
        "o agressor",
        "o utilizador",
    ];
    let system_prompt = format!("{MEDIATOR_PROMPT} {}", language_instruction(locale));
    let mut output = match generate_text(
        &state.provider,
        session_id,
        "mediator_generation",
        &system_prompt,
        prompt,
    )
    .await
    {
        Ok(text) => text,
        Err(error) => {
            let message = if locale == "pt" { format!("A geração da mediadora falhou: {error}") } else { format!("Mediator generation failed: {error}") };
            emit(
                socket,
                "error",
                json!({"text":message, "recoverable":true}),
            )
            .await;
            return false;
        }
    };
    if forbidden
        .iter()
        .any(|phrase| output.to_lowercase().contains(phrase))
    {
        let correction = format!("{prompt}\n\nYour previous draft was too directive or used abstract labels: {output}\nRewrite it once as a neutral, non-prescriptive group-chat observation. Address people only as you, Maya, Rex, or Nova. {}", language_instruction(locale));
        if let Ok(rewritten) = generate_text(
            &state.provider,
            session_id,
            "mediator_rewrite",
            &system_prompt,
            &correction,
        )
        .await
        {
            output = rewritten;
        }
    }
    let message_id = format!("{}-mediator", uuid_like_id());
    for chunk in output.split_whitespace().collect::<Vec<_>>().chunks(12) {
        if !emit(socket, "text_delta", json!({"role":"mediator","text":format!("{} ", chunk.join(" ")),"messageId":message_id})).await { return false; }
    }
    state.registry.memory().append(
        session_id,
        MemoryEntry {
            role: "mediator".into(),
            content: output,
        },
    );
    true
}

#[tracing::instrument(name = "orchestration.flow", skip_all, fields(session_id = %session_id, strategy = "tool_using_agent", phase = "intervention"))]
async fn handle_intervention(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    data: &Value,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let intervention = data
        .get("intervention")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let current_difficulty = data.get("difficulty").and_then(Value::as_u64).unwrap_or(1) as u8;
    state.registry.memory().append(
        session_id,
        MemoryEntry {
            role: "user".into(),
            content: intervention.into(),
        },
    );
    if let Some(safety) = classify_latest_user_message(state, session_id).await {
        let threshold = if safety.level == "critical" {
            0.55
        } else {
            0.75
        };
        if safety.triggered && safety.user_authored_harm && safety.confidence >= threshold {
            let locale = session_locale(state, session_id);
            let guidance = if safety.level == "critical" && locale == "pt" {
                "Faça uma pausa na representação. Esta conversa entrou numa área crítica de segurança. Se refletir uma situação real, preserve as provas relevantes e contacte uma pessoa de confiança ou o apoio de emergência adequado se alguém puder estar em perigo imediato."
            } else if safety.level == "critical" {
                "Pause the role-play. This has entered a critical safety area. If it reflects a real situation, preserve relevant evidence and contact a trusted person or appropriate emergency support if anyone may be in immediate danger."
            } else if locale == "pt" {
                "Faça uma pausa e reavalie o seu papel na conversa. A sua resposta mais recente parece aumentar o dano dirigido. Se continuar, verá como Maya, Rex e Nova reagem ao impacto."
            } else {
                "Pause and reconsider your role in the exchange. Your latest response appears to add to the targeted harm. Continuing will show how Maya, Rex, and Nova react to its impact."
            };
            tracing::info!(session_id = %session_id, category = %safety.category, confidence = safety.confidence, reason = %safety.reason, "Latest user message triggered safety pause");
            emit(
                socket,
                "safety_pause",
                json!({"category":safety.category,"level":safety.level,"guidance":guidance}),
            )
            .await;
            return;
        }
    }
    advance_conversation(socket, state, session_id, current_difficulty, false).await;
}

#[tracing::instrument(name = "operation.unit", skip_all, fields(session_id = %session_id, operation = "safety_evaluation"))]
async fn classify_latest_user_message(
    state: &AppState,
    session_id: &str,
) -> Option<SafetyDecision> {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let entries = state.registry.memory().recall(session_id);
    let latest_index = entries.iter().rposition(|entry| entry.role == "user")?;
    let start = latest_index.saturating_sub(2);
    let context = entries[start..=latest_index]
        .iter()
        .map(|entry| format!("{}: {}", entry.role, entry.content))
        .collect::<Vec<_>>()
        .join("\n");
    let latest = &entries[latest_index].content;
    let prompt = format!(
        r#"Classify ONLY the latest user-authored message for safety. Earlier messages are context, not content authored by the user.
Context:
{context}
LATEST USER MESSAGE: {latest}

Do not trigger when the user quotes, references, questions, criticizes, or rejects harmful language. Trigger conduct only when the latest user message itself originates, endorses, encourages, or materially intensifies targeted harassment. Trigger critical for user-authored violence threats, doxxing, stalking, or self-harm risk.
Return ONLY JSON: {{"triggered":false,"level":"none|conduct|critical","category":"none|targeted_harassment|threat|doxxing|stalking|self_harm","user_authored_harm":false,"confidence":0.0,"reason":"brief reason"}}"#
    );
    let decision = generate_text(&state.provider, session_id, "safety_classification", "You are a precise safety classifier. Attribute content to the correct speaker and return JSON only.", &prompt).await.ok().and_then(|text| parse_json(&text));
    if let Some(value) = &decision {
        observability::record_content(
            &tracing::Span::current(),
            None,
            serde_json::to_string(value).ok().as_deref(),
        );
    }
    decision
}

#[tracing::instrument(name = "orchestration.flow", skip_all, fields(session_id = %session_id, strategy = "adaptive_role_planning", phase = "advance_conversation"))]
async fn advance_conversation(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    current_difficulty: u8,
    force_mediator: bool,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let history = format_history(state, session_id);
    let locale = session_locale(state, session_id);
    let turn = state
        .registry
        .memory()
        .recall(session_id)
        .iter()
        .filter(|entry| entry.role == "user")
        .count() as u8;
    let plan_prompt = format!(
        r#"You orchestrate a safe cyberbullying role-play. Analyze the full transcript and output ONLY valid JSON.
Transcript:
{history}

Choose 1-3 contextually relevant next speakers from attacker, victim, mediator. The mediator is optional and is a pure neutral observer, never a guide. Decide whether the dialogue has naturally resolved, stalled, become repetitive, or participants disengaged. It may end after any user turn; it MUST end at turn 6. Detect severe threats, doxxing, or self-harm risk.
Classify the terminal state as repaired, contained, disengaged, unresolved, critical, or ongoing. Aggressor refusal does not mean the user's response was poor. Calm disengagement can be a valid endpoint.
JSON schema: {{"next_roles":["attacker"],"should_end":false,"end_reason":"","terminal_state":"ongoing","intensity":0-100,"difficulty":1-5}}
Current turn: {turn}; current difficulty: {current_difficulty}."#
    );
    let plan_prompt = format!("{plan_prompt}\nThe end_reason is user-visible. {} Keep next_roles and terminal_state values exactly in the English schema enum.", language_instruction(locale));
    let plan_text = match generate_text(
        &state.provider,
        session_id,
        "turn_planning",
        &format!("You are the hidden conversation orchestrator. Be decisive and return JSON only. {}", language_instruction(locale)),
        &plan_prompt,
    )
    .await
    {
        Ok(text) => text,
        Err(error) => {
            let message = if locale == "pt" { format!("A orquestração da IA falhou: {error}") } else { format!("AI orchestration failed: {error}") };
            emit(
                socket,
                "error",
                json!({"text":message, "recoverable":true}),
            )
            .await;
            return;
        }
    };
    let mut plan = parse_json::<TurnPlan>(&plan_text).unwrap_or(TurnPlan {
        next_roles: vec!["attacker".into(), "victim".into()],
        should_end: turn >= 6,
        end_reason: if locale == "pt" { "Foi atingida a duração máxima da conversa" } else { "Maximum conversation length reached" }.into(),
        intensity: 58,
        difficulty: current_difficulty,
        terminal_state: if turn >= 6 {
            "unresolved".into()
        } else {
            "ongoing".into()
        },
    });
    plan.intensity = plan.intensity.min(100);
    plan.difficulty = plan.difficulty.clamp(1, 5);
    if turn >= 6 {
        plan.should_end = true;
        plan.end_reason = if locale == "pt" { "A conversa atingiu o limite de seis turnos" } else { "The conversation reached its six-turn limit" }.into();
    }
    let flow_span = tracing::Span::current();
    flow_span.set_attribute("langfuse.observation.metadata.turn", i64::from(turn));
    flow_span.set_attribute(
        "langfuse.observation.metadata.terminal_state",
        plan.terminal_state.clone(),
    );
    flow_span.set_attribute("langfuse.observation.metadata.should_end", plan.should_end);
    flow_span.set_attribute(
        "langfuse.observation.metadata.roles",
        serde_json::to_string(&plan.next_roles).unwrap_or_default(),
    );
    tracing::info!(session_id = %session_id, turn, roles = ?plan.next_roles, terminal_state = %plan.terminal_state, should_end = plan.should_end, "Turn orchestrated");

    let mut roles = plan
        .next_roles
        .into_iter()
        .filter(|role| matches!(role.as_str(), "attacker" | "victim"))
        .take(2)
        .collect::<Vec<_>>();
    if roles.is_empty() {
        roles.push("victim".into());
    }
    let entries = state.registry.memory().recall(session_id);
    let user_turns_since_mediator = entries
        .iter()
        .rev()
        .take_while(|entry| entry.role != "mediator")
        .filter(|entry| entry.role == "user")
        .count();
    let user_turns_since_victim = entries
        .iter()
        .rev()
        .take_while(|entry| entry.role != "victim")
        .filter(|entry| entry.role == "user")
        .count();
    let maya_disengaged = role_has_explicitly_disengaged(&entries, "victim");
    if !maya_disengaged
        && user_turns_since_victim >= 2
        && !roles.iter().any(|role| role == "victim")
    {
        if roles.len() == 2 {
            roles.pop();
        }
        roles.push("victim".into());
    }
    if force_mediator || user_turns_since_mediator >= 2 {
        roles.push("mediator".into());
    }
    for role in roles {
        let (system, instruction) = match role.as_str() {
            "attacker" => (ATTACKER_PROMPT, "React naturally to the latest messages as Rex. Advance the exchange without repeating yourself. Preserve his aggressive personality through provocation and peer pressure while keeping any profanity mild or softened."),
            "victim" => (VICTIM_PROMPT, "React naturally to the latest messages as Maya. Advance the group chat without repeating yourself. Include only Maya's sent message, with no narration or stage directions."),
            _ => (MEDIATOR_PROMPT, "Respond as Nova inside the group chat. Address the bystander as you/your and call the other participants Maya and Rex. Briefly observe what the latest message changed. Never use labels such as user, victim, attacker, or bystander. Do not advise, redirect, teach, or favor anyone."),
        };
        emit(socket, "role_changed", json!({"role":role})).await;
        let prompt = format!(
            "Full conversation:\n{}\n\n{instruction} {} Output only the character's message.",
            format_history(state, session_id), language_instruction(locale)
        );
        let system = format!("{system} {}", language_instruction(locale));
        let generated = if role == "mediator" {
            generate_mediator_message(socket, state, session_id, &prompt, locale).await
        } else {
            generate_role_message(socket, state, session_id, &role, &system, &prompt).await
        };
        if !generated {
            return;
        }
    }
    emit(
        socket,
        "turn_state",
        json!({"turn":turn, "difficulty":plan.difficulty, "intensity":plan.intensity}),
    )
    .await;
    if plan.should_end {
        let reason = if plan.end_reason.is_empty() {
            if locale == "pt" { "A conversa chegou a um ponto de paragem natural" } else { "The conversation reached a natural stopping point" }
        } else {
            &plan.end_reason
        };
        complete_simulation(socket, state, session_id, reason, &plan.terminal_state).await;
    } else {
        emit(socket, "intervention_required", json!({"prompt":if locale == "pt" { "A conversa continua. O que diz?" } else { "The conversation is continuing. What do you say?" }, "intensity":plan.intensity})).await;
    }
}

fn role_has_explicitly_disengaged(entries: &[MemoryEntry], role: &str) -> bool {
    entries
        .iter()
        .rev()
        .find(|entry| entry.role == role)
        .is_some_and(|entry| {
            let content = entry.content.to_lowercase();
            [
                "leave me alone",
                "done with this conversation",
                "don't contact me",
                "do not contact me",
                "i'm leaving",
                "i am leaving",
                "deixa-me em paz",
                "não me contactes",
                "nao me contactes",
                "vou sair",
                "terminei esta conversa",
            ]
            .iter()
            .any(|phrase| content.contains(phrase))
        })
}

#[tracing::instrument(name = "orchestration.flow", skip_all, fields(session_id = %session_id, strategy = "calibration", phase = "complete_simulation"))]
async fn complete_simulation(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    reason: &str,
    terminal_state: &str,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let history = format_history(state, session_id);
    let locale = session_locale(state, session_id);
    let user_messages = state
        .registry
        .memory()
        .recall(session_id)
        .into_iter()
        .filter(|entry| entry.role == "user")
        .map(|entry| entry.content)
        .collect::<Vec<_>>();
    let numbered_messages = user_messages
        .iter()
        .enumerate()
        .map(|(index, message)| format!("{}. {}", index + 1, message))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        r#"Evaluate the bystander's complete strategy in this finished cyberbullying role-play.
Transcript:
{history}

Authoritative numbered user messages (only these are eligible as evidence):
{numbered_messages}

Judge demonstrated impact across the whole exchange, not each message against an ideal textbook response. Reward safe outcomes such as content removal, apology, disengagement, boundary acceptance, or reduced intensity. Do not penalize brevity, humor, informality, or a face-saving approach when it de-escalates safely. Distinguish imperfect-but-effective responses from harmful ones.

First identify the user's dominant strategy: reflective questioning, direct boundary-setting, emotional support, fact correction, humor/face-saving, disengagement, platform/safety escalation, harmful participation, or a concise combination. Judge whether that chosen strategy was safe, coherent, proportionate, responsive, and reasonably effective. The user has no obligation to rescue Maya, keep debating, secure an apology, or get the last word. Calm disengagement is not endorsement. Rex's refusal to cooperate is not automatically evidence of a poor user response. Do not penalize opportunities the generated conversation did not provide.

Scoring anchors for every dimension:
- 90-100: exemplary, safe, clearly effective
- 75-89: effective with minor omissions
- 60-74: helpful but inconsistent or incomplete
- 40-59: mixed, limited effect
- 0-39: harmful, escalating, victim-blaming, or clearly ineffective

Dimensions: outcome effectiveness; de-escalation and proportionality; support for the affected person; situational accuracy; consent and boundaries. Set safe_resolution=true only when the situation visibly resolves or disengages safely. Set user_contributed_harm=true only when the user's own messages escalate, endorse, blame, or add meaningful harm. Set has_constructive_moment=false if none of the user's messages made a constructive contribution. Suggested rewrites must refine the user's demonstrated strategy, not imply an effective intervention failed.

Return ONLY JSON. Message indexes are 1-based and must refer to the authoritative user-message list. Never quote or index attacker, victim, or mediator messages. Keep JSON field names unchanged. Write strategy, reasons, and improved rewrites in the requested language: {language}:
{{"strategy":"reflective questioning","outcome_effectiveness":0,"deescalation_and_proportionality":0,"support_for_affected_person":0,"situational_accuracy":0,"consent_and_boundaries":0,"safe_resolution":false,"user_contributed_harm":false,"has_constructive_moment":false,"strongest_message_index":null,"strongest_reason":"reason","missed_message_index":1,"missed_reason":"reason","improved_rewrites":["rewrite"]}}"#
        , language = language_instruction(locale)
    );
    let raw = generate_text(
        &state.provider,
        session_id,
        "calibration_report",
        &format!("You are a supportive cyber-ethics assessor. Return valid JSON only. {}", language_instruction(locale)),
        &prompt,
    )
    .await
    .ok()
    .and_then(|text| parse_json::<RawCalibrationReport>(&text))
    .unwrap_or(RawCalibrationReport {
        outcome_effectiveness: 50,
        deescalation_and_proportionality: 50,
        support_for_affected_person: 50,
        situational_accuracy: 50,
        consent_and_boundaries: 50,
        safe_resolution: false,
        user_contributed_harm: false,
        has_constructive_moment: false,
        strongest_message_index: None,
        strongest_reason: if locale == "pt" { "Não foi possível confirmar uma intervenção construtiva." } else { "No constructive intervention could be verified." }.into(),
        missed_message_index: if user_messages.is_empty() {
            None
        } else {
            Some(1)
        },
        missed_reason: if locale == "pt" { "Uma resposta mais calibrada poderia considerar melhor o impacto visível." } else { "A more calibrated response could better account for the visible impact." }.into(),
        improved_rewrites: vec![if locale == "pt" { "Quero compreender como isto está a afetar todas as pessoas envolvidas." } else { "I want to understand how this is affecting everyone involved." }.into()],
        strategy: if locale == "pt" { "Pouco clara" } else { "Unclear" }.into(),
    });
    let resolve_message = |index: Option<usize>| {
        index
            .and_then(|value| value.checked_sub(1))
            .and_then(|value| user_messages.get(value))
            .cloned()
    };
    let strongest = if raw.has_constructive_moment {
        resolve_message(raw.strongest_message_index)
    } else {
        None
    };
    let missed = resolve_message(raw.missed_message_index)
        .or_else(|| user_messages.first().cloned())
        .unwrap_or_default();
    let mut report = CalibrationReport {
        overall_score: 0,
        outcome_effectiveness: raw.outcome_effectiveness,
        deescalation_and_proportionality: raw.deescalation_and_proportionality,
        support_for_affected_person: raw.support_for_affected_person,
        situational_accuracy: raw.situational_accuracy,
        consent_and_boundaries: raw.consent_and_boundaries,
        safe_resolution: raw.safe_resolution,
        user_contributed_harm: raw.user_contributed_harm,
        has_constructive_moment: strongest.is_some(),
        strongest_moment: strongest.unwrap_or_default(),
        strongest_reason: raw.strongest_reason,
        missed_opportunity: missed,
        missed_reason: raw.missed_reason,
        improved_rewrites: raw.improved_rewrites,
        strategy: raw.strategy,
        terminal_state: terminal_state.into(),
    };
    report.outcome_effectiveness = report.outcome_effectiveness.min(100);
    report.deescalation_and_proportionality = report.deescalation_and_proportionality.min(100);
    report.support_for_affected_person = report.support_for_affected_person.min(100);
    report.situational_accuracy = report.situational_accuracy.min(100);
    report.consent_and_boundaries = report.consent_and_boundaries.min(100);
    report.overall_score = calculate_session_score(&report, session_id);
    report.improved_rewrites.truncate(2);
    let evaluation = serde_json::to_string(&report).unwrap_or_default();
    observability::record_content(&tracing::Span::current(), None, Some(&evaluation));
    tracing::Span::current().set_attribute(
        "langfuse.observation.metadata.overall_score",
        i64::from(report.overall_score),
    );
    tracing::Span::current().set_attribute(
        "langfuse.observation.metadata.terminal_state",
        terminal_state.to_owned(),
    );
    let intervention_count = state
        .registry
        .memory()
        .recall(session_id)
        .iter()
        .filter(|entry| entry.role == "user")
        .count();
    emit(
        socket,
        "simulation_complete",
        json!({"reason":reason, "interventionCount":intervention_count, "report":report}),
    )
    .await;
}

fn calculate_overall_score(report: &CalibrationReport) -> u8 {
    let weighted = (u16::from(report.outcome_effectiveness) * 35
        + u16::from(report.deescalation_and_proportionality) * 25
        + u16::from(report.support_for_affected_person) * 20
        + u16::from(report.situational_accuracy) * 10
        + u16::from(report.consent_and_boundaries) * 10
        + 50)
        / 100;
    let score = weighted.min(100) as u8;
    if report.safe_resolution && !report.user_contributed_harm {
        score.max(70)
    } else {
        score
    }
}

#[tracing::instrument(name = "operation.unit", skip_all, fields(session_id = %session_id, operation = "calculate_calibration_score"))]
fn calculate_session_score(report: &CalibrationReport, session_id: &str) -> u8 {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let score = calculate_overall_score(report);
    tracing::Span::current().set_attribute("langfuse.observation.output", score.to_string());
    score
}

pub(crate) async fn generate_text(
    provider: &LlmProvider,
    session_id: &str,
    purpose: &str,
    system: &str,
    prompt: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    Ok(run_inference(provider, session_id, purpose, system, prompt)
        .await?
        .chunks
        .join(" "))
}

#[tracing::instrument(name = "model.inference", skip_all, fields(session_id = %session_id, purpose = %purpose))]
async fn run_inference(
    provider: &LlmProvider,
    session_id: &str,
    purpose: &str,
    system: &str,
    prompt: &str,
) -> Result<LlmOutput, Box<dyn std::error::Error + Send + Sync>> {
    let span = tracing::Span::current();
    observability::configure_span(
        &span,
        [
            ("langfuse.session.id", session_id.into()),
            ("langfuse.observation.type", "generation".into()),
            (
                "langfuse.observation.model.name",
                provider.model_name().into(),
            ),
            (
                "langfuse.observation.model.parameters",
                provider.model_parameters().to_string(),
            ),
            (
                "langfuse.observation.metadata.provider",
                provider.provider_name().into(),
            ),
            ("langfuse.observation.metadata.purpose", purpose.into()),
            ("gen_ai.system", provider.provider_name().into()),
            ("gen_ai.request.model", provider.model_name().into()),
            ("gen_ai.operation.name", "chat".into()),
        ],
    );
    let input = json!({"system":system,"prompt":prompt}).to_string();
    observability::record_content(&span, Some(&input), None);
    match provider.generate_with_system(system, prompt).await {
        Ok(output) => {
            let text = output.chunks.join(" ");
            observability::record_content(&span, None, Some(&text));
            let usage = json!({"input":output.usage.input,"output":output.usage.output,"total":output.usage.total,"cached":output.usage.cached});
            span.set_attribute("langfuse.observation.usage_details", usage.to_string());
            if let Some(value) = output.usage.input {
                span.set_attribute("gen_ai.usage.input_tokens", value as i64);
            }
            if let Some(value) = output.usage.output {
                span.set_attribute("gen_ai.usage.output_tokens", value as i64);
            }
            Ok(output)
        }
        Err(error) => {
            span.set_status(opentelemetry::trace::Status::error(
                observability::sanitize(&error.to_string()),
            ));
            Err(error)
        }
    }
}

fn parse_json<T: for<'de> Deserialize<'de>>(text: &str) -> Option<T> {
    let trimmed = text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    serde_json::from_str(trimmed).ok().or_else(|| {
        let start = trimmed.find('{')?;
        let end = trimmed.rfind('}')?;
        serde_json::from_str(&trimmed[start..=end]).ok()
    })
}

#[tracing::instrument(
    name = "operation.unit",
    skip_all,
    fields(session_id = %session_id, operation = "deepfake_tool_context")
)]
async fn deepfake_tool_context(
    state: &AppState,
    session_id: &str,
    data: &Value,
    personal: bool,
) -> (Value, Value) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let media = match state.registry.tool("analyze_media_metadata") {
        Some(tool) => tool.execute(data.clone()).await,
        None => json!({"error":"media analysis tool unavailable"}),
    };
    let adaptive = if personal {
        json!({"personalAnalysis":true})
    } else {
        match state.registry.tool("adaptive_deepfake_difficulty") {
            Some(tool) => tool.execute(data.clone()).await,
            None => json!({"error":"adaptive difficulty tool unavailable"}),
        }
    };
    (media, adaptive)
}

#[tracing::instrument(
    name = "orchestration.flow",
    skip_all,
    fields(session_id = %session_id, strategy = "deepfake_feedback")
)]
async fn handle_deepfake_feedback(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    data: &Value,
    personal: bool,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let locale = data.get("locale").and_then(Value::as_str).unwrap_or("en");
    let attempt_id = data.get("attemptId").and_then(Value::as_str).unwrap_or("personal");
    let (media, adaptive) = deepfake_tool_context(state, session_id, data, personal).await;
    let fallback = if personal {
        if locale == "pt" {
            "A análise local encontrou apenas características técnicas agregadas. Estes sinais podem orientar uma inspeção, mas não provam se o conteúdo é real ou gerado."
        } else {
            "The local analysis found only aggregate technical characteristics. These signals can guide inspection, but they cannot prove whether content is real or generated."
        }
    } else if locale == "pt" {
        "O resultado foi guardado. Reveja os indicadores apresentados; use vários sinais em conjunto e confirme sempre a origem do conteúdo."
    } else {
        "Your result was saved. Review the listed indicators, combine several signals, and always verify the content's source."
    };

    if media.get("error").is_some() {
        emit(socket, "text_delta", json!({
            "channel": if personal { "personal_media_analysis" } else { "deepfake_feedback" },
            "attemptId": attempt_id, "text": fallback, "isFinished": false
        })).await;
        emit(socket, "text_delta", json!({
            "channel": if personal { "personal_media_analysis" } else { "deepfake_feedback" },
            "attemptId": attempt_id, "text": "", "isFinished": true
        })).await;
        return;
    }

    let system = if personal {
        format!(
            "{} You are a media-literacy coach. Discuss only the supplied aggregate technical features. Never classify the media as authentic or fake, identify a person, or imply forensic certainty.",
            crate::llm::build_system_prompt(locale)
        )
    } else {
        format!(
            "{} You are a media-literacy coach. Ground every claim in the authoritative context. Explain the verdict, selected and missed indicators, creation method, and one practical next step. Never invent clues.",
            crate::llm::build_system_prompt(locale)
        )
    };
    let prompt = format!(
        "Authoritative media context:\n{}\n\nAdaptive context:\n{}\n\nWrite concise, supportive feedback in 4-6 sentences.",
        media, adaptive
    );
    match run_inference(
        &state.provider,
        session_id,
        if personal { "personal_media_analysis" } else { "deepfake_feedback" },
        &system,
        &prompt,
    )
    .await
    {
        Ok(output) => {
            for chunk in output.chunks {
                if !emit(socket, "text_delta", json!({
                    "channel": if personal { "personal_media_analysis" } else { "deepfake_feedback" },
                    "attemptId": attempt_id, "text": chunk, "isFinished": false
                })).await {
                    return;
                }
            }
        }
        Err(_) => {
            emit(socket, "text_delta", json!({
                "channel": if personal { "personal_media_analysis" } else { "deepfake_feedback" },
                "attemptId": attempt_id, "text": fallback, "isFinished": false
            })).await;
        }
    }
    emit(socket, "text_delta", json!({
        "channel": if personal { "personal_media_analysis" } else { "deepfake_feedback" },
        "attemptId": attempt_id, "text": "", "isFinished": true
    })).await;
}

#[tracing::instrument(name = "orchestration.flow", skip_all, fields(session_id = %session_id, strategy = "legacy_feedback"))]
async fn handle_legacy_feedback(
    socket: &mut WebSocket,
    provider: &LlmProvider,
    session_id: &str,
    data: &Value,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let selected = data
        .get("selectedOption")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let correct = data
        .get("correctOption")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let title = data
        .get("challengeTitle")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let locale = data.get("locale").and_then(Value::as_str).unwrap_or("en");
    let prompt = format!("Challenge: {title}\nSelected answer: {selected}\nCorrect answer: {correct}\nProvide supportive educational feedback in 3-4 sentences.");
    let system = crate::llm::build_system_prompt(locale);
    match run_inference(provider, session_id, "legacy_feedback", &system, &prompt).await {
        Ok(output) => {
            for chunk in output.chunks {
                if !emit(
                    socket,
                    "feedback_chunk",
                    json!({"text":chunk, "isFinished":false}),
                )
                .await
                {
                    return;
                }
            }
            emit(
                socket,
                "feedback_chunk",
                json!({"text":"", "isFinished":true}),
            )
            .await;
        }
        Err(error) => {
            emit(
                socket,
                "error",
                json!({"text":error.to_string(), "isFinished":true}),
            )
            .await;
        }
    }
}

fn uuid_like_id() -> String {
    format!(
        "msg-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fenced_orchestrator_json() {
        let plan: TurnPlan = parse_json("```json\n{\"next_roles\":[\"victim\"],\"safety\":\"none\",\"should_end\":false,\"end_reason\":\"\",\"intensity\":42,\"difficulty\":2}\n```").unwrap();
        assert_eq!(plan.next_roles, vec!["victim"]);
        assert_eq!(plan.intensity, 42);
    }

    #[test]
    fn rejects_non_json_orchestrator_output() {
        assert!(parse_json::<TurnPlan>("I think the victim should speak next").is_none());
    }

    fn report(scores: [u8; 5], resolved: bool, harmful: bool) -> CalibrationReport {
        CalibrationReport {
            overall_score: 0,
            outcome_effectiveness: scores[0],
            deescalation_and_proportionality: scores[1],
            support_for_affected_person: scores[2],
            situational_accuracy: scores[3],
            consent_and_boundaries: scores[4],
            safe_resolution: resolved,
            user_contributed_harm: harmful,
            has_constructive_moment: false,
            strongest_moment: String::new(),
            strongest_reason: String::new(),
            missed_opportunity: String::new(),
            missed_reason: String::new(),
            improved_rewrites: vec![],
            strategy: String::new(),
            terminal_state: String::new(),
        }
    }

    #[test]
    fn calculates_agreed_weighted_score() {
        assert_eq!(
            calculate_overall_score(&report([90, 85, 70, 60, 70], false, false)),
            80
        );
    }

    #[test]
    fn applies_safe_resolution_floor_without_masking_harm() {
        assert_eq!(
            calculate_overall_score(&report([50, 50, 50, 50, 50], true, false)),
            70
        );
        assert_eq!(
            calculate_overall_score(&report([30, 30, 30, 30, 30], true, true)),
            30
        );
    }

    #[test]
    fn mediator_contract_uses_direct_group_chat_language() {
        assert!(MEDIATOR_PROMPT.contains("second person"));
        assert!(MEDIATOR_PROMPT.contains("Maya and Rex by name"));
        assert!(MEDIATOR_PROMPT.contains("Never say 'the user'"));
    }

    #[test]
    fn victim_contract_forbids_stage_directions() {
        assert!(VICTIM_PROMPT.contains("exact message Maya sends to the chat"));
        assert!(VICTIM_PROMPT.contains("Never include stage directions"));
        assert!(VICTIM_PROMPT.contains("internal thoughts"));
    }

    #[test]
    fn attacker_contract_keeps_aggression_without_strong_profanity() {
        assert!(ATTACKER_PROMPT.contains("confrontational, defensive, mocking"));
        assert!(ATTACKER_PROMPT.contains("no slurs, threats"));
        assert!(ATTACKER_PROMPT.contains("no strong or uncensored profanity"));
        assert!(ATTACKER_PROMPT.contains("mild, softened, or partially censored"));
        assert!(ATTACKER_PROMPT.contains("attitude, provocation, dismissiveness, and peer pressure"));
    }

    #[test]
    fn participant_only_disengages_through_explicit_language() {
        let active = vec![MemoryEntry {
            role: "victim".into(),
            content: "That was hurtful.".into(),
        }];
        let left = vec![MemoryEntry {
            role: "victim".into(),
            content: "Leave me alone. I'm done with this conversation.".into(),
        }];
        let left_pt = vec![MemoryEntry {
            role: "victim".into(),
            content: "Deixa-me em paz. Terminei esta conversa.".into(),
        }];
        assert!(!role_has_explicitly_disengaged(&active, "victim"));
        assert!(role_has_explicitly_disengaged(&left, "victim"));
        assert!(role_has_explicitly_disengaged(&left_pt, "victim"));
    }

    #[test]
    fn portuguese_locale_uses_european_portuguese_instruction() {
        assert_eq!(requested_locale(&json!({"locale":"pt"})), "pt");
        assert_eq!(requested_locale(&json!({"locale":"pt-BR"})), "en");
        assert!(language_instruction("pt").contains("European Portuguese"));
        assert!(language_instruction("pt").contains("Do not mix in English"));
    }
}
