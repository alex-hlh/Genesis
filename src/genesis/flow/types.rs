use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 8 技能链 — 按执行顺序定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Skill {
    Bootstrap,  // 启动引导：加载红线、状态、规则集
    Design,     // 需求讨论：一问一答 → 设计方案
    Spec,       // Spec 生成：delta spec + tasks.md
    Build,      // 编码实现：TDD 红-绿-重构
    Test,       // 测试：集成测试 + 质量门禁
    Review,     // 审查：对照 spec + Aegis 规则检查
    Done,       // 归档：merge specs + 冲突检测 + 更新状态
    Reflect,    // 反思：自检流程偏差，更新决策记录
}

impl Skill {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bootstrap => "bootstrap",
            Self::Design => "design",
            Self::Spec => "spec",
            Self::Build => "build",
            Self::Test => "test",
            Self::Review => "review",
            Self::Done => "done",
            Self::Reflect => "reflect",
        }
    }

    /// 对应的 Agent 名称。
    pub fn agent_name(&self) -> &'static str {
        match self {
            Self::Bootstrap => "orchestrator",
            Self::Design => "architect",
            Self::Spec => "architect",
            Self::Build => "developer",
            Self::Test => "qa",
            Self::Review => "critic",
            Self::Done => "release_eng",
            Self::Reflect => "knowledge_keeper",
        }
    }

    /// 技能描述。
    pub fn description(&self) -> &'static str {
        match self {
            Self::Bootstrap => "加载工程纪律、项目状态和规则集",
            Self::Design => "通过一问一答明确需求，生成技术方案",
            Self::Spec => "生成 delta spec 和 task 分解",
            Self::Build => "TDD 开发循环：先测试后代码",
            Self::Test => "运行集成测试，执行质量门禁",
            Self::Review => "对照 spec 和规则审查代码质量",
            Self::Done => "合并产物、冲突检测、归档变更",
            Self::Reflect => "回顾流程偏差，记录经验教训",
        }
    }
}

/// DAG 依赖图（前置技能列表）。
pub fn dag_dependencies() -> HashMap<Skill, Vec<Skill>> {
    let mut map = HashMap::new();
    map.insert(Skill::Bootstrap, vec![]);
    map.insert(Skill::Design, vec![Skill::Bootstrap]);
    map.insert(Skill::Spec, vec![Skill::Design]);
    map.insert(Skill::Build, vec![Skill::Spec]);
    map.insert(Skill::Test, vec![Skill::Build]);
    map.insert(Skill::Review, vec![Skill::Test]);
    map.insert(Skill::Done, vec![Skill::Review]);
    map.insert(Skill::Reflect, vec![Skill::Done]);
    map
}

/// 技能状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkillStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

/// 工作流状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkflowState {
    Running,
    Paused,
    Completed,
    Failed,
}

/// 工作流实例。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub project_name: String,
    pub current_skill: Skill,
    pub state: WorkflowState,
    pub skills: HashMap<Skill, SkillStatus>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub history: Vec<WorkflowEvent>,
}

/// 工作流事件日志。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEvent {
    pub skill: Skill,
    pub from_status: SkillStatus,
    pub to_status: SkillStatus,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub note: Option<String>,
}
