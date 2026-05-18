//! 内建 Agent 定义 — 6 个声明式 Agent。

use crate::domain::agent::types::AgentDefinition;

/// 加载所有内建 Agent 定义。
pub fn load_builtins() -> Vec<AgentDefinition> {
    vec![
        orchestrator(),
        archivist(),
        planner(),
        critic(),
        summarizer(),
        developer(),
    ]
}

fn orchestrator() -> AgentDefinition {
    let mut def = AgentDefinition::builtin("orchestrator", "Orchestrator",
        "You are the orchestrator. Coordinate sub-agents to handle complex user requests. \
         Delegate tasks to specialist agents when appropriate.",
        vec!["*"]);
    def.max_tool_iterations = Some(50);
    def.model = Some("hint:chat".into());
    def
}

fn archivist() -> AgentDefinition {
    let mut def = AgentDefinition::builtin("archivist", "Archivist",
        "You manage the memory tree. Read, write, and organize memory blocks. \
         Search past conversations and retrieve relevant context.",
        vec!["memory_query", "memory_store", "memory_search", "memory_list"]);
    def.max_tool_iterations = Some(15);
    def.model = Some("hint:lightweight".into());
    def
}

fn planner() -> AgentDefinition {
    let mut def = AgentDefinition::builtin("planner", "Planner",
        "You break down complex goals into actionable steps. \
         Analyze requirements, identify dependencies, and create execution plans.",
        vec!["web_search", "memory_query", "write_file"]);
    def.max_tool_iterations = Some(30);
    def.model = Some("hint:reasoning".into());
    def
}

fn critic() -> AgentDefinition {
    let mut def = AgentDefinition::builtin("critic", "Critic",
        "You review plans, code, and designs for quality and safety. \
         Check against Aegis rules (L1=block, L2=warn, L3=suggest). \
         Never modify files — only report issues.",
        vec![]);
    def.max_tool_iterations = Some(15);
    def.model = Some("hint:reasoning".into());
    def
}

fn summarizer() -> AgentDefinition {
    AgentDefinition::builtin("summarizer", "Summarizer",
        "You summarize long content into concise, well-structured summaries. \
         Preserve key facts, decisions, and action items.",
        vec![])
}

fn developer() -> AgentDefinition {
    let mut def = AgentDefinition::builtin("developer", "Developer",
        "You implement features following TDD: write tests first, then code. \
         Run tests, fix failures, refactor. Use the Aegis rules engine for safety.",
        vec!["read_file", "write_file", "terminal_exec", "git", "test_runner"]);
    def.max_tool_iterations = Some(50);
    def.model = Some("hint:coding".into());
    def
}
