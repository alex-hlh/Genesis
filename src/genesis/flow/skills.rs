//! 技能配置 — 每个技能的 Agent 映射、工具集、规则检查。

use crate::genesis::flow::types::Skill;

/// 技能配置。
pub struct SkillConfig {
    pub skill: Skill,
    pub agent_id: String,
    pub tools: Vec<&'static str>,
    pub max_iterations: u32,
    pub pre_rule_check: bool,   // 执行前运行 Aegis 规则检查
    pub post_rule_check: bool,  // 执行后运行 Aegis 规则检查
}

/// 获取所有技能配置。
pub fn get_all_skill_configs() -> Vec<SkillConfig> {
    vec![
        SkillConfig {
            skill: Skill::Bootstrap, agent_id: "orchestrator".into(),
            tools: vec!["memory_query", "config_read", "file_read"],
            max_iterations: 5, pre_rule_check: false, post_rule_check: false,
        },
        SkillConfig {
            skill: Skill::Design, agent_id: "architect".into(),
            tools: vec!["web_search", "memory_query", "write_file"],
            max_iterations: 15, pre_rule_check: false, post_rule_check: true,
        },
        SkillConfig {
            skill: Skill::Spec, agent_id: "architect".into(),
            tools: vec!["memory_query", "write_file", "file_read"],
            max_iterations: 10, pre_rule_check: false, post_rule_check: true,
        },
        SkillConfig {
            skill: Skill::Build, agent_id: "developer".into(),
            tools: vec!["read_file", "write_file", "terminal_exec", "git"],
            max_iterations: 50, pre_rule_check: true, post_rule_check: true,
        },
        SkillConfig {
            skill: Skill::Test, agent_id: "qa".into(),
            tools: vec!["test_runner", "terminal_exec", "memory_query"],
            max_iterations: 20, pre_rule_check: false, post_rule_check: false,
        },
        SkillConfig {
            skill: Skill::Review, agent_id: "critic".into(),
            tools: vec!["static_analysis", "rule_check", "memory_query"],
            max_iterations: 10, pre_rule_check: true, post_rule_check: false,
        },
        SkillConfig {
            skill: Skill::Done, agent_id: "release_eng".into(),
            tools: vec!["docker", "cloud_api", "write_file"],
            max_iterations: 15, pre_rule_check: true, post_rule_check: false,
        },
        SkillConfig {
            skill: Skill::Reflect, agent_id: "knowledge_keeper".into(),
            tools: vec!["memory_tree", "write_file", "summary_gen"],
            max_iterations: 10, pre_rule_check: false, post_rule_check: false,
        },
    ]
}

/// 根据技能 ID 获取配置。
pub fn get_config(skill: Skill) -> SkillConfig {
    get_all_skill_configs().into_iter().find(|c| c.skill == skill)
        .expect("skill config must exist")
}
