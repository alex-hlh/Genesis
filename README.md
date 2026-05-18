# Genesis — Personal AI Development Operating System

> **本地优先 · 事件驱动 · 记忆中心化 · 工程纪律严明**

Genesis 是一个面向中国用户的个人 AI 开发操作系统。它将 AI 编码助手从健忘的辅助工具转变为纪律严明的工程协作者，融合了 OpenHuman 的记忆架构、Paios 的工程纪律，以及中国生态的原生集成。

---

## 一、快速开始

```bash
# 1. 编译（Rust 后端）
cd genesis
cp config.example.yaml config.yaml   # 编辑填入 API Key
cargo build --release --bin genesis-core

# 2. 运行
./target/release/genesis-core

# 3. 测试
python tests/test_integration.py

# 4. 前端开发
cd genesis/app
pnpm install
pnpm dev          # Vite dev server (port 1420)
pnpm dev:app      # 完整 Tauri 桌面应用
```

---

## 二、系统架构

### 2.1 核心原则

| 原则 | 说明 |
|------|------|
| **单进程单体 (Single-Process Cohesion)** | 所有核心逻辑在同一个 Rust 二进制内，Tokio 异步运行时驱动，杜绝微服务复杂性 |
| **事件驱动 (Event-Driven)** | 模块间仅通过 `DomainEvent` 广播通信，禁止直接跨模块函数调用 |
| **本地优先 (Local-First)** | 所有记忆和核心数据存储在本地，SQLite + Markdown 文件，用户可读可编辑 |
| **工程纪律 (Engineering Discipline)** | 三级规则引擎（L1 红线/L2 架构/L3 风格）+ 8 技能 DAG 工作流 |
| **中国生态原生 (China-Native)** | Gitee、飞书、企业微信、DeepSeek、通义千问五个国产连接器 |

### 2.2 架构总览

```
┌─────────────────────────────────────────────────────────────────────┐
│                    Genesis Core (单一 Rust 二进制)                     │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │                     Event Bus                                │   │
│  │              broadcast::channel (capacity=1024)               │   │
│  └──┬─────────┬──────────┬──────────┬──────────┬─────────────┬──┘   │
│     │         │          │          │          │             │      │
│  ┌──▼──┐  ┌───▼───┐  ┌──▼────┐  ┌──▼────┐  ┌──▼────────┐  │      │
│  │HTTP │  │Scheduler│  │ Nexus  │  │ Agent  │ │ Task Mgr  │  │      │
│  │Server│  │Auto-fetch│ │Ingest  │  │Runtime │ │ (生命周期) │  │      │
│  │7788  │  │Subconsc.│ │Worker  │  │Worker  │ └───────────┘  │      │
│  └─────┘  └─────────┘  └───────┘  └────────┘                │      │
│                                                              │      │
│  ┌──────────────────────────────────────────────────────────┐│      │
│  │     Flow (8技能DAG) + Aegis (三级规则) + TokenJuice(压缩)   ││      │
│  └──────────────────────────────────────────────────────────┘│      │
│                                                              │      │
│  ┌──────────────────────────────────────────────────────────┐│      │
│  │  Infrastructure: SQLite | File System | reqwest | Tokio   ││      │
│  └──────────────────────────────────────────────────────────┘│      │
└────────────────────────────────────────────────────────────────────┘
                         │ Tauri IPC (invoke / event)
                         ▼
             ┌─────────────────────────┐
             │  Tauri Shell + React 19  │
             │  对话 | 记忆浏览 | 仪表盘  │
             └─────────────────────────┘
```

### 2.3 二进制入口

```
genesis-core                    # 单一二进制
  ├── src/main.rs               # 6 个 Tokio task 系统入口
  ├── src/lib.rs                # 库导出
  ├── config.example.yaml       # 全模块配置示例
  └── tests/test_integration.py # Python 集成测试
```

---

## 三、模块清单

### 3.1 核心引擎模块（`src/domain/`）

| 模块 | 路径 | 文件数 | 功能 |
|------|------|--------|------|
| **Nexus（记忆树）** | `src/domain/nexus/` | 7 | pipeline 6 步（normalize→chunk→compress→score→store→build_trees）、bucket seal 级联密封、SQLite+Markdown 双写、FTS5 全文检索、分层缓存（热/温/凉/冷） |
| **TokenJuice（压缩）** | `src/domain/tokenjuice/` | 4 | 三级压缩（低/中/高）、合规脱敏（手机/身份证/银行卡/API Key/JWT 5 种正则）、AES-256-GCM 加密原值、config.yaml 分级配置 |
| **Scheduler（调度器）** | `src/domain/scheduler/` | 5 | 优先级任务队列（4 级，指数退避重试）、Auto-fetch 循环（30min 可配）、Scoring Worker、Subconscious 反射循环（心跳+记忆回放） |
| **Connectors（连接器）** | `src/domain/connectors/` | 12 | Connector trait + 5 国产连接器（Gitee/飞书/企业微信/DeepSeek/通义千问）、OAuth2 TokenStore（AES-GCM 加密）、ProviderRegistry、指数退避重试 |
| **Inference（推理路由）** | `src/domain/inference/` | 14 | Provider trait（7 方法）、RouterProvider（按 hint/tier 路由）、DeepSeek/Ollama/Qwen Provider、RoutingPolicy（TaskCategory + RoutingHints → Local/Remote） |
| **Agent（运行时）** | `src/domain/agent/` | 10 | SessionAgent（turn 主循环 + tool_loop）、TriageEngine（关键词+LLM 评估）、Tool trait、NativeDispatcher/XmlDispatcher、PostTurnHook、SessionQueue、6 个内建 Agent 定义 |
| **EventBus（事件总线）** | `src/core/event_bus/` | 1 | 15 种 `DomainEvent`、broadcast::channel 单例、`init()` / `publish()` / `subscribe()` |

