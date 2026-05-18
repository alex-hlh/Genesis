//! # Genesis Core — 模块化单体入口
//!
//! 启动顺序：
//!   1. tracing 初始化
//!   2. 加载 config.yaml
//!   3. SQLite 初始化
//!   4. EventBus init
//!   5. 注册连接器 + Agent 定义
//!   6. Spawn 6 个 Tokio task
//!   7. 等待 ctrl+c → 优雅关闭

use anyhow::Result;
use serde::Deserialize;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::signal;
use tracing::{info, warn};

// ═══════════════════════════════════════════════════════════════════════
// 配置
// ═══════════════════════════════════════════════════════════════════════

#[derive(Debug, Deserialize, Clone)]
struct Config {
    server: ServerCfg,
    #[serde(default)]
    workspace: String,
    #[serde(default)]
    connectors: ConnectorsCfg,
    #[serde(default)]
    scheduler: SchedulerCfg,
    #[serde(default)]
    inference: InferenceCfg,
    #[serde(default)]
    eventbus: EventbusCfg,
}

#[derive(Debug, Deserialize, Clone)]
struct ServerCfg { 
    #[serde(default = "default_port")] 
    port: u16,
    #[serde(default)]
    api_key: Option<String>,
}
fn default_port() -> u16 { 7788 }

#[derive(Debug, Deserialize, Clone)]
struct EventbusCfg { #[serde(default = "default_eb_cap")] capacity: usize }
fn default_eb_cap() -> usize { 1024 }
impl Default for EventbusCfg { fn default() -> Self { Self { capacity: 1024 } } }

#[derive(Debug, Deserialize, Clone)]
struct ConnectorsCfg {
    gitee: Option<EndpointCfg>, feishu: Option<EndpointCfg>,
    wework: Option<EndpointCfg>, deepseek: Option<EndpointCfg>,
    qwen: Option<EndpointCfg>,
}
impl Default for ConnectorsCfg {
    fn default() -> Self { Self { gitee: None, feishu: None, wework: None, deepseek: None, qwen: None } }
}

#[derive(Debug, Deserialize, Clone)]
struct EndpointCfg { #[serde(default)] enabled: bool, #[serde(default)] access_token: Option<String>, #[serde(default)] api_key: Option<String> }

#[derive(Debug, Deserialize, Clone)]
struct SchedulerCfg { #[serde(default = "default_af")] autofetch_interval_minutes: u32, #[serde(default = "default_sc")] subconscious_interval_minutes: u32 }
fn default_af() -> u32 { 30 }
fn default_sc() -> u32 { 5 }
impl Default for SchedulerCfg { fn default() -> Self { Self { autofetch_interval_minutes: 30, subconscious_interval_minutes: 5 } } }

#[derive(Debug, Deserialize, Clone)]
struct InferenceCfg { #[serde(default = "default_model")] default_model: String, deepseek: Option<ProviderCfg>, ollama: Option<ProviderCfg> }
fn default_model() -> String { "hint:chat".into() }
impl Default for InferenceCfg { fn default() -> Self { Self { default_model: "hint:chat".into(), deepseek: None, ollama: None } } }

#[derive(Debug, Deserialize, Clone)]
struct ProviderCfg { #[serde(default = "default_true")] enabled: bool, #[serde(default)] api_key: Option<String>, #[serde(default)] endpoint: Option<String> }
fn default_true() -> bool { true }

// ═══════════════════════════════════════════════════════════════════════
// main
// ═══════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() -> Result<()> {
    // 1. tracing (with log sanitization)
    use crate::core::logging::LogSanitizeFilter;
    
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,genesis=debug".into()))
        .with_target(true).with_file(true).with_line_number(true)
        .with_filter(LogSanitizeFilter)
        .json().init();
    info!("[boot] Genesis Core starting");

    // 2. config
    let cfg: Config = load_config().await;
    info!("[boot] config loaded (port={}, workspace={})", cfg.server.port, cfg.workspace);

