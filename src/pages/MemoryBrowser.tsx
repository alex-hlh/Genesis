import { useState, useCallback } from "react";
import { useSelector, useDispatch } from "react-redux";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { FolderTree, FileText, Edit3, Eye, ShieldAlert } from "lucide-react";
import type { RootState } from "../store";
import { setEditing, updateBlockContent, selectBlock } from "../store/memorySlice";
import { hasSensitiveData } from "../utils/secureDisplay";

const SAMPLE_BLOCKS = [
  { id: "g1", title: "2026-05-17 项目全局摘要", content: "今日完成了 Genesis 前端骨架搭建...", path: "~/.genesis/memory/global/2026-05-17.md", level: "global" as const, tags: ["daily"], hasSensitive: false, score: 0.9, createdAt: "2026-05-17" },
  { id: "t1", title: "认证模块设计", content: "采用 JWT + refresh token 方案，手机号 138****5678 为管理员账号", path: "~/.genesis/memory/topics/auth/design.md", level: "topic" as const, topic: "auth", tags: ["design"], hasSensitive: true, score: 0.85, createdAt: "2026-05-16" },
  { id: "b1", title: "API 路由定义", content: "POST /api/v1/auth/login\n请求体: { phone, code }", path: "~/.genesis/memory/blocks/api-routes.md", level: "block" as const, tags: ["api"], hasSensitive: false, score: 0.7, createdAt: "2026-05-15" },
];

type Level = "global" | "topic" | "block";

export default function MemoryBrowser() {
  const dispatch = useDispatch();
  const { selectedId, editing } = useSelector((s: RootState) => s.memory);
  const [blocks, setBlocks] = useState(SAMPLE_BLOCKS);
  const [level, setLevel] = useState<Level>("global");
  const [editContent, setEditContent] = useState("");

  const selected = blocks.find((b) => b.id === selectedId);

  const handleSelect = (id: string) => {
    dispatch(selectBlock(id));
    const b = blocks.find((bl) => bl.id === id);
    if (b) setEditContent(b.content);
  };

  const handleEdit = useCallback(() => {
    dispatch(setEditing(true));
  }, [dispatch]);

  const handleSave = useCallback(() => {
    if (selected) {
      dispatch(updateBlockContent({ id: selected.id, content: editContent }));
      dispatch(setEditing(false));
      // TODO: invoke file write via Tauri
    }
  }, [dispatch, selected, editContent]);

  const filtered = blocks.filter((b) => level === "global" ? b.level === "global" : level === "topic" ? b.level === "topic" : true);

  return (
    <div className="flex h-full">
      {/* Sidebar — Tree Navigation */}
      <aside className="w-64 border-r bg-white p-3 flex flex-col gap-2">
        <h2 className="text-sm font-semibold text-neutral-700 mb-1">记忆树</h2>
        {(["global", "topic", "block"] as Level[]).map((l) => (
          <button key={l} onClick={() => setLevel(l)} className={`flex items-center gap-2 rounded-lg px-3 py-2 text-xs font-medium transition-colors ${level === l ? "bg-primary-50 text-primary-700" : "text-neutral-600 hover:bg-neutral-50"}`}>
            <FolderTree size={14} /> {l === "global" ? "全局摘要" : l === "topic" ? "主题" : "原始块"}
          </button>
        ))}
        <div className="mt-2 space-y-1">
          {filtered.map((b) => (
            <button key={b.id} onClick={() => handleSelect(b.id)} className={`w-full rounded-lg px-3 py-2 text-left text-xs transition-colors ${selectedId === b.id ? "bg-neutral-100 font-medium" : "hover:bg-neutral-50"}`}>
              <div className="flex items-center gap-1.5">
                <FileText size={12} className="shrink-0 text-neutral-400" />
                <span className="truncate">{b.title}</span>
                {b.hasSensitive && <ShieldAlert size={10} className="shrink-0 text-amber-500" />}
              </div>
              <div className="mt-0.5 text-[10px] text-neutral-400">{b.score.toFixed(1)} · {b.createdAt}</div>
            </button>
          ))}
        </div>
      </aside>

      {/* Content */}
      <main className="flex-1 flex flex-col overflow-hidden">
        {selected ? (
          <>
            <header className="flex items-center justify-between border-b bg-white px-4 py-3">
              <div>
                <h3 className="text-sm font-semibold">{selected.title}</h3>
                <p className="text-[10px] text-neutral-400">{selected.path}</p>
              </div>
              <div className="flex items-center gap-2">
                {selected.hasSensitive && <span className="flex items-center gap-1 rounded-full bg-amber-50 px-2 py-0.5 text-[10px] text-amber-600 border border-amber-200"><ShieldAlert size={10} />含敏感信息</span>}
                {editing ? (
                  <>
                    <button onClick={handleSave} className="btn-primary text-xs">保存</button>
                    <button onClick={() => dispatch(setEditing(false))} className="btn-ghost text-xs">取消</button>
                  </>
                ) : (
                  <button onClick={handleEdit} className="btn-secondary text-xs"><Edit3 size={12} />编辑</button>
                )}
              </div>
            </header>
            <div className="flex-1 overflow-y-auto p-4">
              {editing ? (
                <textarea value={editContent} onChange={(e) => setEditContent(e.target.value)} className="input min-h-[400px] font-mono text-sm" />
              ) : (
                <article className="prose prose-sm max-w-none prose-code:bg-neutral-100 prose-code:px-1 prose-code:rounded">
                  <ReactMarkdown remarkPlugins={[remarkGfm]}>{selected.content}</ReactMarkdown>
                </article>
              )}
            </div>
          </>
        ) : (
          <div className="flex h-full items-center justify-center text-neutral-400">
            <div className="text-center"><FolderTree size={40} className="mx-auto mb-2 opacity-30" /><p className="text-xs">选择一个记忆块查看</p></div>
          </div>
        )}
      </main>
    </div>
  );
}
