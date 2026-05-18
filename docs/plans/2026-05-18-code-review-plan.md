# Genesis 代码审查计划

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 对 Genesis 项目进行全面深度代码审查，生成结构化审查报告

**Architecture:** 系统化审查代码质量、架构设计、安全性、性能、可维护性等维度，生成详细报告并保存到 docs 目录

**Tech Stack:** Rust, TypeScript, React, Tauri, SQLite, AES-256-GCM

---

## 审查维度

### 1. 代码质量审查
- 代码风格一致性
- 错误处理质量
- 类型安全性
- 文档完整性
- 代码重复度

### 2. 架构设计审查
- 模块化设计
- 依赖管理
- 事件驱动架构实现
- 数据流设计
- 扩展性评估

### 3. 安全性审查
- 敏感信息处理
- 输入验证
- 加密实现
- 认证机制
- 已知漏洞模式

### 4. 性能审查
- 异步实现质量
- 内存管理
- 数据库优化
- 缓存策略
- 资源泄漏风险

### 5. 可维护性审查
- 代码可读性
- 测试覆盖率
- 文档完整性
- 配置管理
- 日志质量

---

## 任务分解

### Task 1: Rust 后端核心模块审查

**Files:**
- `src/main.rs`
- `src/lib.rs`
- `src/core/event_bus/`
- `src/domain/nexus/`
- `src/domain/tokenjuice/`

**Step 1: 审查主入口和事件总线**

审查 `src/main.rs` 和 `src/core/event_bus/`:
- 事件驱动架构实现
- Tokio 任务管理
- 错误处理机制
- 事件类型定义完整性

**Step 2: 审查记忆树引擎**

审查 `src/domain/nexus/`:
- Pipeline 6 步实现
- SQLite + Markdown 双写
- FTS5 全文检索
- 分层缓存策略

**Step 3: 审查压缩引擎**

审查 `src/domain/tokenjuice/`:
- 三级压缩实现
- 合规脱敏正则
- AES-256-GCM 加密
- 配置管理

### Task 2: Rust 后端领域模块审查

**Files:**
- `src/domain/scheduler/`
- `src/domain/connectors/`
- `src/domain/inference/`
- `src/domain/agent/`

**Step 1: 审查调度器**

审查 `src/domain/scheduler/`:
- 优先级任务队列
- 指数退避重试
- Auto-fetch 循环
- Subconscious 反射循环

**Step 2: 审查连接器模块**

审查 `src/domain/connectors/`:
- Connector trait 设计
- 国产连接器实现
- OAuth2 TokenStore
- ProviderRegistry

**Step 3: 审查推理路由**

审查 `src/domain/inference/`:
- Provider trait 设计
- RouterProvider 路由逻辑
- RoutingPolicy 决策
- 模型切换实现

**Step 4: 审查 Agent 运行时**

审查 `src/domain/agent/`:
- SessionAgent 主循环
- TriageEngine 路由
- Tool trait 和 Dispatcher
- SessionQueue 管理

### Task 3: Genesis 特有模块审查

**Files:**
- `src/genesis/aegis/`
- `src/genesis/flow/`

**Step 1: 审查规则引擎**

审查 `src/genesis/aegis/`:
- 三级规则实现
- 41 条规则定义
- YAML 热加载
- 正则匹配评估

**Step 2: 审查工作流引擎**

审查 `src/genesis/flow/`:
- 8 技能 DAG 实现
- 暂停/恢复/回退机制
- 进度追踪
- 前置/后置规则检查

### Task 4: React 前端审查

**Files:**
- `src/` (React 代码)
- `app/src-tauri/` (Tauri 配置)
- `vite.config.ts`
- `tsconfig.json`

**Step 1: 审查前端架构**

审查 React 代码结构:
- 组件设计模式
- 状态管理 (Redux Toolkit)
- 路由设计
- 类型安全

**Step 2: 审查 Tauri 集成**

审查 Tauri 配置和集成:
- IPC 通信机制
- 窗口管理
- 事件处理
- 安全配置

**Step 3: 审查 UI/UX 实现**

审查界面实现:
- 响应式设计
- 国产化适配
- 合规脱敏显示
- 本地优先体验

### Task 5: 配置和测试审查

**Files:**
- `config.example.yaml`
- `tests/`
- `test/`
- `package.json`
- `Cargo.toml`

**Step 1: 审查配置管理**

审查配置文件:
- 配置结构设计
- 环境变量处理
- 默认值设置
- 安全性考虑

**Step 2: 审查测试代码**

审查测试实现:
- 单元测试覆盖
- 集成测试质量
- 测试工具使用
- 测试数据管理

**Step 3: 审查依赖管理**

审查依赖配置:
- 依赖版本管理
- 安全漏洞检查
- 依赖冲突处理
- 构建配置

### Task 6: 生成审查报告

**Files:**
- `docs/code-review-report.md`

**Step 1: 整理审查发现**

汇总所有审查维度的发现:
- 问题分类
- 严重程度评估
- 改进建议
- 最佳实践推荐

**Step 2: 生成结构化报告**

创建详细审查报告:
- 执行摘要
- 各模块审查详情
- 问题清单
- 改进路线图

**Step 3: 保存报告**

将报告保存到 `docs/code-review-report.md`

---

## 审查标准

### 代码质量标准
- 遵循 Rust 和 TypeScript 最佳实践
- 完整的错误处理
- 适当的类型注解
- 清晰的代码结构
- 必要的文档注释

### 安全性标准
- 敏感信息加密存储
- 输入验证和清理
- 安全的认证机制
- 防止常见漏洞
- 合规性要求满足

### 性能标准
- 异步操作正确实现
- 内存使用优化
- 数据库查询优化
- 缓存策略合理
- 无资源泄漏

### 可维护性标准
- 代码可读性高
- 模块化设计良好
- 测试覆盖率足够
- 文档完整准确
- 配置管理清晰

---

## 执行选项

**Plan complete and saved to `docs/plans/2026-05-18-code-review-plan.md`. Two execution options:**

**1. Subagent-Driven (this session)** - I dispatch fresh subagent per task, review between tasks, fast iteration

**2. Parallel Session (separate)** - Open new session with executing-plans, batch execution with checkpoints

**Which approach?**