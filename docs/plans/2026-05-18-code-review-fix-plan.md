# Genesis 代码审查修复计划

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 根据代码审查报告，系统性修复所有发现的问题

**Architecture:** 按照P0→P1→P2优先级逐步实施，每个修复独立验证

**Tech Stack:** Rust, TypeScript, React, Tauri, SQLite, AES-256-GCM

---

## 修复任务分解

### P0级别（必须修复）

#### Task 1: 添加HTTP RPC认证机制

**Files:**
- `src/main.rs` (修改)
- `src/core/auth.rs` (新建)
- `config.example.yaml` (修改)

**Step 1: 创建认证模块**

```rust
// src/core/auth.rs
use axum::http::HeaderMap;
use axum::response::Response;
use axum::middleware::Next;
use axum::extract::Request;

pub struct ApiKeyAuth {
    pub api_key: String,
}

impl ApiKeyAuth {
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }
}

pub async fn auth_middleware(
    req: Request,
    next: Next,
) -> Result<Response, axum::http::StatusCode> {
    // 从配置中获取API Key
    // 验证请求头中的Authorization
    // 返回401如果验证失败
    Ok(next.run(req).await)
}
```

**Step 2: 修改main.rs添加认证**

```rust
// 在http_server_task中添加认证中间件
async fn http_server_task(port: u16, api_key: Option<String>) {
    use axum::{routing::post, Json, Router, middleware};
    use serde_json::Value;
    info!("[http] starting on 0.0.0.0:{port}");

    let app = Router::new()
        .route("/rpc", post(rpc_handler))
        .layer(middleware::from_fn(auth_middleware));
    
    // ... 其余代码
}
```

**Step 3: 更新配置示例**

```yaml
# config.example.yaml
server:
  port: 7788
  api_key: "${GENESIS_API_KEY}"  # 可选，留空则禁用认证
```

**Step 4: 验证**

- 编译通过
- 测试无认证请求被拒绝
- 测试有认证请求通过

---

#### Task 2: 实现完整数据持久化

**Files:**
- `src/domain/nexus/ingest.rs` (新建)
- `src/domain/nexus/storage.rs` (修改)
- `src/main.rs` (修改)

**Step 1: 创建数据摄入模块**

```rust
// src/domain/nexus/ingest.rs
use crate::domain::nexus::pipeline::Pipeline;
use crate::domain::nexus::storage::NexusStorage;
use crate::core::event_bus::DomainEvent;

pub struct NexusIngest {
    pipeline: Pipeline,
    storage: NexusStorage,
}

impl NexusIngest {
    pub fn new(pipeline: Pipeline, storage: NexusStorage) -> Self {
        Self { pipeline, storage }
    }

    pub async fn ingest_raw_data(&self, source: &str, data: &[u8]) -> anyhow::Result<()> {
        // 1. 标准化
        let normalized = self.pipeline.normalize_to_markdown(
            &String::from_utf8_lossy(data),
            &SourceKind::Other(source.to_string()),
        );
        
        // 2. 分块
        let chunks = self.pipeline.chunk_by_tokens(
            &normalized,
            &SourceKind::Other(source.to_string()),
            source,
        );
        
        // 3. 存储
        for chunk in chunks {
            self.storage.store_chunk(&chunk).await?;
        }
        
        Ok(())
    }
}
```

**Step 2: 修改nexus_ingest_task**

```rust
// src/main.rs
async fn nexus_ingest_task() {
    use genesis::core::event_bus::{self, DomainEvent};
    use genesis::domain::nexus::ingest::NexusIngest;
    
    info!("[nexus] ingest worker started");
    let mut rx = event_bus::subscribe();
    
    // 创建存储和摄入实例
    let storage = NexusStorage::new("./genesis.db").await.unwrap();
    let pipeline = Pipeline::new(&MemoryConfig::default());
    let ingest = NexusIngest::new(pipeline, storage);
    
    loop {
        match rx.recv().await {
            Ok(DomainEvent::ConnectorDataReady { source, data }) => {
                info!("[nexus] ingest {} items from {}", data.len(), source);
                for item in data {
                    if let Err(e) = ingest.ingest_raw_data(&source, item.content.as_bytes()).await {
                        error!("[nexus] ingest failed: {}", e);
                    }
                }
            }
            Ok(DomainEvent::Shutdown) => { info!("[nexus] stopping"); break; }
            _ => {}
        }
    }
}
```

