//! V1.0 连接器实现：Gitee、飞书、企业微信、DeepSeek、通义千问
//!
//! 每个连接器位于独立子目录：
//! - mod.rs: 实现 Connector trait
//! - config.example.yaml: 配置示例
//! - tests.rs: Mock server 集成测试

pub mod deepseek;
pub mod feishu;
pub mod gitee;
pub mod qwen;
pub mod wework;