    // 3. workspace
    let workspace_dir = shellexpand::tilde(&cfg.workspace).to_string();
    std::fs::create_dir_all(&workspace_dir).ok();
    info!("[boot] workspace ready: {workspace_dir}");

    // 4. EventBus
    let _tx = genesis::core::event_bus::init(cfg.eventbus.capacity);

    // 5. 注册连接器
    register_connectors(&cfg).await;

    // 6. 优雅关闭信号
    let running = Arc::new(AtomicBool::new(true));

    // ── 6 个常驻 task ──
    let http = tokio::spawn(async move {
        if let Err(e) = http_server_task(cfg.server.port, cfg.server.api_key.clone()).await {
            error!("[http] task failed: {}", e);
        }
    });
    let sched = tokio::spawn(scheduler_task(cfg.scheduler.clone()));
    let ingest = tokio::spawn(nexus_ingest_task());
    let agent = tokio::spawn(agent_worker_task());
    let tm = tokio::spawn(task_manager_task());
    let hb = tokio::spawn(heartbeat_task());

    info!("[boot] 6 workers spawned — system ready");

    // 7. ctrl+c
    signal::ctrl_c().await?;
    info!("[shutdown] signal received, initiating graceful shutdown");

    running.store(false, Ordering::SeqCst);
    genesis::core::event_bus::publish(genesis::core::event_bus::DomainEvent::Shutdown);

