import { useState } from "react";
import { CheckCircle2, Circle, Clock, Globe, Server, ArrowRight } from "lucide-react";

const SAMPLE_TASKS = [
  { id: "t1", title: "需求分析与PRD撰写", status: "done" as const, skill: "Bootstrap", agent: "Analyst", createdAt: "2026-05-17" },
  { id: "t2", title: "系统架构设计", status: "done" as const, skill: "Design", agent: "Architect", createdAt: "2026-05-17" },
  { id: "t3", title: "API 规范定义", status: "review" as const, skill: "Spec", agent: "Architect", createdAt: "2026-05-17" },
  { id: "t4", title: "用户认证模块编码", status: "in_progress" as const, skill: "Build", agent: "Developer", createdAt: "2026-05-18" },
  { id: "t5", title: "单元测试编写", status: "todo" as const, skill: "Test", agent: "QA", createdAt: "2026-05-18" },
];

const columns = [
  { key: "todo", label: "待办", icon: Circle },
  { key: "in_progress", label: "进行中", icon: Clock },
  { key: "review", label: "需确认", icon: ArrowRight },
  { key: "done", label: "完成", icon: CheckCircle2 },
] as const;

export default function Dashboard() {
  const [tasks] = useState(SAMPLE_TASKS);
  const [deployInfo] = useState({ last_deployed_at: "2026-05-18 10:30", url: "https://genesis-demo.example.com", status: "running" });

  return (
    <div className="flex h-full flex-col overflow-y-auto">
      <header className="border-b bg-white px-4 py-3">
        <h1 className="text-lg font-semibold">项目仪表盘</h1>
      </header>

      <div className="flex-1 p-4 space-y-6">
        {/* Kanban */}
        <section>
          <h2 className="text-sm font-semibold text-neutral-700 mb-3">任务看板</h2>
          <div className="grid grid-cols-4 gap-3">
            {columns.map(({ key, label, icon: Icon }) => (
              <div key={key} className="card">
                <div className="flex items-center gap-2 mb-3">
                  <Icon size={14} className="text-neutral-400" />
                  <span className="text-xs font-medium text-neutral-600">{label}</span>
                  <span className="ml-auto rounded-full bg-neutral-100 px-2 py-0.5 text-[10px] text-neutral-500">{tasks.filter((t) => t.status === key).length}</span>
                </div>
                <div className="space-y-2">
                  {tasks.filter((t) => t.status === key).map((task) => (
                    <div key={task.id} className="rounded-lg border bg-neutral-50 p-3 text-xs">
                      <p className="font-medium text-neutral-800 mb-1">{task.title}</p>
                      <p className="text-[10px] text-neutral-400">{task.agent} · {task.createdAt}</p>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </section>

        {/* Deploy Status */}
        <section>
          <h2 className="text-sm font-semibold text-neutral-700 mb-3">部署状态</h2>
          <div className="card flex items-center gap-4">
            <div className="flex items-center gap-2">
              <Globe size={16} className="text-sage-500" />
              <div>
                <p className="text-xs text-neutral-500">上次部署</p>
                <p className="text-sm font-medium">{deployInfo.last_deployed_at}</p>
              </div>
            </div>
            <div className="h-8 w-px bg-neutral-200" />
            <div className="flex items-center gap-2">
              <Server size={16} className="text-primary-500" />
              <div>
                <p className="text-xs text-neutral-500">访问 URL</p>
                <a href={deployInfo.url} target="_blank" className="text-sm font-medium text-primary-600 hover:underline">{deployInfo.url}</a>
              </div>
            </div>
            <div className="ml-auto">
              <span className="rounded-full bg-sage-50 px-3 py-1 text-xs font-medium text-sage-700 border border-sage-200">运行中</span>
            </div>
          </div>
        </section>

        {/* Workflow Progress */}
        <section>
          <h2 className="text-sm font-semibold text-neutral-700 mb-3">工作流进度</h2>
          <div className="card">
            <div className="flex items-center justify-between gap-1">
              {["Bootstrap", "Design", "Spec", "Build", "Test", "Review", "Done", "Reflect"].map((s, i) => {
                const done = i < 3;
                const current = i === 3;
                return (
                  <div key={s} className="flex flex-col items-center gap-1 flex-1">
                    <div className={`h-6 w-6 rounded-full flex items-center justify-center text-[10px] font-bold ${
                      done ? "bg-sage-500 text-white" : current ? "bg-primary-500 text-white ring-2 ring-primary-200" : "bg-neutral-200 text-neutral-400"
                    }`}>{done ? "✓" : current ? "●" : i + 1}</div>
                    <span className={`text-[9px] ${current ? "text-primary-600 font-medium" : "text-neutral-400"}`}>{s}</span>
                  </div>
                );
              })}
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
