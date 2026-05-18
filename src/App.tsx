import { Routes, Route, Navigate } from "react-router-dom";
import BottomTabBar from "./components/layout/BottomTabBar";
import ChatPanel from "./pages/ChatPanel";
import MemoryBrowser from "./pages/MemoryBrowser";
import CodeEditor from "./pages/CodeEditor";
import Dashboard from "./pages/Dashboard";
import Settings from "./pages/Settings";
import Welcome from "./pages/Welcome";

export default function App() {
  return (
    <div className="flex h-screen flex-col overflow-hidden">
      <main className="flex-1 overflow-hidden">
        <Routes>
          <Route path="/" element={<Welcome />} />
          <Route path="/chat" element={<ChatPanel />} />
          <Route path="/memory" element={<MemoryBrowser />} />
          <Route path="/editor" element={<CodeEditor />} />
          <Route path="/dashboard" element={<Dashboard />} />
          <Route path="/settings/*" element={<Settings />} />
          <Route path="*" element={<Navigate to="/chat" replace />} />
        </Routes>
      </main>
      <BottomTabBar />
    </div>
  );
}