    for (name, handle) in [("http", http), ("scheduler", sched), ("ingest", ingest),
                           ("agent", agent), ("taskmgr", tm), ("heartbeat", hb)] {
        handle.abort();
        info!("[shutdown] {name} stopped");
    }
    info!("[shutdown] complete — goodbye");
    Ok(())
}

async fn load_config() -> Config {
    let paths = ["config.yaml", "config.example.yaml"];
    for path in &paths {
        if let Ok(content) = tokio::fs::read_to_string(path).await {
            match serde_yaml::from_str::<Config>(&content) {
                Ok(cfg) => {
                    // 验证配置
                    if let Err(e) = validate_config(&cfg) {
                        warn!("[config] validation error in {path}: {e}");
                        continue;
                    }
                    return cfg;
                }
                Err(e) => warn!("[config] parse error in {path}: {e}"),
            }
        }
    }
    warn!("[config] no config.yaml found, using defaults");
    Config {
        server: ServerCfg { port: 7788, api_key: None }, workspace: "~/.genesis".into(),
        connectors: ConnectorsCfg::default(), scheduler: SchedulerCfg::default(),
        inference: InferenceCfg::default(), eventbus: EventbusCfg { capacity: 1024 },
    }
}

fn validate_config(cfg: &Config) -> Result<()> {
    use crate::config::ConfigValidator;
    
    // 验证服务器配置
    ConfigValidator::validate_server(cfg.server.port)
        .context("Invalid server port")?;
    
    // 验证工作空间路径
    ConfigValidator::validate_workspace(&cfg.workspace)
        .context("Invalid workspace path")?;
    
    // 验证连接器配置
    if let Some(gitee) = &cfg.connectors.gitee {
        ConfigValidator::validate_connector(
            "gitee",
            gitee.enabled,
            gitee.access_token.is_some(),
            gitee.api_key.is_some(),
        )?;
    }
    if let Some(feishu) = &cfg.connectors.feishu {
        ConfigValidator::validate_connector(
            "feishu",
            feishu.enabled,
            feishu.access_token.is_some(),
            feishu.api_key.is_some(),
        )?;
    }
    if let Some(wework) = &cfg.connectors.wework {
        ConfigValidator::validate_connector(
            "wework",
            wework.enabled,
            wework.access_token.is_some(),
            wework.api_key.is_some(),
        )?;
    }
    if let Some(deepseek) = &cfg.connectors.deepseek {
        ConfigValidator::validate_connector(
            "deepseek",
            deepseek.enabled,
            deepseek.access_token.is_some(),
            deepseek.api_key.is_some(),
        )?;
    }
    if let Some(qwen) = &cfg.connectors.qwen {
        ConfigValidator::validate_connector(
            "qwen",
            qwen.enabled,
            qwen.access_token.is_some(),
            qwen.api_key.is_some(),
        )?;
    }
    
    // 验证调度器配置
    ConfigValidator::validate_scheduler(
        cfg.scheduler.autofetch_interval_minutes,
        cfg.scheduler.subconscious_interval_minutes,
    ).context("Invalid scheduler config")?;
    
    // 验证推理配置
    ConfigValidator::validate_inference(&cfg.inference.default_model)
        .context("Invalid inference config")?;
    
    // 验证事件总线配置
    ConfigValidator::validate_eventbus(cfg.eventbus.capacity)
        .context("Invalid eventbus config")?;
    
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════
// 6 个 Tokio Task
// ═══════════════════════════════════════════════════════════════════════

/// Task 1: HTTP JSON-RPC (axum 0.7)
async fn http_server_task(port: u16, api_key: Option<String>) -> anyhow::Result<()> {
    use axum::{routing::post, Json, Router, middleware};
    use serde_json::Value;
    use crate::core::auth::{ApiKeyConfig, auth_middleware};
    
    info!("[http] starting on 0.0.0.0:{port}");
    
    // 创建认证配置
    let auth_config = ApiKeyConfig::new(api_key);
    if auth_config.is_enabled() {
        info!("[http] API key authentication enabled");
    } else {
        info!("[http] API key authentication disabled");
    }

    async fn rpc_handler(Json(body): Json<Value>) -> Json<Value> {
        let method = body.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = body.get("id");
        match method {
            "core.ping" => Json(json!({"jsonrpc":"2.0","result":"pong","id":id})),
            "core.status" => Json(json!({"jsonrpc":"2.0","result":{
                "version":env!("CARGO_PKG_VERSION"),"uptime_secs":0,"memory_mb":0
            },"id":id})),
            "connector.list" => {
                let providers = genesis::domain::connectors::registry::all_providers();
                Json(json!({"jsonrpc":"2.0","result":providers,"id":id}))
            }
            _ => Json(json!({"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found"},"id":id})),
        }
    }

    let app = Router::new()
        .route("/rpc", post(rpc_handler))
        .layer(middleware::from_fn(auth_middleware))
        .with_state(auth_config);
    
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .map_err(|e| anyhow::anyhow!("Failed to bind TCP listener on port {}: {}", port, e))?;
    
    axum::serve(listener, app)
        .await
        .map_err(|e| anyhow::anyhow!("HTTP server error: {}", e))?;
    
    Ok(())
}

/// Task 2: Scheduler
async fn scheduler_task(cfg: SchedulerCfg) {
    info!("[scheduler] started (autofetch={}min, subconscious={}min)", cfg.autofetch_interval_minutes, cfg.subconscious_interval_minutes);
    let sched_cfg = genesis::domain::scheduler::types::SchedulerConfig {
        autofetch_interval_minutes: cfg.autofetch_interval_minutes,
        subconscious_interval_minutes: cfg.subconscious_interval_minutes,
        ..Default::default()
    };
    let subconscious = genesis::domain::scheduler::subconscious::SubconsciousLoop::new(&sched_cfg);
    subconscious.run().await;
}

/// Task 3: Nexus Ingest
async fn nexus_ingest_task() {
    use genesis::core::event_bus::{self, DomainEvent};
    use genesis::domain::nexus::ingest::NexusIngest;
    use genesis::domain::nexus::pipeline::Pipeline;
    use genesis::domain::nexus::storage::Storage;
    use genesis::domain::nexus::core::MemoryConfig;
    use std::path::PathBuf;
    
    info!("[nexus] ingest worker started");
    
    // 创建配置和存储
    let config = MemoryConfig::default();
    let storage = Storage::new(&config).expect("Failed to create Nexus storage");
    let pipeline = Pipeline::new(&config);
    let ingest = NexusIngest::new(pipeline, storage);
    
    let mut rx = event_bus::subscribe();
    loop {
        match rx.recv().await {
            Ok(DomainEvent::ConnectorDataReady { source, data }) => {
                info!("[nexus] ingest {} items from {}", data.len(), source);
                for (i, item) in data.iter().enumerate() {
                    if let Err(e) = ingest.ingest_raw_data(&source, &item.content).await {
                        error!("[nexus] failed to ingest item {} from {}: {}", i, source, e);
                    }
                }
            }
            Ok(DomainEvent::Shutdown) => { info!("[nexus] stopping"); break; }
            _ => {}
        }
    }
}

/// Task 4: Agent Worker
async fn agent_worker_task() {
    use genesis::core::event_bus::{self, DomainEvent};
    info!("[agent] worker started");
    let mut rx = event_bus::subscribe();
    loop {
        match rx.recv().await {
            Ok(DomainEvent::TaskCreated { task_id, skill }) => {
                info!("[agent] processing task {} (skill={})", task_id, skill);
                event_bus::publish(DomainEvent::AgentTurnStarted { agent_id: skill.clone(), task_id: task_id.clone() });
                event_bus::publish(DomainEvent::AgentTurnCompleted { agent_id: skill, task_id, result: "ok".into() });
            }
            Ok(DomainEvent::Shutdown) => { break; }
            _ => {}
        }
    }
}

/// Task 5: Task Manager
async fn task_manager_task() {
    use genesis::core::event_bus::{self, DomainEvent};
    info!("[taskmgr] manager started");
    let mut rx = event_bus::subscribe();
    loop {
        match rx.recv().await {
            Ok(DomainEvent::TaskCreated { task_id, .. }) => info!("[taskmgr] tracking {}", task_id),
            Ok(DomainEvent::TaskCompleted { task_id, .. }) => info!("[taskmgr] completed {}", task_id),
            Ok(DomainEvent::Shutdown) => break,
            _ => {}
        }
    }
}

/// Task 6: Heartbeat
async fn heartbeat_task() {
    use genesis::core::event_bus::{self, DomainEvent};
    info!("[heartbeat] started (interval=60s)");
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
    let mut tick = 0u64;
    loop {
        interval.tick().await;
        tick += 1;
        event_bus::publish(DomainEvent::Heartbeat { tick });
        info!("[heartbeat] tick={}", tick);
    }
}

// ═══════════════════════════════════════════════════════════════════════
// 连接器注册
// ═══════════════════════════════════════════════════════════════════════

async fn register_connectors(cfg: &Config) {
    use genesis::domain::connectors::registry;
    let mut count = 0u32;
    if cfg.connectors.gitee.as_ref().map_or(false, |c| c.enabled) {
        registry::register_provider(std::sync::Arc::new(genesis::domain::connectors::providers::gitee::GiteeConnector::default()));
        count += 1;
    }
    if cfg.connectors.feishu.as_ref().map_or(false, |c| c.enabled) {
        registry::register_provider(std::sync::Arc::new(genesis::domain::connectors::providers::feishu::FeishuConnector::default()));
        count += 1;
    }
    if cfg.connectors.wework.as_ref().map_or(false, |c| c.enabled) {
        registry::register_provider(std::sync::Arc::new(genesis::domain::connectors::providers::wework::WeWorkConnector::default()));
        count += 1;
    }
    if cfg.connectors.deepseek.as_ref().map_or(false, |c| c.enabled) {
        registry::register_provider(std::sync::Arc::new(genesis::domain::connectors::providers::deepseek::DeepSeekConnector::default()));
        count += 1;
    }
    if cfg.connectors.qwen.as_ref().map_or(false, |c| c.enabled) {
        registry::register_provider(std::sync::Arc::new(genesis::domain::connectors::providers::qwen::QwenConnector::default()));
        count += 1;
    }
    info!("[boot] registered {} connector(s)", count);
}
