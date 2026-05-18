import { createSlice, PayloadAction } from "@reduxjs/toolkit";

export interface Task {
  id: string;
  title: string;
  status: "todo" | "in_progress" | "review" | "done";
  skill: string;
  agent: string;
  createdAt: string;
}

interface TaskState {
  items: Task[];
}

const initialState: TaskState = { items: [] };

const taskSlice = createSlice({
  name: "tasks",
  initialState,
  reducers: {
    setTasks(state, action: PayloadAction<Task[]>) {
      state.items = action.payload;
    },
    updateTaskStatus(state, action: PayloadAction<{ id: string; status: Task["status"] }>) {
      const task = state.items.find((t) => t.id === action.payload.id);
      if (task) task.status = action.payload.status;
    },
  },
});

export const { setTasks, updateTaskStatus } = taskSlice.actions;
export default taskSlice.reducer;
