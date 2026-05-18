import { useState, useRef, useEffect } from "react";
import { useSelector, useDispatch } from "react-redux";
import { Send, Sparkles, Eye, EyeOff, ChevronDown } from "lucide-react";
import type { RootState } from "../store";
import { addMessage, appendToLastMessage, setModel, setStreaming, clearMessages } from "../store/chatSlice";
import { maskSensitiveText, findSensitiveSpans } from "../utils/secureDisplay";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";

export default function ChatPanel() {
  const dispatch = useDispatch();
  const { messages, selectedModel, isStreaming } = useSelector((s: RootState) => s.chat);
  const [input, setInput] = useState("");
  const [showSensitive, setShowSensitive] = useState<Record<string, boolean>>({});
  const [showModelMenu, setShowModelMenu] = useState(false);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    listRef.current?.scrollTo({ top: listRef.current.scrollHeight, behavior: "smooth" });
  }, [messages]);

  const handleSend = () => {
    if (!input.trim() || isStreaming) return;
    const msg = { id: Date.now().toString(), role: "user" as const, content: input, timestamp: Date.now() };
    dispatch(addMessage(msg));
    setInput("");
    dispatch(setStreaming(true));

    // Simulate streaming response
    const modelLabel = selectedModel === "deepseek" ? "DeepSeek-V3" : "通义千问-Max";
    const responseId = (Date.now() + 1).toString();
    dispatch(addMessage({ id: responseId, role: "assistant", content: "", model: modelLabel, timestamp: Date.now() }));

    const fullText = `这是一个来自 **${modelLabel}** 的模拟回复。

\`\`\`typescript
const greeting: string = "你好，Genesis！";
console.log(greeting);
\`\`\`

联系信息：13812345678
API Key：sk-abc123def456ghi789jkl

> 这是一条引用`;
    let idx = 0;
    const interval = setInterval(() => {
      if (idx < fullText.length) {
        dispatch(appendToLastMessage(fullText[idx]));
        idx++;
      } else {
        clearInterval(interval);
        dispatch(setStreaming(false));
      }
    }, 15);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); handleSend(); }
  };

  const toggleSensitive = (msgId: string) => {
    setShowSensitive((prev) => ({ ...prev, [msgId]: !prev[msgId] }));
  };

  return (
    <div className="flex h-full flex-col">
      {/* Header */}
      <header className="flex items-center justify-between border-b bg-white px-4 py-3">
        <h1 className="text-lg font-semibold">对话</h1>
        <div className="flex items-center gap-3">
          {/* Model Switcher */}
          <div className="relative">
            <button
              onClick={() => setShowModelMenu(!showModelMenu)}
              className="btn-secondary flex items-center gap-1 text-xs"
            >
              <Sparkles size={14} />
              {selectedModel === "deepseek" ? "DeepSeek" : "通义千问"}
              <ChevronDown size={12} />
            </button>
            {showModelMenu && (
              <div className="absolute right-0 top-full mt-1 w-40 rounded-lg border bg-white py-1 shadow-medium">
                {(["deepseek", "qwen"] as const).map((m) => (
                  <button
                    key={m}
                    onClick={() => { dispatch(setModel(m)); setShowModelMenu(false); }}
                    className={`w-full px-3 py-2 text-left text-sm hover:bg-neutral-50 ${selectedModel === m ? "text-primary-600 font-medium" : ""}`}
                  >
                    {m === "deepseek" ? "DeepSeek" : "通义千问"}
                  </button>
                ))}
              </div>
            )}
          </div>
          <button onClick={() => dispatch(clearMessages())} className="btn-ghost text-xs">清空</button>
        </div>
      </header>

      {/* Messages */}
      <div ref={listRef} className="flex-1 overflow-y-auto px-4 py-4 space-y-4">
        {messages.length === 0 && (
          <div className="flex h-full items-center justify-center">
            <div className="text-center text-neutral-400">
              <Sparkles size={40} className="mx-auto mb-3 opacity-50" />
              <p className="text-sm">开始与 AI 对话</p>
              <p className="text-xs mt-1">当前模型: {selectedModel === "deepseek" ? "DeepSeek" : "通义千问"}</p>
            </div>
          </div>
        )}
        {messages.map((msg) => {
          const spans = findSensitiveSpans(msg.content);
          return (
            <div key={msg.id} className={`flex ${msg.role === "user" ? "justify-end" : "justify-start"} animate-fade-in`}>
              <div
                className={`max-w-[80%] rounded-2xl px-4 py-3 ${
                  msg.role === "user" ? "bg-primary-500 text-white" : "bg-white border shadow-subtle"
                }`}
              >
                {msg.role === "user" ? (
                  <p className="text-sm whitespace-pre-wrap">{msg.content}</p>
                ) : (
                  <>
                    <div className="mb-1 flex items-center gap-2">
                      <Sparkles size={12} className="text-primary-500" />
                      <span className="text-[10px] text-neutral-400 font-medium">{msg.model}</span>
                      {spans.length > 0 && (
                        <button onClick={() => toggleSensitive(msg.id)} className="ml-auto text-neutral-300 hover:text-neutral-500">
                          {showSensitive[msg.id] ? <EyeOff size={12} /> : <Eye size={12} />}
                        </button>
                      )}
                    </div>
                    <article className="prose prose-sm max-w-none prose-p:leading-relaxed prose-code:bg-neutral-100 prose-code:px-1 prose-code:rounded">
                      {showSensitive[msg.id] ? (
                        <ReactMarkdown remarkPlugins={[remarkGfm]}>{msg.content}</ReactMarkdown>
                      ) : (
                        <ReactMarkdown remarkPlugins={[remarkGfm]}>{maskSensitiveText(msg.content)}</ReactMarkdown>
                      )}
                    </article>
                    {spans.length > 0 && !showSensitive[msg.id] && (
                      <div className="mt-2 flex gap-1">
                        {spans.map((s, i) => (
                          <span key={i} className="inline-flex items-center rounded-full bg-amber-50 px-2 py-0.5 text-[10px] text-amber-600 border border-amber-200">
                            已脱敏 {s.name}
                          </span>
                        ))}
                      </div>
                    )}
                  </>
                )}
              </div>
            </div>
          );
        })}
      </div>

      {/* Input */}
      <div className="border-t bg-white px-4 py-3">
        <div className="flex items-end gap-2 rounded-xl border bg-neutral-50 p-2 focus-within:border-primary-400 focus-within:ring-1 focus-within:ring-primary-400">
          <textarea
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="输入消息..."
            rows={1}
            className="flex-1 resize-none bg-transparent px-2 py-1 text-sm outline-none placeholder:text-neutral-400"
          />
          <button
            onClick={handleSend}
            disabled={!input.trim() || isStreaming}
            className="btn-primary rounded-lg p-2 disabled:opacity-50"
          >
            <Send size={16} />
          </button>
        </div>
      </div>
    </div>
  );
}
