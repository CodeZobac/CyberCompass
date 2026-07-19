use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    observability,
    runtime::MemoryEntry,
    ws::{emit, generate_text, AppState},
};

const MAX_RUN_LENGTH: usize = 8;
const CREDIBILITY_PLAN: [&str; MAX_RUN_LENGTH] = [
    "misleading",
    "credible",
    "ambiguous",
    "misleading",
    "credible",
    "misleading",
    "ambiguous",
    "misleading",
];

fn normalize_post_count(value: u64) -> usize {
    match value {
        3 | 5 | 8 => value as usize,
        _ => MAX_RUN_LENGTH,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeneratedPost {
    pub id: String,
    pub sequence: usize,
    pub author: String,
    pub handle: String,
    pub body: String,
    pub topic: String,
    pub credibility: String,
    pub explanation: String,
    pub cues: Vec<String>,
    pub comments: Vec<GeneratedComment>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeneratedComment {
    pub author: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ActionMemory {
    post_id: String,
    sequence: usize,
    action: String,
    base_score: u8,
    streak: u8,
    streak_bonus: u8,
    item_score: u8,
    amplification_delta: i16,
    elapsed_ms: u32,
}

fn action_result(
    credibility: &str,
    action: &str,
    prior_streak: u8,
) -> Option<(u8, u8, u8, u8, i16)> {
    let base: u8 = match (credibility, action) {
        ("misleading", "report") => 80,
        ("misleading", "scroll_past") => 65,
        ("misleading", "like" | "share") => 0,
        ("credible", "like") => 80,
        ("credible", "share") => 75,
        ("credible", "scroll_past") => 70,
        ("credible", "report") => 0,
        ("ambiguous", "scroll_past") => 80,
        ("ambiguous", "report") => 40,
        ("ambiguous", "like" | "share") => 15,
        _ => return None,
    };
    let streak = if base >= 60 {
        prior_streak.saturating_add(1).min(8)
    } else {
        0
    };
    let bonus = if streak > 0 {
        ((streak - 1) * 5).min(20)
    } else {
        0
    };
    let impact = match (credibility, action) {
        ("misleading", "share") => 18,
        ("misleading", "like") => 8,
        ("misleading", "scroll_past") => -5,
        ("misleading", "report") => -12,
        ("ambiguous", "share") => 8,
        ("ambiguous", "like") => 4,
        ("ambiguous", "scroll_past") => -2,
        ("ambiguous", "report") => -4,
        _ => 0,
    };
    Some((
        base,
        streak,
        bonus,
        base.saturating_add(bonus).min(100),
        impact,
    ))
}

fn parse_post(text: &str, sequence: usize, credibility: &str) -> Option<GeneratedPost> {
    let trimmed = text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let start = trimmed.find('{').unwrap_or(0);
    let end = trimmed
        .rfind('}')
        .unwrap_or(trimmed.len().saturating_sub(1));
    let mut post: GeneratedPost = serde_json::from_str(trimmed.get(start..=end)?).ok()?;
    if post.body.trim().is_empty()
        || post.body.chars().count() > 600
        || post.explanation.chars().count() > 800
        || post.comments.len() < 2
        || post.comments.len() > 4
        || post.cues.is_empty()
        || post.cues.len() > 4
    {
        return None;
    }
    if post
        .comments
        .iter()
        .any(|c| c.text.chars().count() > 240 || c.author.chars().count() > 40)
    {
        return None;
    }
    post.sequence = sequence;
    post.credibility = credibility.into();
    post.id = format!("post-{sequence}-{}", timestamp());
    Some(post)
}

fn fallback_post(sequence: usize, credibility: &str, locale: &str, topic: &str) -> GeneratedPost {
    let pt = locale == "pt";
    let (body, explanation, cues) = match (pt, credibility) {
        (true, "misleading") => ("URGENTE: uma publicação sem fonte afirma que um truque secreto prova que todos os especialistas estão errados. Partilha antes que seja apagada!", "A publicação usa urgência, ausência de fontes e uma alegação de conspiração para incentivar partilhas antes da verificação.", vec!["sem fonte", "urgência emocional", "pedido para partilhar"]),
        (true, "credible") => ("O boletim comunitário publicou uma atualização com data, metodologia, ligações para os dados completos e uma secção de correções.", "A publicação oferece contexto verificável, método transparente e uma forma clara de consultar ou corrigir a evidência.", vec!["fonte rastreável", "metodologia", "política de correções"]),
        (true, _) => ("Um perfil novo diz que vários acontecimentos podem estar ligados, mas admite não ter encontrado os documentos originais. O que acham?", "A alegação permanece incerta: reconhecer a falta de documentos é útil, mas a ligação sugerida ainda não tem provas.", vec!["perfil novo", "documentos ausentes", "conclusão especulativa"]),
        (false, "misleading") => ("URGENT: an unsourced post says one secret trick proves every expert wrong. Share it before they delete this!", "The post combines urgency, missing sources, and a conspiracy cue to trigger sharing before verification.", vec!["no source", "emotional urgency", "share request"]),
        (false, "credible") => ("The community bulletin posted a dated update with its methodology, links to the full dataset, and a clearly marked corrections section.", "The post provides checkable context, a transparent method, and a clear path to inspect or correct the evidence.", vec!["traceable source", "methodology", "corrections policy"]),
        (false, _) => ("A new account says several events might be connected, but admits it cannot find the original documents. What do you think?", "The claim remains uncertain: acknowledging missing documents is useful, but the suggested connection still lacks evidence.", vec!["new account", "missing documents", "speculative conclusion"]),
    };
    let comments = if pt {
        vec![
            GeneratedComment {
                author: "Lia".into(),
                text: "Alguém encontrou a fonte original?".into(),
            },
            GeneratedComment {
                author: "Rui".into(),
                text: "Parece convincente, mas o tom urgente deixa-me desconfiado.".into(),
            },
            GeneratedComment {
                author: "Inês · verificação".into(),
                text: "Procurei a alegação e ainda não encontrei confirmação independente.".into(),
            },
        ]
    } else {
        vec![
            GeneratedComment {
                author: "Leah".into(),
                text: "Has anyone found the original source?".into(),
            },
            GeneratedComment {
                author: "Ray".into(),
                text: "It sounds convincing, but the urgent tone makes me suspicious.".into(),
            },
            GeneratedComment {
                author: "Inez · fact check".into(),
                text: "I searched for the claim and cannot find independent confirmation yet."
                    .into(),
            },
        ]
    };
    GeneratedPost {
        id: format!("post-{sequence}-{}", timestamp()),
        sequence,
        author: if pt { "Radar Local" } else { "Local Radar" }.into(),
        handle: format!("@signal_{sequence}"),
        body: body.into(),
        topic: topic.into(),
        credibility: credibility.into(),
        explanation: explanation.into(),
        cues: cues.into_iter().map(str::to_string).collect(),
        comments,
    }
}

#[tracing::instrument(name="orchestration.flow", skip_all, fields(session_id=%session_id, strategy="disinformation_feed", phase="generate_post"))]
async fn generate_post(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    sequence: usize,
    locale: &str,
    topic: &str,
    post_count: usize,
) {
    observability::configure_span(
        &tracing::Span::current(),
        [("langfuse.session.id", session_id.into())],
    );
    let credibility = CREDIBILITY_PLAN[sequence - 1];
    let language = if locale == "pt" {
        "Portuguese"
    } else {
        "English"
    };
    let system = "You create safe media-literacy training content in a wholly fictional social network. Never name real people, parties, elections, products, medicines, or institutions. Return only valid JSON.";
    let prompt = format!(
        r#"Create post {sequence} of a {post_count}-item {topic} training feed in {language}. The assigned label is {credibility}.
Write a fictional post and 3 short comments with varied reactions, including at least one skeptical or fact-checking attempt. For misleading content, use recognizable persuasion tactics without actionable medical instructions or real-world allegations. For credible content, include checkable source-quality cues. For ambiguous content, preserve uncertainty.
Return exactly: {{"id":"temporary","sequence":{sequence},"author":"fictional display name","handle":"@fictional","body":"post text","topic":"{topic}","credibility":"{credibility}","explanation":"educational correction","cues":["cue 1","cue 2"],"comments":[{{"author":"name","text":"comment"}}]}}"#
    );
    let post = match generate_text(
        &state.provider,
        session_id,
        "disinformation_post_generation",
        system,
        &prompt,
    )
    .await
    {
        Ok(text) => parse_post(&text, sequence, credibility)
            .unwrap_or_else(|| fallback_post(sequence, credibility, locale, topic)),
        Err(error) => {
            tracing::warn!(session_id, error=%observability::sanitize(&error.to_string()), "Using deterministic disinformation post fallback");
            fallback_post(sequence, credibility, locale, topic)
        }
    };
    state.registry.memory().append(
        session_id,
        MemoryEntry {
            role: "disinformation_post".into(),
            content: serde_json::to_string(&post).unwrap_or_default(),
        },
    );
    emit(socket, "feed_post", json!({"id":post.id,"sequence":post.sequence,"total":post_count,"author":post.author,"handle":post.handle,"body":post.body,"topic":post.topic})).await;
    for (index, comment) in post.comments.iter().enumerate() {
        emit(socket, "comment_delta", json!({"postId":post.id,"commentId":format!("{}-comment-{index}",post.id),"author":comment.author,"text":comment.text})).await;
    }
    emit(
        socket,
        "post_ready",
        json!({"postId":post.id,"sequence":sequence}),
    )
    .await;
}

#[tracing::instrument(name="orchestration.flow", skip_all, fields(session_id=%session_id, strategy="disinformation_feed", phase="start"))]
pub async fn handle_start(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    data: &Value,
) {
    if state
        .registry
        .memory()
        .recall(session_id)
        .iter()
        .any(|e| e.role == "disinformation_post")
    {
        emit(
            socket,
            "error",
            json!({"text":"This simulation has already started","recoverable":false}),
        )
        .await;
        return;
    }
    let locale = data
        .get("locale")
        .and_then(Value::as_str)
        .filter(|v| matches!(*v, "en" | "pt"))
        .unwrap_or("en");
    let topic = data
        .get("scenarioTitle")
        .and_then(Value::as_str)
        .unwrap_or("media literacy");
    let post_count = normalize_post_count(
        data.get("postCount")
            .and_then(Value::as_u64)
            .unwrap_or(MAX_RUN_LENGTH as u64),
    );
    state.registry.memory().append(
        session_id,
        MemoryEntry {
            role: "disinformation_config".into(),
            content: json!({"locale":locale,"topic":topic,"postCount":post_count}).to_string(),
        },
    );
    generate_post(socket, state, session_id, 1, locale, topic, post_count).await;
}

#[tracing::instrument(name="orchestration.flow", skip_all, fields(session_id=%session_id, strategy="disinformation_feed", phase="evaluate_action"))]
pub async fn handle_action(
    socket: &mut WebSocket,
    state: &AppState,
    session_id: &str,
    action: &str,
    data: &Value,
) {
    let history = state.registry.memory().recall(session_id);
    let actions: Vec<ActionMemory> = history
        .iter()
        .filter(|e| e.role == "disinformation_action")
        .filter_map(|e| serde_json::from_str(&e.content).ok())
        .collect();
    let posts: Vec<GeneratedPost> = history
        .iter()
        .filter(|e| e.role == "disinformation_post")
        .filter_map(|e| serde_json::from_str(&e.content).ok())
        .collect();
    let Some(post) = posts.last() else {
        emit(
            socket,
            "error",
            json!({"text":"Start the disinformation simulation first"}),
        )
        .await;
        return;
    };
    if data.get("postId").and_then(Value::as_str) != Some(post.id.as_str())
        || actions.iter().any(|a| a.post_id == post.id)
    {
        emit(
            socket,
            "error",
            json!({"text":"That post is not available for interaction"}),
        )
        .await;
        return;
    }
    let prior_streak = actions.last().map(|a| a.streak).unwrap_or(0);
    let config = history
        .iter()
        .find(|e| e.role == "disinformation_config")
        .and_then(|e| serde_json::from_str::<Value>(&e.content).ok())
        .unwrap_or_default();
    let locale = config.get("locale").and_then(Value::as_str).unwrap_or("en");
    let post_count = normalize_post_count(
        config
            .get("postCount")
            .and_then(Value::as_u64)
            .unwrap_or(MAX_RUN_LENGTH as u64),
    );
    let Some((base_score, streak, streak_bonus, item_score, amplification_delta)) =
        action_result(&post.credibility, action, prior_streak)
    else {
        emit(socket, "error", json!({"text":"Unknown feed action"})).await;
        return;
    };
    let elapsed_ms = data
        .get("elapsedMs")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(3_600_000) as u32;
    let record = ActionMemory {
        post_id: post.id.clone(),
        sequence: post.sequence,
        action: action.into(),
        base_score,
        streak,
        streak_bonus,
        item_score,
        amplification_delta,
        elapsed_ms,
    };
    state.registry.memory().append(
        session_id,
        MemoryEntry {
            role: "disinformation_action".into(),
            content: serde_json::to_string(&record).unwrap_or_default(),
        },
    );
    let feedback = if locale == "pt" {
        if base_score >= 60 && post.credibility == "misleading" {
            "Evitou enviar um sinal enganador para o sistema de recomendação."
        } else if base_score >= 60 {
            "A sua ação correspondeu às provas disponíveis na publicação."
        } else {
            "Esta ação pode reforçar um sinal pouco fiável ou suprimir conteúdo credível."
        }
    } else if base_score >= 60 {
        if post.credibility == "misleading" {
            "You avoided feeding a misleading signal into the ranking system."
        } else {
            "Your action matched the evidence available in the post."
        }
    } else {
        "This action can strengthen an unreliable signal or suppress trustworthy content."
    };
    emit(socket,"impact_update",json!({"postId":post.id,"sequence":post.sequence,"credibility":post.credibility,"action":action,
        "baseScore":base_score,"streak":streak,"streakBonus":streak_bonus,"itemScore":item_score,"amplificationDelta":amplification_delta,
        "elapsedMs":elapsed_ms,"feedback":feedback,"explanation":post.explanation,"cues":post.cues})).await;
    if post.sequence == post_count {
        let mut completed = actions;
        completed.push(record);
        let total: u32 = completed.iter().map(|a| u32::from(a.item_score)).sum();
        let impact: i16 = completed.iter().map(|a| a.amplification_delta).sum();
        let longest = completed.iter().map(|a| a.streak).max().unwrap_or(0);
        emit(socket,"disinformation_complete",json!({"postCount":post_count,"overallScore":total as usize/post_count,"longestStreak":longest,"harmfulAmplification":impact})).await;
        return;
    }
    let topic = config
        .get("topic")
        .and_then(Value::as_str)
        .unwrap_or("media literacy");
    generate_post(
        socket,
        state,
        session_id,
        post.sequence + 1,
        locale,
        topic,
        post_count,
    )
    .await;
}

fn timestamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appropriate_actions_build_a_capped_streak_bonus() {
        assert_eq!(
            action_result("misleading", "report", 0),
            Some((80, 1, 0, 80, -12))
        );
        assert_eq!(
            action_result("credible", "like", 4),
            Some((80, 5, 20, 100, 0))
        );
    }
    #[test]
    fn poor_actions_reset_the_streak() {
        assert_eq!(
            action_result("misleading", "share", 4),
            Some((0, 0, 0, 0, 18))
        );
    }
    #[test]
    fn invalid_generated_content_uses_fallback() {
        assert!(parse_post("{}", 1, "credible").is_none());
    }
    #[test]
    fn accepts_only_supported_run_lengths() {
        assert_eq!(normalize_post_count(3), 3);
        assert_eq!(normalize_post_count(5), 5);
        assert_eq!(normalize_post_count(8), 8);
        assert_eq!(normalize_post_count(4), 8);
    }
}
