// 敏感信息脱敏工具

// 正则模式
const PATTERNS = [
  { name: "phone", pattern: /1[3-9]\d{9}/g, display: (m: string) => m.replace(/(\d{3})\d{4}(\d{4})/, "$1****$2") },
  { name: "idcard", pattern: /\d{17}[\dXx]/g, display: (m: string) => m.replace(/(\d{4})\d{10}(\w{4})/, "$1**********$2") },
  { name: "apikey", pattern: /(sk-|api-|key-)[a-zA-Z0-9_-]{16,}/gi, display: () => "sk-****" },
  { name: "token", pattern: /[\w-]+\.[\w-]+\.[\w-]+/g, display: () => "jwt-****" },
  { name: "password", pattern: /(password|passwd|pwd)[=:]\s*\S+/gi, display: () => "password=****" },
];

export interface SensitiveSpan {
  start: number;
  end: number;
  original: string;
  masked: string;
  name: string;
}

export function findSensitiveSpans(text: string): SensitiveSpan[] {
  const spans: SensitiveSpan[] = [];
  for (const { name, pattern, display } of PATTERNS) {
    for (const match of text.matchAll(pattern)) {
      spans.push({
        start: match.index!,
        end: match.index! + match[0].length,
        original: match[0],
        masked: display(match[0]),
        name,
      });
    }
  }
  spans.sort((a, b) => a.start - b.start);
  return spans;
}

export function maskSensitiveText(text: string): string {
  const spans = findSensitiveSpans(text);
  if (spans.length === 0) return text;
  const parts: string[] = [];
  let last = 0;
  for (const s of spans) {
    parts.push(text.slice(last, s.start));
    parts.push(s.masked);
    last = s.end;
  }
  parts.push(text.slice(last));
  return parts.join("");
}

export function hasSensitiveData(text: string): boolean {
  return PATTERNS.some(({ pattern }) => pattern.test(text));
}