**Step 3: 验证**

- 编译通过
- 测试数据存储到SQLite
- 测试Markdown文件生成

---

#### Task 3: 修复unwrap()问题

**Files:**
- `src/main.rs` (修改)
- `src/domain/nexus/storage.rs` (修改)
- 其他使用unwrap()的文件

**Step 1: 修复main.rs中的unwrap()**

```rust
// src/main.rs
async fn http_server_task(port: u16) -> anyhow::Result<()> {
    // ...
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .map_err(|e| anyhow::anyhow!("Failed to bind port {}: {}", port, e))?;
    
    axum::serve(listener, app)
        .await
        .map_err(|e| anyhow::anyhow!("Server error: {}", e))?;
    
    Ok(())
}
```

**Step 2: 修复其他unwrap()**

```rust
// 扫描项目中的unwrap()使用
// 替换为适当的错误处理
```

**Step 3: 验证**

- 编译通过
- 错误情况有清晰的错误信息
- 不会panic

---

### P1级别（应该修复）

#### Task 4: 添加单元测试和集成测试

**Files:**
- `tests/unit/` (新建目录)
- `tests/integration/` (新建目录)
- 各模块测试文件

**Step 1: 创建测试基础设施**

```rust
// tests/unit/nexus_test.rs
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_normalize_to_markdown() {
        let pipeline = Pipeline::new(&MemoryConfig::default());
        let result = pipeline.normalize_to_markdown("Hello", &SourceKind::Chat);
        assert!(result.contains("<!-- source:chat -->"));
    }
    
    #[test]
    fn test_chunk_by_tokens() {
        let pipeline = Pipeline::new(&MemoryConfig::default());
        let markdown = "# Title\n\n".repeat(100);
        let chunks = pipeline.chunk_by_tokens(
            &markdown,
            &SourceKind::Chat,
            "test-source",
        );
        assert!(!chunks.is_empty());
    }
}
```

**Step 2: 创建集成测试**

```python
# tests/integration/test_http_rpc.py
import requests
import json

def test_rpc_with_auth():
    """测试带认证的RPC调用"""
    headers = {
        "Content-Type": "application/json",
        "Authorization": "Bearer test-api-key"
    }
    payload = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "core.ping"
    }
    response = requests.post(
        "http://127.0.0.1:7788/rpc",
        json=payload,
        headers=headers
    )
    assert response.status_code == 200
    assert response.json()["result"] == "pong"

def test_rpc_without_auth():
    """测试无认证的RPC调用"""
    payload = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "core.ping"
    }
    response = requests.post(
        "http://127.0.0.1:7788/rpc",
        json=payload
    )
    assert response.status_code == 401
```

**Step 3: 验证**

- 所有测试通过
- 测试覆盖率提升

---

#### Task 5: 实现配置验证

**Files:**
- `src/main.rs` (修改)
- `src/config/validation.rs` (新建)

**Step 1: 创建配置验证模块**

```rust
// src/config/validation.rs
use crate::Config;
use anyhow::{Result, Context};

impl Config {
    pub fn validate(&self) -> Result<()> {
        // 验证端口范围
        if self.server.port < 1024 || self.server.port > 65535 {
            anyhow::bail!("Invalid port: {}", self.server.port);
        }
        
        // 验证workspace路径
        if self.workspace.is_empty() {
            anyhow::bail!("Workspace path cannot be empty");
        }
        
        // 验证连接器配置
        for (name, connector) in [
            ("gitee", &self.connectors.gitee),
            ("feishu", &self.connectors.feishu),
            // ...
        ] {
            if let Some(cfg) = connector {
                if cfg.enabled && cfg.access_token.is_none() && cfg.api_key.is_none() {
                    anyhow::bail!("Connector {} is enabled but has no credentials", name);
                }
            }
        }
        
        // 验证调度器配置
        if self.scheduler.autofetch_interval_minutes == 0 {
            anyhow::bail!("autofetch_interval_minutes cannot be 0");
        }
        
        Ok(())
    }
}
```