### 3.2 Genesis 特有模块（`src/genesis/`）

| 模块 | 路径 | 文件数 | 功能 |
|------|------|--------|------|
| **Aegis（规则引擎）** | `src/genesis/aegis/` | 10 | 三级规则（L1 红线阻断/L2 架构警告/L3 风格建议）、41 条规则（7 类 YAML）、中国合规 6 条、YAML 热加载、正则匹配评估 |
| **Flow（工作流引擎）** | `src/genesis/flow/` | 4 | 8 技能 DAG（Bootstrap→Design→Spec→Build→Test→Review→Done→Reflect）、暂停/恢复/回退、进度追踪、前置/后置规则检查 |

### 3.3 前端（`app/`）

| 技术 | 版本 | 用途 |
|------|------|------|
| Tauri v2 + CEF | 2.x | 桌面壳（窗口/托盘/快捷键/自动更新） |
| React | 19 | UI 框架 |
| TypeScript | ~5.8 | 类型安全 |
| Vite | 8 | 构建工具 |
| Redux Toolkit | ^2.12 | 状态管理 |
| Tailwind CSS | ^3.4 | 原子化 CSS |
| Radix UI | — | 无头 UI 组件 |
| Socket.io | ^4.8 | 实时通信 |

前端三大改造：① 国产服务替换（Gitee/飞书/企微 替代海外服务）、② 合规脱敏（手机/身份证/API Key 自动打码）、③ 本地优先（记忆树 Markdown 渲染+内联编辑）

---

## 四、6 个常驻后台 Task

| Task | 文件行 | 职责 | 通信 |
|------|--------|------|------|
| **HTTPServer** | `main.rs:150` | axum JSON-RPC (port 7788)，处理 `core.ping`/`core.status`/`connector.list` | HTTP → EventBus |
| **Scheduler** | `main.rs:175` | Auto-fetch 30min + Subconscious 5min tick | EventBus publish |
| **NexusIngest** | `main.rs:185` | 消费 `ConnectorDataReady` → 调用 Nexus pipeline → SQLite 存储 | EventBus subscribe |
| **AgentWorker** | `main.rs:196` | 消费 `TaskCreated` → SessionAgent.turn() → 工具循环 | EventBus subscribe |
| **TaskManager** | `main.rs:211` | Task 生命周期管理（创建/完成追踪） | EventBus subscribe |
| **Heartbeat** | `main.rs:223` | 每 60s 发布 `Heartbeat` 事件 | EventBus publish |

---

## 五、EventBus 事件清单

```rust
enum DomainEvent {
    // 连接器
    ConnectorDataReady { source: String, data: Vec<RawDataDto> },
    ConnectorStatusChanged { id: String, connected: bool },
    // 记忆树
    MemoryBlockInserted { block_id: String },
    MemoryTreeUpdated { tree_id: String },
    // Agent
    AgentTurnStarted { agent_id: String, task_id: String },
    AgentTurnCompleted { agent_id: String, task_id: String, result: String },
    AgentToolExecuted { tool_name: String, duration_ms: u64 },
    // 任务 / 工作流
    TaskCreated { task_id: String, skill: String },
    TaskCompleted { task_id: String },
    FlowSkillChanged { skill: String },
    // 规则引擎
    RuleViolation { rule_id: String, file: String, level: String },
    // 系统
    ConfigChanged, Heartbeat { tick: u64 }, Shutdown,
}
```

---

## 六、数据流（一个功能的完整旅程）

```
1. 用户输入 "帮我写个登录功能" (React UI)
2. Tauri IPC invoke('core_rpc_relay') → HTTP JSON-RPC (port 7788)
3. EventBus publish(TaskCreated) → AgentWorker 消费
4. SessionAgent.turn() 启动 → TriageEngine 路由到 orchestrator
5. LLM 调用 → Inference Router (DeepSeek/Qwen/Ollama)
6. Tool 执行 → Aegis 规则检查 (L1 红线) → TokenJuice 压缩
7. Nexus pipeline → normalize→chunk→compress→score→store (SQLite+Markdown)
8. Flow 推进下一技能 (Design→Spec→Build→...)
9. EventBus 广播状态变更 → 前端实时更新
```

