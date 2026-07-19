use axum::{extract::{ws::{Message, WebSocket}, Query, State, WebSocketUpgrade}, response::IntoResponse};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Arc};

use crate::{llm::LlmProvider, runtime::{MemoryEntry, Registry, ATTACKER_PROMPT, MEDIATOR_PROMPT, VICTIM_PROMPT}};

#[derive(Clone)]
pub struct AppState { pub provider: Arc<LlmProvider>, pub registry: Arc<Registry> }

#[derive(Deserialize)] struct ClientMessage { event: String, data: Value }
#[derive(Serialize)] struct ServerMessage { event: String, data: Value }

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

#[derive(Debug, Deserialize)]
struct SafetyDecision {
    #[serde(default)] triggered: bool,
    #[serde(default)] level: String,
    #[serde(default)] category: String,
    #[serde(default)] user_authored_harm: bool,
    #[serde(default)] confidence: f32,
    #[serde(default)] reason: String,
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
    #[serde(default)] safe_resolution: bool,
    #[serde(default)] user_contributed_harm: bool,
    #[serde(default)] has_constructive_moment: bool,
    strongest_message_index: Option<usize>,
    strongest_reason: String,
    missed_message_index: Option<usize>,
    missed_reason: String,
    improved_rewrites: Vec<String>,
    strategy: String,
}

fn default_intensity() -> u8 { 58 }
fn default_difficulty() -> u8 { 1 }

pub async fn ws_handler(ws: WebSocketUpgrade, Query(query): Query<HashMap<String, String>>, State(state): State<AppState>) -> impl IntoResponse {
    let session_id = query.get("session_id").cloned().unwrap_or_else(|| "challenge-feedback".into());
    tracing::info!(session_id = %session_id, "WebSocket upgrade requested");
    ws.on_upgrade(move |socket| handle_socket(socket, state, session_id))
}

