import { createSlice, PayloadAction } from "@reduxjs/toolkit";

export interface MemoryBlock {
  id: string;
  title: string;
  content: string;
  path: string;
  level: "global" | "topic" | "block";
  topic?: string;
  tags: string[];
  hasSensitive: boolean;
  score: number;
  createdAt: string;
}

interface MemoryState {
  blocks: MemoryBlock[];
  selectedId: string | null;
  editing: boolean;
}

const initialState: MemoryState = {
  blocks: [],
  selectedId: null,
  editing: false,
};

const memorySlice = createSlice({
  name: "memory",
  initialState,
  reducers: {
    setBlocks(state, action: PayloadAction<MemoryBlock[]>) {
      state.blocks = action.payload;
    },
    selectBlock(state, action: PayloadAction<string>) {
      state.selectedId = action.payload;
    },
    updateBlockContent(state, action: PayloadAction<{ id: string; content: string }>) {
      const block = state.blocks.find((b) => b.id === action.payload.id);
      if (block) block.content = action.payload.content;
    },
    setEditing(state, action: PayloadAction<boolean>) {
      state.editing = action.payload;
    },
  },
});

export const { setBlocks, selectBlock, updateBlockContent, setEditing } = memorySlice.actions;
export default memorySlice.reducer;
