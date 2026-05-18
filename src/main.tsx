import React from "react";
import ReactDOM from "react-dom/client";
import { Provider } from "react-redux";
import { PersistGate } from "redux-persist/integration/react";
import { HashRouter } from "react-router-dom";
import { store, persistor } from "./store";
import App from "./App";
import ErrorBoundary from "./components/ErrorBoundary";
import "./index.css";

// 错误处理回调
const handleError = (error: Error, errorInfo: React.ErrorInfo) => {
  console.error("Application error:", error, errorInfo);
  // 这里可以集成错误上报服务
  // 例如：Sentry, LogRocket, etc.
};

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ErrorBoundary onError={handleError}>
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
