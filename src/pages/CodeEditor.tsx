import { useState } from "react";
import { AlertTriangle, AlertCircle, Info } from "lucide-react";
import type { RuleCheckResult } from "../types/ipc";

const SAMPLE_CODE = `// 模拟代码文件
const API_KEY = "sk-abc123def456";

async function login(phone: string, password: string) {
  const query = "SELECT * FROM users WHERE phone=" + phone;
  return db.execute(query);
}

export default function App() {
  return <div>Hello</div>;
}
`;

const SAMPLE_RULES: RuleCheckResult[] = [
  { passed: false, rule_id: "L1-001", level: "L1", message: "禁止硬编码密钥: 发现 API Key" },
  { passed: false, rule_id: "L1-002", level: "L1", message: "禁止 SQL 注入: 发现字符串拼接" },
  { passed: true, rule_id: "L3-001", level: "L3", message: "通过" },
];

export default function CodeEditor() {
  const [code, setCode] = useState(SAMPLE_CODE);
  const [rules, setRules] = useState(SAMPLE_RULES);
  const [activeRule, setActiveRule] = useState<RuleCheckResult | null>(null);

  const violations = rules.filter((r) => !r.passed);

  return (
    <div className="flex h-full flex-col">
      <header className="flex items-center justify-between border-b bg-white px-4 py-3">
        <h1 className="text-lg font-semibold">代码编辑器</h1>
        <div className="flex items-center gap-2">
          <button onClick={() => {/* TODO: invoke rules check */}} className="btn-secondary text-xs">规则检查</button>
        </div>
      </header>

      <div className="flex flex-1 overflow-hidden">
        {/* Editor */}
        <div className="flex-1 relative">
          <textarea
            value={code}
            onChange={(e) => setCode(e.target.value)}
            className="absolute inset-0 w-full h-full resize-none bg-neutral-900 p-4 font-mono text-sm leading-relaxed text-green-400 outline-none"
            spellCheck={false}
          />
        </div>

        {/* Rule violations panel */}
        <aside className="w-72 border-l bg-white p-3 overflow-y-auto">
          <h2 className="flex items-center gap-2 text-sm font-semibold text-neutral-700 mb-3">
            <AlertTriangle size={14} className="text-coral-500" />
            规则检查 ({violations.length} 项违规)
          </h2>
          <div className="space-y-2">
            {rules.map((r) => (
              <div
                key={r.rule_id}
                onMouseEnter={() => setActiveRule(r)}
                onMouseLeave={() => setActiveRule(null)}
                className={`rounded-lg border p-3 text-xs cursor-default transition-colors ${
                  r.passed ? "border-sage-200 bg-sage-50" : "border-coral-200 bg-coral-50"
                } ${activeRule?.rule_id === r.rule_id ? "ring-2 ring-primary-400" : ""}`}
              >
                <div className="flex items-center gap-1.5 mb-1">
                  {r.passed ? <Info size={12} className="text-sage-500" /> : <AlertCircle size={12} className="text-coral-500" />}
                  <span className={`font-medium ${r.passed ? "text-sage-700" : "text-coral-700"}`}>{r.rule_id}</span>
                  <span className={`ml-auto rounded-full px-1.5 py-0.5 text-[10px] font-medium ${
                    r.level === "L1" ? "bg-coral-100 text-coral-700" : r.level === "L2" ? "bg-amber-100 text-amber-700" : "bg-neutral-100 text-neutral-600"
                  }`}>{r.level}</span>
                </div>
                <p className="text-neutral-600">{r.message}</p>
              </div>
            ))}
          </div>
        </aside>
      </div>
    </div>
  );
}
