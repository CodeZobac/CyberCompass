use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::response::IntoResponse;
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::llm::LlmProvider;

#[derive(Deserialize, Debug)]
struct ClientMessage {
    event: String,
    data: EvaluateData,
}

#[derive(Deserialize, Debug)]
struct EvaluateData {
    #[serde(rename = "selectedOption")]
    selected_option: String,
    #[serde(rename = "correctOption")]
    correct_option: String,
    #[serde(rename = "challengeTitle")]
    challenge_title: String,
    #[serde(rename = "challengeDescription")]
    challenge_description: Option<String>,
    locale: String,
}

#[derive(Serialize)]
struct ServerMessage {
    event: String,
    data: FeedbackData,
}

#[derive(Serialize)]
struct FeedbackData {
    text: String,
    #[serde(rename = "isFinished")]
    is_finished: bool,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(provider): State<Arc<LlmProvider>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, provider))
}

async fn handle_socket(mut socket: WebSocket, provider: Arc<LlmProvider>) {
    while let Some(Ok(msg)) = socket.next().await {
        match msg {
            Message::Text(text) => {
                let client_msg: ClientMessage = match serde_json::from_str(&text) {
                    Ok(m) => m,
                    Err(e) => {
                        tracing::warn!("Invalid message: {e}");
                        let err = ServerMessage {
                            event: "error".into(),
                            data: FeedbackData {
                                text: format!("Invalid message format: {e}"),
                                is_finished: true,
                            },
                        };
                        let _ = socket
                            .send(Message::Text(serde_json::to_string(&err).unwrap()))
                            .await;
                        continue;
                    }
                };

                if client_msg.event != "evaluate_response" {
                    let err = ServerMessage {
                        event: "error".into(),
                        data: FeedbackData {
                            text: format!("Unknown event: {}", client_msg.event),
                            is_finished: true,
                        },
                    };
                    let _ = socket
                        .send(Message::Text(serde_json::to_string(&err).unwrap()))
                        .await;
                    continue;
                }

                let prompt = build_prompt(&client_msg.data);
                let locale = client_msg.data.locale.clone();

                match provider.generate_streaming(&prompt, &locale).await {
                    Ok(chunks) => {
                        for chunk in chunks {
                            let msg = ServerMessage {
                                event: "feedback_chunk".into(),
                                data: FeedbackData {
                                    text: chunk,
                                    is_finished: false,
                                },
                            };
                            if socket
                                .send(Message::Text(serde_json::to_string(&msg).unwrap()))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                        let fin = ServerMessage {
                            event: "feedback_chunk".into(),
                            data: FeedbackData {
                                text: String::new(),
                                is_finished: true,
                            },
                        };
                        let _ = socket
                            .send(Message::Text(serde_json::to_string(&fin).unwrap()))
                            .await;
                    }
                    Err(e) => {
                        tracing::error!("LLM error: {e}");
                        let err = ServerMessage {
                            event: "error".into(),
                            data: FeedbackData {
                                text: format!("AI service error: {e}"),
                                is_finished: true,
                            },
                        };
                        let _ = socket
                            .send(Message::Text(serde_json::to_string(&err).unwrap()))
                            .await;
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
}

fn build_prompt(data: &EvaluateData) -> String {
    let is_correct = data.selected_option == data.correct_option;
    format!(
        "Challenge: {}\n{}\n\nSelected answer: {}\nCorrect answer: {}\n\n\
         Provide educational feedback on why this answer is {}. \
         If incorrect, explain why the correct answer is better. \
         Keep the explanation educational, supportive and focused on learning. \
         Limit your response to 3-4 sentences maximum.",
        data.challenge_title,
        data.challenge_description
            .as_deref()
            .map(|d| format!("Description: {d}"))
            .unwrap_or_default(),
        data.selected_option,
        data.correct_option,
        if is_correct { "correct" } else { "incorrect" }
    )
}