**Step 2: 在main.rs中调用验证**

```rust
// src/main.rs
async fn main() -> Result<()> {
    // ...
    let cfg: Config = load_config().await;
    cfg.validate().context("Configuration validation failed")?;
    // ...
}
```

**Step 3: 验证**

- 无效配置有清晰的错误信息
- 有效配置通过验证

---

#### Task 6: 添加日志脱敏

**Files:**
- `src/core/logging.rs` (新建)
- `src/main.rs` (修改)

**Step 1: 创建日志脱敏模块**

```rust
// src/core/logging.rs
use regex::Regex;
use lazy_static::lazy_static;

lazy_static! {
    static ref PHONE_REGEX: Regex = Regex::new(r"1[3-9]\d{9}").unwrap();
    static ref IDCARD_REGEX: Regex = Regex::new(r"\d{17}[\dXx]").unwrap();
    static ref APIKEY_REGEX: Regex = Regex::new(r"sk-[a-zA-Z0-9]{32,}").unwrap();
}

pub fn sanitize_log(message: &str) -> String {
    let mut result = message.to_string();
    
    // 脱敏手机号
    result = PHONE_REGEX.replace_all(&result, "[PHONE-REDACTED]").to_string();
    
    // 脱敏身份证
    result = IDCARD_REGEX.replace_all(&result, "[IDCARD-REDACTED]").to_string();
    
    // 脱敏API Key
    result = APIKEY_REGEX.replace_all(&result, "[APIKEY-REDACTED]").to_string();
    
    result
}
```

**Step 2: 修改日志配置**

```rust
// src/main.rs
tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,genesis=debug".into()))
    .with_target(true)
    .with_file(true)
    .with_line_number(true)
    .json()
    .with_filter(LogSanitizeFilter)  // 添加脱敏过滤器
    .init();
```

**Step 3: 验证**

- 日志中敏感信息被脱敏
- 日志功能正常

---

### P2级别（建议修复）

#### Task 7: 优化EventBus性能

**Files:**
- `src/core/event_bus/mod.rs` (修改)

**Step 1: 优化事件克隆**

```rust
// src/core/event_bus/mod.rs
use std::sync::Arc;

// 将DomainEvent改为Arc包装
pub type SharedEvent = Arc<DomainEvent>;

pub fn publish(event: DomainEvent) {
    if let Some(tx) = BUS.get() {
        let shared_event = Arc::new(event);
        let n = tx.send(shared_event).unwrap_or(0);
        if n == 0 {
            tracing::trace!("[eventbus] event has no subscribers");
        }
    }
}

pub fn subscribe() -> broadcast::Receiver<SharedEvent> {
    BUS.get()
        .map(|tx| tx.subscribe())
        .expect("EventBus not initialized — call init() first")
}
```

**Step 2: 验证**

- 编译通过
- 性能测试显示改进

---

#### Task 8: 添加React Error Boundary

**Files:**
- `src/components/ErrorBoundary.tsx` (新建)
- `src/main.tsx` (修改)

**Step 1: 创建Error Boundary组件**

