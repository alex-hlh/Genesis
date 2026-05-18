import { createSlice, PayloadAction } from "@reduxjs/toolkit";

export interface Message {
  id: string;
  role: "user" | "assistant" | "tool";
  content: string;
  model?: string;
  timestamp: number;
  sensitiveFields?: string[];
}

interface ChatState {
  messages: Message[];
  selectedModel: "deepseek" | "qwen";
  isStreaming: boolean;
}

const initialState: ChatState = {
  messages: [],
  selectedModel: "deepseek",
  isStreaming: false,
};

const chatSlice = createSlice({
  name: "chat",
  initialState,
  reducers: {
    addMessage(state, action: PayloadAction<Message>) {
      state.messages.push(action.payload);
    },
    appendToLastMessage(state, action: PayloadAction<string>) {
      const last = state.messages[state.messages.length - 1];
      if (last && last.role === "assistant") last.content += action.payload;
    },
    setModel(state, action: PayloadAction<"deepseek" | "qwen">) {
      state.selectedModel = action.payload;
    },
    setStreaming(state, action: PayloadAction<boolean>) {
      state.isStreaming = action.payload;
    },
    clearMessages(state) {
      state.messages = [];
    },
  },
});

export const { addMessage, appendToLastMessage, setModel, setStreaming, clearMessages } = chatSlice.actions;
export default chatSlice.reducer;
