import { useLocation, useNavigate } from "react-router-dom";
import { MessageSquare, Brain, Code, LayoutDashboard, Settings } from "lucide-react";

const tabs = [
  { path: "/chat", label: "对话", icon: MessageSquare },
  { path: "/memory", label: "记忆", icon: Brain },
  { path: "/editor", label: "代码", icon: Code },
  { path: "/dashboard", label: "仪表盘", icon: LayoutDashboard },
  { path: "/settings", label: "设置", icon: Settings },
];

export default function BottomTabBar() {
  const location = useLocation();
  const navigate = useNavigate();

  return (
    <nav className="flex items-center justify-around border-t bg-white px-2 py-1">
      {tabs.map(({ path, label, icon: Icon }) => {
        const active = location.pathname.startsWith(path);
        return (
          <button
            key={path}
            onClick={() => navigate(path)}
            className={`flex flex-col items-center gap-0.5 px-4 py-2 text-xs font-medium transition-colors ${
              active ? "text-primary-600" : "text-neutral-500 hover:text-neutral-700"
            }`}
          >
            <Icon size={20} />
            {label}
          </button>
        );
      })}
    </nav>
  );
}