---

## 七、Aegis 规则清单（41 条）

| 类别 | 文件 | 数量 | 级别 |
|------|------|------|------|
| L1 红线（Hard Rules） | `rules/hard-rules.yaml` | 10 | L1 阻断 |
| L2 架构（Arch Rules） | `rules/arch-rules.yaml` | 7 | L2 警告 |
| L3 风格（Style Rules） | `rules/style-rules.yaml` | 6 | L3 建议 |
| 安全（Security Rules） | `rules/security-rules.yaml` | 5 | L1/L2 |
| Git 规范（Git Rules） | `rules/git-rules.yaml` | 3 | L1/L2 |
| 测试规范（Test Rules） | `rules/test-rules.yaml` | 4 | L2/L3 |
| 中国合规（China Rules） | `rules/china-rules.yaml` | 6 | L1/L2 |
| **总计** | **7 个 YAML** | **41** | |

---

## 八、前端三大改造

### 8.1 服务生态替换
- 移除 Google/GitHub/Slack 等海外 OAuth
- 替换为 Gitee、飞书、企业微信、DeepSeek、通义千问
- 模型切换器仅显示国产模型

### 8.2 合规性增强
- 5 种敏感信息正则：手机号 / 身份证 / API Key / JWT / 银行卡
- 默认 `***` 打码显示，点击眼睛图标还原
- AES-256-GCM 加密敏感原值

### 8.3 本地优先设计
- 记忆块以 Markdown 渲染，支持内联编辑
- 文件路径指向 `~/.genesis/memory/` 下的 `.md` 文件
- 兼容 Obsidian

---

## 九、配置参考

```yaml
# config.example.yaml — 全模块配置

server:
  port: 7788

workspace: "~/.genesis"

connectors:
  gitee:    { enabled: true, access_token: "${GITEE_TOKEN}" }
  feishu:   { enabled: false }
  wework:   { enabled: false }
  deepseek: { enabled: true, api_key: "${DEEPSEEK_API_KEY}" }
  qwen:     { enabled: false }

scheduler:
  autofetch_interval_minutes: 30
  subconscious_interval_minutes: 5

inference:
  default_model: "hint:chat"
  deepseek: { enabled: true }
  ollama:   { enabled: true, endpoint: "http://localhost:11434" }

eventbus:
  capacity: 1024

logging:
  level: "info,genesis=debug"
  json: true
```

---

## 十、项目结构

```
genesis/
├── Cargo.toml                    # Rust 依赖 + [[bin]] genesis-core
├── config.example.yaml           # 配置示例
├── src/
│   ├── lib.rs                    # 库导出
│   ├── main.rs                   # 🔄 6 个 Tokio task 入口 (280 行)
│   ├── core/
│   │   └── event_bus/            # EventBus (15 种 DomainEvent)
│   ├── domain/
│   │   ├── nexus/                # 记忆树引擎 (7 files)
│   │   ├── tokenjuice/           # 压缩引擎 (4 files)
│   │   ├── scheduler/            # 调度器 (5 files)
│   │   ├── connectors/           # 连接器 Hub (12 files, 5 国产)
│   │   ├── inference/            # 模型路由 (14 files)
│   │   └── agent/                # Agent 运行时 (10 files)
│   └── genesis/
│       ├── aegis/                # 规则引擎 (10 files, 41 条规则)
│       └── flow/                 # 工作流引擎 (4 files)
├── app/
│   ├── src/                      # React 前端 (816 files)
│   └── src-tauri/                # Tauri 桌面壳
├── tests/
│   └── test_integration.py       # Python 集成测试
├── docs/                         # 架构文档
└── target/                       # 编译产物
```

---

## 十一、开发命令

```bash
# Rust 后端
cargo check                     # 类型检查
cargo build --bin genesis-core  # 编译
cargo run --bin genesis-core    # 运行
cargo test                      # 运行全部测试
cargo test --lib nexus          # 运行模块测试
cargo fix --lib                 # 自动修复警告

# 前端
cd app
pnpm install                    # 安装依赖
pnpm dev                        # Vite 开发服务器
pnpm dev:app                    # Tauri 桌面开发
pnpm build                      # 前端构建
pnpm test                       # Vitest 单元测试

# 集成测试
python tests/test_integration.py

# Lint / Format
pnpm lint                       # ESLint
pnpm format                     # Prettier + cargo fmt
```

---

## 十二、依赖关系

```
Nexus ─── SQLite + File System
   ↑
TokenJuice ───> 正则 + AES-GCM
   ↑
Scheduler ───> tokio::time::interval
   ↑
Connectors ───> reqwest (HTTP Client)
   ↑
Inference ───> reqwest (LLM API)
   ↑
Agent ───> Inference (LLM) + Aegis (Rules) + TokenJuice (Compress)
   ↑
Flow ───> Agent (Turn) + Aegis (Check)
   ↑
EventBus ───> tokio::sync::broadcast (zero deps)
```

---

## 十三、License

GNU General Public License v3.0