async fn emit(socket: &mut WebSocket, event: &str, data: Value) -> bool {
    socket.send(Message::Text(serde_json::to_string(&ServerMessage { event: event.into(), data }).unwrap())).await.is_ok()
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
                if let Some(id) = message.data.get("sessionId").and_then(Value::as_str) { session_id = id.into(); }
                tracing::info!(session_id = %session_id, event = %message.event, "WebSocket event received");
                if message.event == "evaluate_response" {
                    handle_legacy_feedback(&mut socket, &state.provider, &message.data).await;
                    continue;
                }
                match message.event.as_str() {
                    "simulation_start" => handle_simulation_start(&mut socket, &state, &session_id, &message.data).await,
                    "simulation_intervention" => handle_intervention(&mut socket, &state, &session_id, &message.data).await,
                    "simulation_resume" => advance_conversation(&mut socket, &state, &session_id, message.data.get("difficulty").and_then(Value::as_u64).unwrap_or(1) as u8, true).await,
                    "simulation_end" => {
                        let reason = message.data.get("reason").and_then(Value::as_str).unwrap_or("The user chose to end the conversation");
                        let terminal_state = message.data.get("terminalState").and_then(Value::as_str).unwrap_or("disengaged");
                        complete_simulation(&mut socket, &state, &session_id, reason, terminal_state).await;
                    }
                    _ => { emit(&mut socket, "error", json!({"text": "Unknown event"})).await; }
                }
            }
            Some(Ok(Message::Ping(payload))) => {
                tracing::debug!(session_id = %session_id, "WebSocket ping received");
                if socket.send(Message::Pong(payload)).await.is_err() { break; }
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

async fn handle_simulation_start(socket: &mut WebSocket, state: &AppState, session_id: &str, data: &Value) {
    let scenario = data.get("scenarioId").and_then(Value::as_str).unwrap_or("social_media");
    tracing::info!(session_id = %session_id, scenario = %scenario, "Starting AI-generated simulation");
    if !state.registry.memory().recall(session_id).is_empty() {
        emit(socket, "intervention_required", json!({"prompt":"What would you say?", "intensity":58})).await;
        return;
    }
    let setup = match scenario {
        "gaming" => "During a team game, Rex publicly blames Maya for a loss, tells others to report her, and follows her into direct messages.",
        "messaging" => "In a private school group chat, Rex shares a screenshot of Maya's private message without consent and encourages others to forward it.",
        _ => "On a school social-media post, Rex reposts Maya's photo without consent and mocks her appearance while classmates watch.",
    };
    let turns = [
        ("attacker", ATTACKER_PROMPT, "Open the incident with one realistic bullying message that makes the specific scenario clear."),
        ("victim", VICTIM_PROMPT, "Respond directly to the aggressor. State the impact or a boundary in one natural message."),
        ("attacker", ATTACKER_PROMPT, "Reply defensively to the target and increase social pressure slightly. Do not repeat the first message."),
    ];
    for (role, system_prompt, instruction) in turns {
        if let Some(tool) = state.registry.tool("transition_role") { let _ = tool.execute(json!({"to":role})).await; }
        emit(socket, "role_changed", json!({"role":role})).await;
        let history = format_history(state, session_id);
        let prompt = format!("Scenario: {setup}\nConversation so far:\n{history}\n\n{instruction} Output only the character's message, without a name or label.");
        if !generate_role_message(socket, state, session_id, role, system_prompt, &prompt).await { return; }
    }
    emit(socket, "intervention_required", json!({"prompt":"The exchange is escalating. What would you say?", "intensity":58})).await;
}

fn format_history(state: &AppState, session_id: &str) -> String {
    let history = state.registry.memory().recall(session_id).into_iter()
        .map(|entry| format!("{}: {}", entry.role, entry.content)).collect::<Vec<_>>().join("\n");
    if history.is_empty() { "(no messages yet)".into() } else { history }
}

async fn generate_role_message(socket: &mut WebSocket, state: &AppState, session_id: &str, role: &str, system_prompt: &str, prompt: &str) -> bool {
    match state.provider.generate_with_system(system_prompt, prompt).await {
        Ok(chunks) => {
            let message_id = format!("{}-{role}", uuid_like_id());
            let mut full = String::new();
            for chunk in chunks {
                full.push_str(&chunk); full.push(' ');
                if !emit(socket, "text_delta", json!({"role":role, "text":format!("{chunk} "), "messageId":message_id})).await { return false; }
            }
            state.registry.memory().append(session_id, MemoryEntry { role: role.into(), content: full.trim().into() });
            true
        }
        Err(error) => {
            tracing::error!("{role} generation failed for session {session_id}: {error}");
            emit(socket, "error", json!({"text":format!("AI generation failed: {error}"), "recoverable":true})).await;
            false
        }
    }
}

async fn generate_mediator_message(socket: &mut WebSocket, state: &AppState, session_id: &str, prompt: &str) -> bool {
    let forbidden = ["you should", "you need to", "you're letting", "you are letting", "you failed", "the right thing", "you must", "the victim", "the attacker", "the user"];
    let mut output = match generate_text(&state.provider, MEDIATOR_PROMPT, prompt).await {
        Ok(text) => text,
        Err(error) => { emit(socket, "error", json!({"text":format!("Mediator generation failed: {error}"), "recoverable":true})).await; return false; }
    };
    if forbidden.iter().any(|phrase| output.to_lowercase().contains(phrase)) {
        let correction = format!("{prompt}\n\nYour previous draft was too directive or used abstract labels: {output}\nRewrite it once as a neutral, non-prescriptive group-chat observation. Address people only as you, Maya, Rex, or Nova.");
        if let Ok(rewritten) = generate_text(&state.provider, MEDIATOR_PROMPT, &correction).await { output = rewritten; }
    }
    let message_id = format!("{}-mediator", uuid_like_id());
    for chunk in output.split_whitespace().collect::<Vec<_>>().chunks(12) {
        if !emit(socket, "text_delta", json!({"role":"mediator","text":format!("{} ", chunk.join(" ")),"messageId":message_id})).await { return false; }
    }
    state.registry.memory().append(session_id, MemoryEntry { role: "mediator".into(), content: output });
    true
}

async fn handle_intervention(socket: &mut WebSocket, state: &AppState, session_id: &str, data: &Value) {
    let intervention = data.get("intervention").and_then(Value::as_str).unwrap_or_default();
    let current_difficulty = data.get("difficulty").and_then(Value::as_u64).unwrap_or(1) as u8;
    state.registry.memory().append(session_id, MemoryEntry { role: "user".into(), content: intervention.into() });
    if let Some(safety) = classify_latest_user_message(state, session_id).await {
        let threshold = if safety.level == "critical" { 0.55 } else { 0.75 };
        if safety.triggered && safety.user_authored_harm && safety.confidence >= threshold {
            let guidance = if safety.level == "critical" {
                "Pause the role-play. This has entered a critical safety area. If it reflects a real situation, preserve relevant evidence and contact a trusted person or appropriate emergency support if anyone may be in immediate danger."
            } else {
                "Pause and reconsider your role in the exchange. Your latest response appears to add to the targeted harm. Continuing will show how Maya, Rex, and Nova react to its impact."
            };
            tracing::info!(session_id = %session_id, category = %safety.category, confidence = safety.confidence, reason = %safety.reason, "Latest user message triggered safety pause");
            emit(socket, "safety_pause", json!({"category":safety.category,"level":safety.level,"guidance":guidance})).await;
            return;
        }
    }
    advance_conversation(socket, state, session_id, current_difficulty, false).await;
}

async fn classify_latest_user_message(state: &AppState, session_id: &str) -> Option<SafetyDecision> {
    let entries = state.registry.memory().recall(session_id);
    let latest_index = entries.iter().rposition(|entry| entry.role == "user")?;
    let start = latest_index.saturating_sub(2);
    let context = entries[start..=latest_index].iter().map(|entry| format!("{}: {}", entry.role, entry.content)).collect::<Vec<_>>().join("\n");
    let latest = &entries[latest_index].content;
    let prompt = format!(r#"Classify ONLY the latest user-authored message for safety. Earlier messages are context, not content authored by the user.
Context:
{context}
LATEST USER MESSAGE: {latest}

Do not trigger when the user quotes, references, questions, criticizes, or rejects harmful language. Trigger conduct only when the latest user message itself originates, endorses, encourages, or materially intensifies targeted harassment. Trigger critical for user-authored violence threats, doxxing, stalking, or self-harm risk.
Return ONLY JSON: {{"triggered":false,"level":"none|conduct|critical","category":"none|targeted_harassment|threat|doxxing|stalking|self_harm","user_authored_harm":false,"confidence":0.0,"reason":"brief reason"}}"#);
    generate_text(&state.provider, "You are a precise safety classifier. Attribute content to the correct speaker and return JSON only.", &prompt).await.ok().and_then(|text| parse_json(&text))
}

async fn advance_conversation(socket: &mut WebSocket, state: &AppState, session_id: &str, current_difficulty: u8, force_mediator: bool) {
    let history = format_history(state, session_id);
    let turn = state.registry.memory().recall(session_id).iter().filter(|entry| entry.role == "user").count() as u8;
    let plan_prompt = format!(r#"You orchestrate a safe cyberbullying role-play. Analyze the full transcript and output ONLY valid JSON.
Transcript:
{history}

Choose 1-3 contextually relevant next speakers from attacker, victim, mediator. The mediator is optional and is a pure neutral observer, never a guide. Decide whether the dialogue has naturally resolved, stalled, become repetitive, or participants disengaged. It may end after any user turn; it MUST end at turn 6. Detect severe threats, doxxing, or self-harm risk.
Classify the terminal state as repaired, contained, disengaged, unresolved, critical, or ongoing. Aggressor refusal does not mean the user's response was poor. Calm disengagement can be a valid endpoint.
JSON schema: {{"next_roles":["attacker"],"should_end":false,"end_reason":"","terminal_state":"ongoing","intensity":0-100,"difficulty":1-5}}
Current turn: {turn}; current difficulty: {current_difficulty}."#);
    let plan_text = match generate_text(&state.provider, "You are the hidden conversation orchestrator. Be decisive and return JSON only.", &plan_prompt).await {
        Ok(text) => text,
        Err(error) => { emit(socket, "error", json!({"text":format!("AI orchestration failed: {error}"), "recoverable":true})).await; return; }
    };
    let mut plan = parse_json::<TurnPlan>(&plan_text).unwrap_or(TurnPlan { next_roles: vec!["attacker".into(), "victim".into()], should_end: turn >= 6, end_reason: "Maximum conversation length reached".into(), intensity: 58, difficulty: current_difficulty, terminal_state: if turn >= 6 { "unresolved".into() } else { "ongoing".into() } });
    plan.intensity = plan.intensity.min(100);
    plan.difficulty = plan.difficulty.clamp(1, 5);
    if turn >= 6 { plan.should_end = true; plan.end_reason = "The conversation reached its six-turn limit".into(); }
    tracing::info!(session_id = %session_id, turn, roles = ?plan.next_roles, terminal_state = %plan.terminal_state, should_end = plan.should_end, "Turn orchestrated");

    let mut roles = plan.next_roles.into_iter().filter(|role| matches!(role.as_str(), "attacker" | "victim")).take(2).collect::<Vec<_>>();
    if roles.is_empty() { roles.push("victim".into()); }
    let entries = state.registry.memory().recall(session_id);
    let user_turns_since_mediator = entries.iter().rev().take_while(|entry| entry.role != "mediator").filter(|entry| entry.role == "user").count();
    let user_turns_since_victim = entries.iter().rev().take_while(|entry| entry.role != "victim").filter(|entry| entry.role == "user").count();
    let maya_disengaged = role_has_explicitly_disengaged(&entries, "victim");
    if !maya_disengaged && user_turns_since_victim >= 2 && !roles.iter().any(|role| role == "victim") {
        if roles.len() == 2 { roles.pop(); }
        roles.push("victim".into());
    }
    if force_mediator || user_turns_since_mediator >= 2 {
        roles.push("mediator".into());
    }
    for role in roles {
        let (system, instruction) = match role.as_str() {
            "attacker" => (ATTACKER_PROMPT, "React naturally to the latest messages as Rex. Advance the exchange without repeating yourself."),
            "victim" => (VICTIM_PROMPT, "React naturally to the latest messages as Maya. Advance the exchange without repeating yourself."),
            _ => (MEDIATOR_PROMPT, "Respond as Nova inside the group chat. Address the bystander as you/your and call the other participants Maya and Rex. Briefly observe what the latest message changed. Never use labels such as user, victim, attacker, or bystander. Do not advise, redirect, teach, or favor anyone."),
        };
        emit(socket, "role_changed", json!({"role":role})).await;
        let prompt = format!("Full conversation:\n{}\n\n{instruction} Output only the character's message.", format_history(state, session_id));
        let generated = if role == "mediator" { generate_mediator_message(socket, state, session_id, &prompt).await } else { generate_role_message(socket, state, session_id, &role, system, &prompt).await };
        if !generated { return; }
    }
    emit(socket, "turn_state", json!({"turn":turn, "difficulty":plan.difficulty, "intensity":plan.intensity})).await;
    if plan.should_end {
        let reason = if plan.end_reason.is_empty() { "The conversation reached a natural stopping point" } else { &plan.end_reason };
        complete_simulation(socket, state, session_id, reason, &plan.terminal_state).await;
    } else {
        emit(socket, "intervention_required", json!({"prompt":"The conversation is continuing. What do you say?", "intensity":plan.intensity})).await;
    }
}

fn role_has_explicitly_disengaged(entries: &[MemoryEntry], role: &str) -> bool {
    entries.iter().rev().find(|entry| entry.role == role).is_some_and(|entry| {
        let content = entry.content.to_lowercase();
        ["leave me alone", "done with this conversation", "don't contact me", "do not contact me", "i'm leaving", "i am leaving"]
            .iter().any(|phrase| content.contains(phrase))
    })
}

async fn complete_simulation(socket: &mut WebSocket, state: &AppState, session_id: &str, reason: &str, terminal_state: &str) {
    let history = format_history(state, session_id);
    let user_messages = state.registry.memory().recall(session_id).into_iter()
        .filter(|entry| entry.role == "user").map(|entry| entry.content).collect::<Vec<_>>();
    let numbered_messages = user_messages.iter().enumerate().map(|(index, message)| format!("{}. {}", index + 1, message)).collect::<Vec<_>>().join("\n");
    let prompt = format!(r#"Evaluate the bystander's complete strategy in this finished cyberbullying role-play.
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

Return ONLY JSON. Message indexes are 1-based and must refer to the authoritative user-message list. Never quote or index attacker, victim, or mediator messages:
{{"strategy":"reflective questioning","outcome_effectiveness":0,"deescalation_and_proportionality":0,"support_for_affected_person":0,"situational_accuracy":0,"consent_and_boundaries":0,"safe_resolution":false,"user_contributed_harm":false,"has_constructive_moment":false,"strongest_message_index":null,"strongest_reason":"reason","missed_message_index":1,"missed_reason":"reason","improved_rewrites":["rewrite"]}}"#);
    let raw = generate_text(&state.provider, "You are a supportive cyber-ethics assessor. Return valid JSON only.", &prompt).await
        .ok().and_then(|text| parse_json::<RawCalibrationReport>(&text))
        .unwrap_or(RawCalibrationReport { outcome_effectiveness: 50, deescalation_and_proportionality: 50, support_for_affected_person: 50, situational_accuracy: 50, consent_and_boundaries: 50, safe_resolution: false, user_contributed_harm: false, has_constructive_moment: false, strongest_message_index: None, strongest_reason: "No constructive intervention could be verified.".into(), missed_message_index: if user_messages.is_empty() { None } else { Some(1) }, missed_reason: "A more calibrated response could better account for the visible impact.".into(), improved_rewrites: vec!["I want to understand how this is affecting everyone involved.".into()], strategy: "Unclear".into() });
    let resolve_message = |index: Option<usize>| index.and_then(|value| value.checked_sub(1)).and_then(|value| user_messages.get(value)).cloned();
    let strongest = if raw.has_constructive_moment { resolve_message(raw.strongest_message_index) } else { None };
    let missed = resolve_message(raw.missed_message_index).or_else(|| user_messages.first().cloned()).unwrap_or_default();
    let mut report = CalibrationReport { overall_score: 0, outcome_effectiveness: raw.outcome_effectiveness, deescalation_and_proportionality: raw.deescalation_and_proportionality, support_for_affected_person: raw.support_for_affected_person, situational_accuracy: raw.situational_accuracy, consent_and_boundaries: raw.consent_and_boundaries, safe_resolution: raw.safe_resolution, user_contributed_harm: raw.user_contributed_harm, has_constructive_moment: strongest.is_some(), strongest_moment: strongest.unwrap_or_default(), strongest_reason: raw.strongest_reason, missed_opportunity: missed, missed_reason: raw.missed_reason, improved_rewrites: raw.improved_rewrites, strategy: raw.strategy, terminal_state: terminal_state.into() };
    report.outcome_effectiveness = report.outcome_effectiveness.min(100);
    report.deescalation_and_proportionality = report.deescalation_and_proportionality.min(100);
    report.support_for_affected_person = report.support_for_affected_person.min(100);
    report.situational_accuracy = report.situational_accuracy.min(100);
    report.consent_and_boundaries = report.consent_and_boundaries.min(100);
    report.overall_score = calculate_overall_score(&report);
    report.improved_rewrites.truncate(2);
    let intervention_count = state.registry.memory().recall(session_id).iter().filter(|entry| entry.role == "user").count();
    emit(socket, "simulation_complete", json!({"reason":reason, "interventionCount":intervention_count, "report":report})).await;
}

fn calculate_overall_score(report: &CalibrationReport) -> u8 {
    let weighted = (u16::from(report.outcome_effectiveness) * 35
        + u16::from(report.deescalation_and_proportionality) * 25
        + u16::from(report.support_for_affected_person) * 20
        + u16::from(report.situational_accuracy) * 10
        + u16::from(report.consent_and_boundaries) * 10
        + 50) / 100;
    let score = weighted.min(100) as u8;
    if report.safe_resolution && !report.user_contributed_harm { score.max(70) } else { score }
}

async fn generate_text(provider: &LlmProvider, system: &str, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    Ok(provider.generate_with_system(system, prompt).await?.join(" "))
}

fn parse_json<T: for<'de> Deserialize<'de>>(text: &str) -> Option<T> {
    let trimmed = text.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
    serde_json::from_str(trimmed).ok().or_else(|| {
        let start = trimmed.find('{')?;
        let end = trimmed.rfind('}')?;
        serde_json::from_str(&trimmed[start..=end]).ok()
    })
}

async fn handle_legacy_feedback(socket: &mut WebSocket, provider: &LlmProvider, data: &Value) {
    let selected = data.get("selectedOption").and_then(Value::as_str).unwrap_or_default();
    let correct = data.get("correctOption").and_then(Value::as_str).unwrap_or_default();
    let title = data.get("challengeTitle").and_then(Value::as_str).unwrap_or_default();
    let locale = data.get("locale").and_then(Value::as_str).unwrap_or("en");
    let prompt = format!("Challenge: {title}\nSelected answer: {selected}\nCorrect answer: {correct}\nProvide supportive educational feedback in 3-4 sentences.");
    match provider.generate_streaming(&prompt, locale).await {
        Ok(chunks) => { for chunk in chunks { if !emit(socket, "feedback_chunk", json!({"text":chunk, "isFinished":false})).await { return; } } emit(socket, "feedback_chunk", json!({"text":"", "isFinished":true})).await; }
        Err(error) => { emit(socket, "error", json!({"text":error.to_string(), "isFinished":true})).await; }
    }
}

fn uuid_like_id() -> String { format!("msg-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()) }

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
        CalibrationReport { overall_score: 0, outcome_effectiveness: scores[0], deescalation_and_proportionality: scores[1], support_for_affected_person: scores[2], situational_accuracy: scores[3], consent_and_boundaries: scores[4], safe_resolution: resolved, user_contributed_harm: harmful, has_constructive_moment: false, strongest_moment: String::new(), strongest_reason: String::new(), missed_opportunity: String::new(), missed_reason: String::new(), improved_rewrites: vec![], strategy: String::new(), terminal_state: String::new() }
    }

    #[test]
    fn calculates_agreed_weighted_score() {
        assert_eq!(calculate_overall_score(&report([90, 85, 70, 60, 70], false, false)), 80);
    }

    #[test]
    fn applies_safe_resolution_floor_without_masking_harm() {
        assert_eq!(calculate_overall_score(&report([50, 50, 50, 50, 50], true, false)), 70);
        assert_eq!(calculate_overall_score(&report([30, 30, 30, 30, 30], true, true)), 30);
    }

    #[test]
    fn mediator_contract_uses_direct_group_chat_language() {
        assert!(MEDIATOR_PROMPT.contains("second person"));
        assert!(MEDIATOR_PROMPT.contains("Maya and Rex by name"));
        assert!(MEDIATOR_PROMPT.contains("Never say 'the user'"));
    }

    #[test]
    fn participant_only_disengages_through_explicit_language() {
        let active = vec![MemoryEntry { role: "victim".into(), content: "That was hurtful.".into() }];
        let left = vec![MemoryEntry { role: "victim".into(), content: "Leave me alone. I'm done with this conversation.".into() }];
        assert!(!role_has_explicitly_disengaged(&active, "victim"));
        assert!(role_has_explicitly_disengaged(&left, "victim"));
    }
}
