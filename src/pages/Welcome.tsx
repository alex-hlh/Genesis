import { useNavigate } from "react-router-dom";
import { Sparkles, ArrowRight } from "lucide-react";

export default function Welcome() {
  const navigate = useNavigate();

  return (
    <div className="flex h-full flex-col items-center justify-center bg-gradient-to-b from-primary-50 to-white px-4">
      <div className="text-center max-w-md">
        <div className="mb-6 inline-flex items-center justify-center h-16 w-16 rounded-2xl bg-primary-500 shadow-soft">
          <Sparkles size={32} className="text-white" />
        </div>
        <h1 className="text-2xl font-bold text-neutral-900 mb-2">Genesis</h1>
        <p className="text-sm text-neutral-500 mb-8 leading-relaxed">个人 AI 开发操作系统<br />让每一个想法，都能成为产品</p>
        <button onClick={() => navigate("/chat")} className="btn-primary text-base px-8 py-3">
          开始使用 <ArrowRight size={16} />
        </button>
        <div className="mt-12 grid grid-cols-3 gap-4 text-center">
          {[
            { label: "国产模型", desc: "DeepSeek / 通义千问" },
            { label: "本地优先", desc: "数据安全可控" },
            { label: "工程纪律", desc: "规则引擎保障" },
          ].map(({ label, desc }) => (
            <div key={label}>
              <p className="text-xs font-medium text-neutral-700">{label}</p>
              <p className="text-[10px] text-neutral-400 mt-0.5">{desc}</p>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
