//! # 文本清洗器
//!
//! HTML → Markdown 转换、长 URL 截断、非 ASCII 清洗、冗余空白移除。

/// 清洗配置。
#[derive(Debug, Clone)]
pub struct SanitizeConfig {
    pub strip_ansi: bool,
    pub trim_whitespace: bool,
    pub dedupe_blank_lines: bool,
    pub truncate_url: bool,
    pub remove_non_ascii: bool,
}

impl Default for SanitizeConfig {
    fn default() -> Self {
        Self {
            strip_ansi: true,
            trim_whitespace: true,
            dedupe_blank_lines: true,
            truncate_url: true,
            remove_non_ascii: false,
        }
    }
}

/// 文本清洗结果。
#[derive(Debug, Clone)]
pub struct SanitizeResult {
    pub cleaned: String,
    pub url_count: usize,
    pub removed_non_ascii: usize,
}

/// 应用全部清洗步骤。
pub fn sanitize(text: &str, config: &SanitizeConfig) -> SanitizeResult {
    let mut s = text.to_string();
    let mut url_count = 0;
    let mut removed_non_ascii = 0;

    // 1. HTML → Markdown
    s = html_to_markdown(&s);

    // 2. ANSI 转义码移除
    if config.strip_ansi {
        s = strip_ansi(&s);
    }

    // 3. 长 URL 截断
    if config.truncate_url {
        let before = s.len();
        s = truncate_urls(&s, 80);
        url_count = count_urls(text);
    }

    // 4. 非 ASCII 清洗
    if config.remove_non_ascii {
        let before = s.len();
        s = s.chars().filter(|&c| c.is_ascii() || c == '\n' || c == '\t').collect();
        removed_non_ascii = before - s.len();
    }

    // 5. 冗余空白移除
    if config.trim_whitespace {
        s = trim_redundant_whitespace(&s);
    }

    // 6. 相邻空行去重
    if config.dedupe_blank_lines {
        s = dedupe_blank_lines(&s);
    }

    SanitizeResult { cleaned: s.trim().to_string(), url_count, removed_non_ascii }
}

/// HTML → Markdown 简化转换。
/// 生产环境建议使用 `html2md` crate。
fn html_to_markdown(html: &str) -> String {
    if !html.trim_start().starts_with('<') {
        return html.to_string(); // 不是 HTML，直接返回
    }
    let mut md = html.to_string();

    // 基础转换
    md = regex_replace(&md, r"(?i)<br\s*/?>", "\n");
    md = regex_replace(&md, r"(?i)</p>\s*", "\n\n");
    md = regex_replace(&md, r"(?i)<p>", "");
    md = regex_replace(&md, r"(?i)<h1[^>]*>", "# ");
    md = regex_replace(&md, r"(?i)</h1>", "\n");
    md = regex_replace(&md, r"(?i)<h2[^>]*>", "## ");
    md = regex_replace(&md, r"(?i)</h2>", "\n");
    md = regex_replace(&md, r"(?i)<h3[^>]*>", "### ");
    md = regex_replace(&md, r"(?i)</h3>", "\n");
    md = regex_replace(&md, r"(?i)<li>", "- ");
    md = regex_replace(&md, r"(?i)</li>", "");
    md = regex_replace(&md, r"(?i)<strong>", "**");
    md = regex_replace(&md, r"(?i)</strong>", "**");
    md = regex_replace(&md, r"(?i)<em>", "*");
    md = regex_replace(&md, r"(?i)</em>", "*");
    md = regex_replace(&md, r"(?i)<code>", "`");
    md = regex_replace(&md, r"(?i)</code>", "`");
    md = regex_replace(&md, r"(?i)<pre[^>]*>", "```\n");
    md = regex_replace(&md, r"(?i)</pre>", "\n```");
    md = regex_replace(&md, r#"(?i)<a\s+href="([^"]+)"[^>]*>.*?</a>"#, "$1");
    md = regex_replace(&md, r"<[^>]+>", ""); // 移除剩余标签

    md
}

/// 移除 ANSI 转义序列。
fn strip_ansi(text: &str) -> String {
    regex_replace(text, r"\x1b\[[0-9;]*[a-zA-Z]", "")
}

/// 截断长 URL 到指定最大长度，保留协议和域名。
fn truncate_urls(text: &str, max_len: usize) -> String {
    regex_replace_all(text, &URL_RE, |caps: &regex::Captures| {
        let url = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        if url.len() > max_len {
            let prefix_len = max_len.saturating_sub(3);
            let truncated: String = url.chars().take(prefix_len).collect();
            format!("{}...", truncated)
        } else {
            url.to_string()
        }
    })
}

/// 统计文本中 URL 数量。
pub fn count_urls(text: &str) -> usize {
    URL_RE.find_iter(text).count()
}

/// 移除冗余空白（连续空格 → 单个，行首尾空白）。
fn trim_redundant_whitespace(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for line in text.lines() {
        let trimmed = line.trim();
        // 压缩行内连续空格
        let compressed = regex_replace(trimmed, r" {2,}", " ");
        result.push_str(&compressed);
        result.push('\n');
    }
    result
}

/// 合并连续的空白行。
fn dedupe_blank_lines(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut last_blank = false;
    for line in text.lines() {
        let is_blank = line.trim().is_empty();
        if is_blank && last_blank {
            continue;
        }
        result.push_str(line);
        result.push('\n');
        last_blank = is_blank;
    }
    result
}

lazy_static::lazy_static! {
    static ref URL_RE: regex::Regex = regex::Regex::new(
        r"https?://[^\s<>']+|ftp://[^\s<>']+"
    ).unwrap();
}

fn regex_replace(text: &str, pattern: &str, replacement: &str) -> String {
    regex::Regex::new(pattern)
        .map(|re| re.replace(text, replacement).into_owned())
        .unwrap_or_else(|_| text.to_string())
}

fn regex_replace_all<F>(text: &str, re: &regex::Regex, f: F) -> String
where
    F: Fn(&regex::Captures) -> String,
{
    re.replace_all(text, f).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_to_markdown() {
        let html = "<h1>Title</h1><p>Hello <strong>world</strong></p>";
        let md = html_to_markdown(html);
        assert!(md.contains("# Title"));
        assert!(md.contains("**world**"));
    }

    #[test]
    fn test_strip_ansi() {
        let s = "\x1b[31mred\x1b[0m";
        assert_eq!(strip_ansi(s), "red");
    }

    #[test]
    fn test_truncate_long_url() {
        let long = format!("https://example.com/{}", "a".repeat(200));
        let result = truncate_urls(&long, 80);
        assert!(result.len() <= 83); // 80 + "..."
        assert!(result.contains("..."));
    }

    #[test]
    fn test_dedupe_blank_lines() {
        let s = "a\n\n\nb";
        assert_eq!(dedupe_blank_lines(s), "a\n\nb\n");
    }

    #[test]
    fn test_full_sanitize_pipeline() {
        let html = "<h2>Test</h2><p>Phone: 13812345678</p>";
        let config = SanitizeConfig::default();
        let result = sanitize(html, &config);
        assert!(result.cleaned.contains("## Test"));
        assert!(result.cleaned.contains("13812345678"));
    }
}
