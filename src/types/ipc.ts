// ── Tauri IPC Type Definitions ──

export interface InvokeCommands {
  // Core
  "core:ping": { params?: void; result: string };
  "core:status": { params?: void; result: CoreStatus };

  // Config
  "config:get": { params?: void; result: AppConfig };
  "config:update": { params: Partial<AppConfig>; result: void };

  // Memory Tree
  "memory:list-blocks": { params: { level?: string; topic?: string }; result: MemoryBlockDTO[] };
  "memory:get-block": { params: { id: string }; result: MemoryBlockDTO };
  "memory:read-file": { params: { path: string }; result: string };
  "memory:write-file": { params: { path: string; content: string }; result: void };
  "memory:list-by-topic": { params: { topic: string }; result: MemoryBlockDTO[] };
  "memory:search": { params: { query: string }; result: MemoryBlockDTO[] };

  // Connectors
  "connector:authorize": { params: { type: string }; result: string };
  "connector:status": { params: { type: string }; result: ConnectorStatusDTO };
  "connector:list": { params?: void; result: ConnectorStatusDTO[] };
  "connector:disconnect": { params: { type: string }; result: void };

  // Chat / Agent
  "chat:send": { params: { message: string; model: string }; result: string };
  "chat:stream": { params: { message: string; model: string }; result: void };
  "chat:history": { params?: void; result: ChatMessageDTO[] };

  // Tasks
  "task:list": { params?: void; result: TaskDTO[] };
  "task:update": { params: { id: string; status: string }; result: void };

  // Aegis Rule Engine
  "rules:check": { params: { filePath: string; content: string }; result: RuleCheckResult[] };

  // Flow Workflow
  "flow:status": { params?: void; result: WorkflowStatusDTO };
  "flow:advance": { params?: void; result: void };

  // Dashboard
  "deploy:status": { params?: void; result: DeployStatusDTO };
  "file:read": { params: { path: string }; result: string };
  "file:write": { params: { path: string; content: string }; result: void };
}

// ── DTOs ──

export interface CoreStatus {
  version: string;
  uptime: number;
  memory_mb: number;
}

export interface AppConfig {
  model_provider: "deepseek" | "qwen";
  theme: "light" | "dark";
  language: "zh" | "en";
}

export interface MemoryBlockDTO {
  id: string;
  title: string;
  content: string;
  path: string;
  level: string;
  topic?: string;
  tags: string[];
  has_sensitive: boolean;
  score: number;
  created_at: string;
}

export interface ConnectorStatusDTO {
  id: string;
  name: string;
  type: string;
  connected: boolean;
  connected_at?: string;
}

export interface ChatMessageDTO {
  id: string;
  role: string;
  content: string;
  model?: string;
  timestamp: string;
}

export interface TaskDTO {
  id: string;
  title: string;
  status: string;
  skill: string;
  agent: string;
  created_at: string;
}

export interface RuleCheckResult {
  passed: boolean;
  rule_id: string;
  level: "L1" | "L2" | "L3";
  message: string;
}

export interface WorkflowStatusDTO {
  current_skill: string;
  state: string;
  progress: number;
}

export interface DeployStatusDTO {
  last_deployed_at?: string;
  url?: string;
  status: string;
}

// ── Backend Events ──

export type BackendEvent =
  | { type: "memory:block-inserted"; payload: { block_id: string } }
  | { type: "memory:block-updated"; payload: { block_id: string } }
  | { type: "task:state-changed"; payload: { task_id: string; status: string } }
  | { type: "agent:turn-started"; payload: { agent_id: string } }
  | { type: "agent:turn-completed"; payload: { agent_id: string; result: string } }
  | { type: "agent:tool-executed"; payload: { tool_name: string; duration_ms: number } }
  | { type: "flow:skill-changed"; payload: { skill: string } }
  | { type: "connector:status-changed"; payload: { type: string; connected: boolean } }
  | { type: "deploy:completed"; payload: { url: string } }
  | { type: "rules:violation"; payload: { rule_id: string; file: string; level: string } };
