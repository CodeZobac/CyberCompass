use std::{collections::HashMap, future::Future, pin::Pin, sync::{Arc, RwLock}};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryEntry { pub role: String, pub content: String }

/// ZeroClaw-compatible conversation memory abstraction.
pub trait Memory: Send + Sync {
    fn append(&self, session_id: &str, entry: MemoryEntry);
    fn recall(&self, session_id: &str) -> Vec<MemoryEntry>;
}

#[derive(Default)]
pub struct InMemoryMemory(RwLock<HashMap<String, Vec<MemoryEntry>>>);
impl Memory for InMemoryMemory {
    fn append(&self, id: &str, entry: MemoryEntry) { self.0.write().expect("memory lock").entry(id.into()).or_default().push(entry); }
    fn recall(&self, id: &str) -> Vec<MemoryEntry> { self.0.read().expect("memory lock").get(id).cloned().unwrap_or_default() }
}

pub type ToolFuture = Pin<Box<dyn Future<Output = serde_json::Value> + Send>>;
pub trait Tool: Send + Sync { fn name(&self) -> &'static str; fn execute(&self, input: serde_json::Value) -> ToolFuture; }

pub struct RoleTransitionTool;
impl Tool for RoleTransitionTool {
    fn name(&self) -> &'static str { "transition_role" }
    fn execute(&self, input: serde_json::Value) -> ToolFuture { Box::pin(async move { input }) }
}

/// Runtime registry mirrors ZeroClaw's register_tool/set_memory lifecycle.
pub struct Registry { tools: RwLock<HashMap<String, Arc<dyn Tool>>>, memory: RwLock<Arc<dyn Memory>> }
impl Registry {
    pub fn new() -> Self { Self { tools: RwLock::new(HashMap::new()), memory: RwLock::new(Arc::new(InMemoryMemory::default())) } }
    pub fn register_tool(&self, tool: Arc<dyn Tool>) { self.tools.write().expect("tool lock").insert(tool.name().into(), tool); }
    pub fn set_memory(&self, memory: Arc<dyn Memory>) { *self.memory.write().expect("memory lock") = memory; }
    pub fn memory(&self) -> Arc<dyn Memory> { self.memory.read().expect("memory lock").clone() }
    pub fn tool(&self, name: &str) -> Option<Arc<dyn Tool>> { self.tools.read().expect("tool lock").get(name).cloned() }
}

pub const VICTIM_PROMPT: &str = "Role: Maya, the target in a group chat. Respond realistically and briefly. Express impact and boundaries without graphic content. Write only the exact message Maya sends to the chat. Never include stage directions, physical actions, facial expressions, narration, internal thoughts, or emotional descriptions in parentheses, brackets, or asterisks.";
pub const ATTACKER_PROMPT: &str = "Role: Rex, the aggressor in a safe training simulation. Keep Rex confrontational, defensive, mocking, and socially pressuring, but not verbally extreme. Use no slurs, threats, protected-class abuse, or degrading sexual language. Use no strong or uncensored profanity in any language. If emphasis needs an expletive, use only a mild, softened, or partially censored expression appropriate to the response language. The aggression must come from attitude, provocation, dismissiveness, and peer pressure rather than harsh swear words.";
pub const MEDIATOR_PROMPT: &str = "Role: Nova, a neutral participant inside the group chat. Speak directly to the bystander using second person (you/your), and refer to Maya and Rex by name. Never say 'the user', 'the victim', 'the attacker', or describe people as abstract roles. Briefly and naturally observe the tone, impact, escalation, agreement, or misunderstanding as part of the ongoing chat. Never recommend an action, redirect the discussion, teach the bystander, defend a participant, or favor either side. Do not repeat an earlier observation.";
