import { invoke } from "@tauri-apps/api/core";
import type { InvokeCommands } from "../types/ipc";

type Command = keyof InvokeCommands;
type CommandParams<C extends Command> = InvokeCommands[C]["params"];
type CommandResult<C extends Command> = InvokeCommands[C]["result"];

export async function genesisInvoke<C extends Command>(
  cmd: C,
  params?: CommandParams<C>
): Promise<CommandResult<C>> {
  return invoke(cmd, params as any);
}

// 命名空间式封装
export const coreApi = {
  ping: () => genesisInvoke("core:ping"),
  status: () => genesisInvoke("core:status"),
};

export const memoryApi = {
  listBlocks: (level?: string, topic?: string) => genesisInvoke("memory:list-blocks", { level, topic }),
  getBlock: (id: string) => genesisInvoke("memory:get-block", { id }),
  readFile: (path: string) => genesisInvoke("memory:read-file", { path }),
  writeFile: (path: string, content: string) => genesisInvoke("memory:write-file", { path, content }),
  search: (query: string) => genesisInvoke("memory:search", { query }),
};

export const connectorApi = {
  authorize: (type: string) => genesisInvoke("connector:authorize", { type }),
  status: (type: string) => genesisInvoke("connector:status", { type }),
  list: () => genesisInvoke("connector:list"),
  disconnect: (type: string) => genesisInvoke("connector:disconnect", { type }),
};

export const chatApi = {
  send: (message: string, model: string) => genesisInvoke("chat:send", { message, model }),
  history: () => genesisInvoke("chat:history"),
};

export const taskApi = {
  list: () => genesisInvoke("task:list"),
  update: (id: string, status: string) => genesisInvoke("task:update", { id, status }),
};

export const rulesApi = {
  check: (filePath: string, content: string) => genesisInvoke("rules:check", { filePath, content }),
};

export const flowApi = {
  status: () => genesisInvoke("flow:status"),
  advance: () => genesisInvoke("flow:advance"),
};

export const deployApi = {
  status: () => genesisInvoke("deploy:status"),
};
