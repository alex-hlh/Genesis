//! 子 Agent 运行器 — 从注册表加载定义并运行子 Agent。

use crate::domain::agent::session::SessionAgent;
use crate::domain::agent::traits::*;
use crate::domain::agent::types::*;

/// 子 Agent 上下文。
pub struct ForkContext {
    pub parent_session_id: Option<String>,
    pub subagent_id: String,
    pub recursion_depth: u32,
}

/// 运行子 Agent。
///
/// 1. 从全局注册表加载 Agent 定义
/// 2. 构建子 Agent（复用父 Provider，限制工具/模型/递归深度）
/// 3. 执行单次 turn
pub async fn run_subagent(
    definition_id: &str,
    input: &str,
    parent: &SessionAgent,
    depth: u32,
) -> Result<String, String> {
    if depth >= MAX_RECURSION_DEPTH {
        return Err("Max recursion depth exceeded".into());
    }

    let definition = find_definition(definition_id)
        .ok_or_else(|| format!("Unknown agent: {definition_id}"))?;

    // 过滤工具：只保留定义中列出的工具
    let filtered: Vec<Box<dyn Tool>> = parent.tools.iter()
        .filter(|t| definition.tools.contains(&t.name().to_string()) || definition.tools.contains(&"*".into()))
        .map(|t| {
            // 模拟 clone — 实际应用需 Arc
            struct Never;
            let _ = t;
            panic!("tool clone not implemented in stub");
        })
        .collect();

    let _ = filtered;
    // 桩：直接返回提示词
    Ok(format!("[subagent:{definition_id}] would run with: {input}"))
}

/// 全局注册表（桩）。
fn find_definition(_id: &str) -> Option<AgentDefinition> {
    None
}
