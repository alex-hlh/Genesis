import { useState } from "react";
import { useSelector, useDispatch } from "react-redux";
import { Plug, Key, Settings2, Trash2, CheckCircle2, XCircle } from "lucide-react";
import type { RootState } from "../store";
import { setConnectorStatus } from "../store/connectorSlice";

const connectorIcons: Record<string, string> = {
  gitee: "🔧", feishu: "📋", wecom: "💬", deepseek: "🧠", qwen: "🌐",
};

export default function Settings() {
  const dispatch = useDispatch();
  const connectors = useSelector((s: RootState) => s.connectors.connectors);
  const [activeTab, setActiveTab] = useState<"connectors" | "general">("connectors");

  return (
    <div className="flex h-full flex-col overflow-y-auto">
      <header className="border-b bg-white px-4 py-3">
        <h1 className="text-lg font-semibold">设置</h1>
      </header>

      {/* Tabs */}
      <div className="flex gap-0 border-b bg-white px-4">
        <button onClick={() => setActiveTab("connectors")} className={`px-4 py-3 text-xs font-medium border-b-2 transition-colors ${activeTab === "connectors" ? "border-primary-500 text-primary-600" : "border-transparent text-neutral-500 hover:text-neutral-700"}`}>
          <Plug size={14} className="inline mr-1" />连接器
        </button>
        <button onClick={() => setActiveTab("general")} className={`px-4 py-3 text-xs font-medium border-b-2 transition-colors ${activeTab === "general" ? "border-primary-500 text-primary-600" : "border-transparent text-neutral-500 hover:text-neutral-700"}`}>
          <Settings2 size={14} className="inline mr-1" />通用
        </button>
      </div>

      <div className="flex-1 p-4">
        {activeTab === "connectors" ? (
          <div className="space-y-3 max-w-lg">
            <h2 className="text-sm font-semibold text-neutral-700 mb-2">第三方服务连接</h2>
            <p className="text-xs text-neutral-400 mb-4">连接你的开发工具和服务，所有凭证安全存储在本地。</p>
            {connectors.map((c) => (
              <div key={c.id} className="card flex items-center gap-3">
                <span className="text-xl">{connectorIcons[c.type] || "🔌"}</span>
                <div className="flex-1">
                  <p className="text-sm font-medium text-neutral-800">{c.name}</p>
                  <p className="text-[10px] text-neutral-400">{c.id}</p>
                </div>
                {c.connected ? (
                  <div className="flex items-center gap-2">
                    <span className="flex items-center gap-1 text-[10px] text-sage-600"><CheckCircle2 size={10} />已连接</span>
                    <button onClick={() => dispatch(setConnectorStatus({ id: c.id, connected: false }))} className="btn-ghost text-xs text-coral-500 p-1">
                      <Trash2 size={12} />
                    </button>
                  </div>
                ) : (
                  <button onClick={() => dispatch(setConnectorStatus({ id: c.id, connected: true }))} className="btn-primary text-xs">
                    <Key size={12} />连接
                  </button>
                )}
              </div>
            ))}
          </div>
        ) : (
          <div className="space-y-4 max-w-lg">
            <div className="card">
              <label className="text-xs font-medium text-neutral-700 mb-1 block">默认模型</label>
              <select className="input text-sm">
                <option>DeepSeek-V3</option>
                <option>通义千问-Max</option>
              </select>
            </div>
            <div className="card">
              <label className="text-xs font-medium text-neutral-700 mb-1 block">主题</label>
              <select className="input text-sm">
                <option>浅色</option>
                <option>深色</option>
              </select>
            </div>
            <div className="card">
              <label className="text-xs font-medium text-neutral-700 mb-1 block">语言</label>
              <select className="input text-sm">
                <option>中文</option>
                <option>English</option>
              </select>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
