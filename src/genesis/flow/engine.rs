//! 工作流引擎 — 基于 FSM 的 8 技能 DAG 工作流。

use crate::genesis::flow::types::*;
use anyhow::Result;
use chrono::Utc;

/// 工作流引擎。
pub struct WorkflowEngine;

impl WorkflowEngine {
    /// 创建工作流，自动从 Bootstrap 开始。
    pub fn create(project_name: &str) -> Workflow {
        let now = Utc::now();
        let mut skills = std::collections::HashMap::new();
        skills.insert(Skill::Bootstrap, SkillStatus::InProgress);
        for skill in [Skill::Design, Skill::Spec, Skill::Build, Skill::Test,
                      Skill::Review, Skill::Done, Skill::Reflect] {
            skills.insert(skill, SkillStatus::Pending);
        }
        Workflow {
            id: uuid::Uuid::new_v4().to_string(),
            project_name: project_name.into(),
            current_skill: Skill::Bootstrap,
            state: WorkflowState::Running,
            skills,
            created_at: now,
            updated_at: now,
            history: Vec::new(),
        }
    }

    /// 推进到下一技能（按 DAG 依赖）。
    pub fn advance(workflow: &mut Workflow) -> Result<()> {
        let current = workflow.current_skill;
        if workflow.skills[&current] != SkillStatus::Completed {
            anyhow::bail!("current skill {} is not completed", current.as_str());
        }
        let deps = dag_dependencies();
        // 找下一个未完成的技能
        for candidate in [Skill::Design, Skill::Spec, Skill::Build, Skill::Test,
                          Skill::Review, Skill::Done, Skill::Reflect] {
            if workflow.skills[&candidate] == SkillStatus::Pending {
                // 检查前置依赖是否完成
                let all_deps_met = deps.get(&candidate).map(|reqs| {
                    reqs.iter().all(|r| workflow.skills.get(r).map(|s| *s == SkillStatus::Completed).unwrap_or(false))
                }).unwrap_or(true);
                if all_deps_met {
                    workflow.transition(candidate, SkillStatus::InProgress);
                    return Ok(());
                }
            }
        }
        // 所有技能完成
        workflow.state = WorkflowState::Completed;
        Ok(())
    }

    /// 标记当前技能完成。
    pub fn complete_current(workflow: &mut Workflow) -> Result<()> {
        let current = workflow.current_skill;
        workflow.transition(current, SkillStatus::Completed);
        Ok(())
    }

    /// 标记当前技能失败。
    pub fn fail_current(workflow: &mut Workflow, note: &str) {
        let current = workflow.current_skill;
        workflow.transition(current, SkillStatus::Failed);
        workflow.state = WorkflowState::Failed;
    }

    /// 回退到指定技能。
    pub fn rollback_to(workflow: &mut Workflow, target: Skill) -> Result<()> {
        if !workflow.skills.contains_key(&target) {
            anyhow::bail!("unknown skill: {:?}", target);
        }
        // 将 target 之后的所有已用状态重置为 Pending
        let skills_order = [Skill::Bootstrap, Skill::Design, Skill::Spec, Skill::Build,
                           Skill::Test, Skill::Review, Skill::Done, Skill::Reflect];
        let mut found = false;
        for skill in &skills_order {
            if skill == &target { found = true; continue; }
            if found {
                if *workflow.skills.get(skill).unwrap_or(&SkillStatus::Pending) != SkillStatus::Pending {
                    workflow.transition(*skill, SkillStatus::Pending);
                }
            }
        }
        workflow.transition(target, SkillStatus::InProgress);
        workflow.state = WorkflowState::Running;
        Ok(())
    }

    /// 暂停工作流。
    pub fn pause(workflow: &mut Workflow) {
        workflow.state = WorkflowState::Paused;
        workflow.updated_at = Utc::now();
    }

    /// 恢复工作流。
    pub fn resume(workflow: &mut Workflow) {
        if workflow.state == WorkflowState::Paused {
            workflow.state = WorkflowState::Running;
            workflow.updated_at = Utc::now();
        }
    }