```tsx
// src/components/ErrorBoundary.tsx
import React, { Component, ErrorInfo, ReactNode } from "react";

interface Props {
  children: ReactNode;
  fallback?: ReactNode;
}

interface State {
  hasError: boolean;
  error?: Error;
}

export default class ErrorBoundary extends Component<Props, State> {
  constructor(props: Props) {
    super(props);
    this.state = { hasError: false };
  }

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error("Uncaught error:", error, errorInfo);
  }

  render() {
    if (this.state.hasError) {
      return this.props.fallback || (
        <div className="flex items-center justify-center h-screen">
          <div className="text-center">
            <h1 className="text-2xl font-bold mb-4">Something went wrong</h1>
            <p className="text-gray-600 mb-4">{this.state.error?.message}</p>
            <button
              className="px-4 py-2 bg-blue-500 text-white rounded"
              onClick={() => this.setState({ hasError: false })}
            >
              Try again
            </button>
          </div>
        </div>
      );
    }

    return this.props.children;
  }
}
```

**Step 2: 在main.tsx中使用**

```tsx
// src/main.tsx
import ErrorBoundary from "./components/ErrorBoundary";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ErrorBoundary>
      <Provider store={store}>
        <PersistGate loading={null} persistor={persistor}>
          <HashRouter>
            <App />
          </HashRouter>
        </PersistGate>
      </Provider>
    </ErrorBoundary>
  </React.StrictMode>
);
```

**Step 3: 验证**

- 组件渲染错误时显示错误边界
- 错误信息清晰

---

#### Task 9: 生成API文档

**Files:**
- `docs/api/openapi.yaml` (新建)
- `src/main.rs` (修改)

**Step 1: 创建OpenAPI规范**

```yaml
# docs/api/openapi.yaml
openapi: 3.0.3
info:
  title: Genesis Core API
  version: 1.0.0
  description: Genesis Core JSON-RPC API

servers:
  - url: http://localhost:7788
    description: Local development server

paths:
  /rpc:
    post:
      summary: JSON-RPC endpoint
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/JsonRpcRequest'
      responses:
        '200':
          description: Successful response
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/JsonRpcResponse'
        '401':
          description: Unauthorized

components:
  schemas:
    JsonRpcRequest:
      type: object
      properties:
        jsonrpc:
          type: string
          example: "2.0"
        id:
          type: integer
        method:
          type: string
        params:
          type: object
      required:
        - jsonrpc
        - id
        - method
    
    JsonRpcResponse:
      type: object
      properties:
        jsonrpc:
          type: string
        id:
          type: integer
        result:
          type: object
        error:
          type: object
```

**Step 2: 在main.rs中添加文档注释**

```rust
/// JSON-RPC 请求
#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: serde_json::Value,
    method: String,
    #[serde(default)]
    params: serde_json::Value,
}
```

**Step 3: 验证**

- OpenAPI规范有效
- 文档可读性良好

---

## 执行顺序

1. **Task 1**: 添加HTTP RPC认证机制
2. **Task 2**: 实现完整数据持久化
3. **Task 3**: 修复unwrap()问题
4. **Task 4**: 添加单元测试和集成测试
5. **Task 5**: 实现配置验证
6. **Task 6**: 添加日志脱敏
7. **Task 7**: 优化EventBus性能
8. **Task 8**: 添加React Error Boundary
9. **Task 9**: 生成API文档

---

## 验证清单

每个任务完成后，执行以下验证：

1. **编译检查**: `cargo check` 和 `pnpm build`
2. **单元测试**: `cargo test` 和 `pnpm test`
3. **集成测试**: 运行相关测试脚本
4. **功能验证**: 手动测试关键功能
5. **代码审查**: 检查代码质量

---

## 风险评估

| 任务 | 风险 | 缓解措施 |
|------|------|----------|
| Task 1 | 认证机制可能过于简单 | 添加详细的错误处理和日志 |
| Task 2 | 数据持久化可能影响性能 | 添加批量处理和缓存 |
| Task 3 | 错误处理可能过于复杂 | 使用anyhow简化错误传播 |
| Task 4 | 测试覆盖率可能不足 | 优先测试核心功能 |
| Task 5 | 配置验证可能遗漏边界情况 | 添加详细的测试用例 |

---

**计划完成时间:** 2026-05-18  
**预计总工时:** 40-50小时