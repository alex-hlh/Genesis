import { configureStore } from "@reduxjs/toolkit";
import { persistStore, persistReducer, FLUSH, REHYDRATE, PAUSE, PERSIST, PURGE, REGISTER } from "redux-persist";
import storage from "redux-persist/lib/storage";
import { combineReducers } from "@reduxjs/toolkit";
import chatReducer from "./chatSlice";
import memoryReducer from "./memorySlice";
import taskReducer from "./taskSlice";
import connectorReducer from "./connectorSlice";

const rootReducer = combineReducers({
  chat: chatReducer,
  memory: memoryReducer,
  tasks: taskReducer,
  connectors: connectorReducer,
});

const persistedReducer = persistReducer({ key: "genesis", storage, whitelist: ["connectors"] }, rootReducer);

export const store = configureStore({
  reducer: persistedReducer,
  middleware: (getDefault) =>
    getDefault({
      serializableCheck: { ignoredActions: [FLUSH, REHYDRATE, PAUSE, PERSIST, PURGE, REGISTER] },
    }),
});

export const persistor = persistStore(store);
export type RootState = ReturnType<typeof store.getState>;
export type AppDispatch = typeof store.dispatch;
