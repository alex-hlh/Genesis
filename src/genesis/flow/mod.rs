//! # Flow — 8 技能 DAG 工作流引擎
//!
//! 技能链：Bootstrap → Design → Spec → Build → Test → Review → Done → Reflect
//!
//! 基于 Rust FSM，支持暂停/恢复/回退。
//! 每个技能含前置规则检查和后置规则检查。

pub mod engine;
pub mod skills;
pub mod types;

pub use engine::WorkflowEngine;
pub use types::{Skill, SkillStatus, Workflow, WorkflowState};
