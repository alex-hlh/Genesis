import { createSlice, PayloadAction } from "@reduxjs/toolkit";

export interface ConnectorConfig {
  id: string;
  name: string;
  type: "gitee" | "feishu" | "wecom" | "deepseek" | "qwen";
  connected: boolean;
  connectedAt?: string;
}

interface ConnectorState {
  connectors: ConnectorConfig[];
}

const initialState: ConnectorState = {
  connectors: [
    { id: "gitee", name: "Gitee", type: "gitee", connected: false },
    { id: "feishu", name: "飞书", type: "feishu", connected: false },
    { id: "wecom", name: "企业微信", type: "wecom", connected: false },
    { id: "deepseek", name: "DeepSeek", type: "deepseek", connected: false },
    { id: "qwen", name: "通义千问", type: "qwen", connected: false },
  ],
};

const connectorSlice = createSlice({
  name: "connectors",
  initialState,
  reducers: {
    setConnectorStatus(state, action: PayloadAction<{ id: string; connected: boolean }>) {
      const c = state.connectors.find((c) => c.id === action.payload.id);
      if (c) {
        c.connected = action.payload.connected;
        if (action.payload.connected) c.connectedAt = new Date().toISOString();
      }
    },
  },
});

export const { setConnectorStatus } = connectorSlice.actions;
export default connectorSlice.reducer;