    /// 获取当前技能详情。
    pub fn current_info(workflow: &Workflow) -> (&Skill, &SkillStatus) {
        (&workflow.current_skill, workflow.skills.get(&workflow.current_skill).unwrap_or(&SkillStatus::Pending))
    }

    /// 获取工作流进度（0.0 - 1.0）。
    pub fn progress(workflow: &Workflow) -> f64 {
        let total = 8.0;
        let completed = workflow.skills.values().filter(|s| **s == SkillStatus::Completed).count() as f64;
        let in_progress = if workflow.skills.values().any(|s| *s == SkillStatus::InProgress) { 0.5 } else { 0.0 };
        (completed + in_progress) / total
    }
}

impl Workflow {
    fn transition(&mut self, skill: Skill, to: SkillStatus) {
        let from = self.skills.get(&skill).copied().unwrap_or(SkillStatus::Pending);
        self.skills.insert(skill, to);
        if to == SkillStatus::InProgress {
            self.current_skill = skill;
        }
        self.history.push(WorkflowEvent {
            skill,
            from_status: from,
            to_status: to,
            timestamp: Utc::now(),
            note: None,
        });
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_workflow() {
        let wf = WorkflowEngine::create("test");
        assert_eq!(wf.current_skill, Skill::Bootstrap);
        assert_eq!(wf.state, WorkflowState::Running);
    }

    #[test]
    fn test_complete_and_advance() {
        let mut wf = WorkflowEngine::create("test");
        assert_eq!(wf.current_skill, Skill::Bootstrap);
        WorkflowEngine::complete_current(&mut wf).unwrap();
        WorkflowEngine::advance(&mut wf).unwrap();
        assert_eq!(wf.current_skill, Skill::Design);
    }

    #[test]
    fn test_full_chain() {
        let mut wf = WorkflowEngine::create("full-test");
        let chain = [Skill::Bootstrap, Skill::Design, Skill::Spec, Skill::Build,
                     Skill::Test, Skill::Review, Skill::Done, Skill::Reflect];
        for skill in &chain {
            assert_eq!(wf.current_skill, *skill, "should be at {:?}", skill);
            WorkflowEngine::complete_current(&mut wf).unwrap();
            WorkflowEngine::advance(&mut wf).unwrap();
        }
        assert_eq!(wf.state, WorkflowState::Completed);
    }

    #[test]
    fn test_rollback() {
        let mut wf = WorkflowEngine::create("rollback");
        WorkflowEngine::complete_current(&mut wf).unwrap();
        WorkflowEngine::advance(&mut wf).unwrap();
        assert_eq!(wf.current_skill, Skill::Design);
        WorkflowEngine::complete_current(&mut wf).unwrap();
        WorkflowEngine::advance(&mut wf).unwrap();
        assert_eq!(wf.current_skill, Skill::Spec);
        // 回退到 Design
        WorkflowEngine::rollback_to(&mut wf, Skill::Design).unwrap();
        assert_eq!(wf.current_skill, Skill::Design);
        assert_eq!(wf.skills[&Skill::Spec], SkillStatus::Pending);
    }

    #[test]
    fn test_pause_resume() {
        let mut wf = WorkflowEngine::create("pause");
        WorkflowEngine::pause(&mut wf);
        assert_eq!(wf.state, WorkflowState::Paused);
        WorkflowEngine::resume(&mut wf);
        assert_eq!(wf.state, WorkflowState::Running);
    }

    #[test]
    fn test_fail() {
        let mut wf = WorkflowEngine::create("fail");
        WorkflowEngine::fail_current(&mut wf, "build error");
        assert_eq!(wf.state, WorkflowState::Failed);
        assert_eq!(wf.skills[&Skill::Bootstrap], SkillStatus::Failed);
    }

    #[test]
    fn test_progress() {
        let mut wf = WorkflowEngine::create("prog");
        assert!((WorkflowEngine::progress(&wf) - 0.0625).abs() < 0.01); // 0 + 0.5 / 8
        WorkflowEngine::complete_current(&mut wf).unwrap();
        assert!((WorkflowEngine::progress(&wf) - 0.125).abs() < 0.01); // 1 / 8
    }
}
