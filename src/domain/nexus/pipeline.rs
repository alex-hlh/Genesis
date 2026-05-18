//! # 数据管道
//!
//! 严格顺序：`normalize_to_markdown → chunk_by_tokens → compress → score → store → build_trees`

use crate::domain::nexus::core::*;
use crate::domain::nexus::types::*;
use chrono::{DateTime, Utc};
use std::collections::HashSet;

/// 数据管道 —— 纯函数链，无副作用。
pub struct Pipeline {
    config: MemoryConfig,
}

impl Pipeline {
    pub fn new(config: &MemoryConfig) -> Self {
        Self { config: config.clone() }
    }

    /// 第 1 步：将所有来源转为标准 Markdown + 来源溯源标签。
    ///
    /// 输入可以是任意格式的原始文本。输出始终是带有 `<!-- source:... -->`
    /// 溯源标签的 Markdown。
    pub fn normalize_to_markdown(&self, raw: &str, kind: &SourceKind) -> String {
        let tag = match kind {
            SourceKind::Chat => "chat",
            SourceKind::Email => "email",
            SourceKind::Document => "doc",
            SourceKind::Code => "code",
            SourceKind::Web => "web",
            SourceKind::Other(s) => s.as_str(),
        };
        let header = format!("<!-- source:{tag} -->\n\n");
        let body = if self.looks_like_markdown(raw) {
            raw.to_string()
        } else {
            // 非 Markdown → 代码块包裹
            format!("```\n{raw}\n```")
        };
        header + &body
    }

    /// 第 2 步：将 Markdown 切分为 ≤ 3000 token 的确定性块。
    ///
    /// 以 Markdown 标题（`# ` / `## `）为自然切分点。
    pub fn chunk_by_tokens(&self, markdown: &str, kind: &SourceKind, source_id: &str) -> Vec<Chunk> {
        let max_tokens = 3000u32;
        let lines: Vec<&str> = markdown.lines().collect();
        let mut chunks: Vec<Chunk> = Vec::new();
        let mut buffer = String::new();
        let mut buf_tokens = 0u32;
        let mut chunk_index = 0usize;
        let now = Utc::now();

        for line in &lines {
            let line_tokens = approx_token_count(line);
            let is_heading = line.starts_with("# ") || line.starts_with("## ");

            if is_heading && buf_tokens > 0 && buf_tokens + line_tokens > max_tokens {
                // 遇到新标题且 buffer 即将超限 → 保存当前块
                chunks.push(self.make_chunk(&buffer, kind, source_id, chunk_index, now));
                chunk_index += 1;
                buffer.clear();
                buf_tokens = 0;
            }

            buffer.push_str(line);
            buffer.push('\n');
            buf_tokens += line_tokens;

            if buf_tokens >= max_tokens {
                chunks.push(self.make_chunk(&buffer, kind, source_id, chunk_index, now));
                chunk_index += 1;
                buffer.clear();
                buf_tokens = 0;
            }
        }

        // 剩余 buffer
        if !buffer.trim().is_empty() {
            chunks.push(self.make_chunk(&buffer, kind, source_id, chunk_index, now));
        }

        chunks
    }

    /// 第 3 步：TokenJuice 压缩（桩实现，后续对接完整 TokenJuice）。
    pub fn compress(&self, chunk: &Chunk) -> Chunk {
        // Phase 1：直接透传。后续集成 TokenJuice 在 pipeline 中调用压缩规则。
        chunk.clone()
    }

    /// 第 4 步：评分与准入。
    ///
    /// 根据信号权重计算综合评分，低于 `drop_threshold` 则丢弃。
    pub fn score(&self, chunk: &Chunk, weights: &SignalWeights) -> ScoreResult {
        let tc = approx_token_count(&chunk.content) as f32;

        // 1. 计算各信号
        let token_count_signal = (tc / 1000.0).min(1.0);
        let unique_words_signal = unique_word_ratio(&chunk.content);
        let entity_density = (chunk.entities.len() as f32) / (tc.max(1.0));
        let metadata_w = if chunk.metadata.owner.is_some() { 1.0 } else { 0.3 };
        let source_w = 0.5;
        let interaction_w = 0.5;

        let signals = ScoreSignals {
            token_count: token_count_signal,
            unique_words: unique_words_signal,
            entity_density,
            metadata_weight: metadata_w,
            source_weight: source_w,
            interaction_weight: interaction_w,
            llm_importance: None,
        };

        // 2. 廉价信号组合
        let cheap_total = combine_cheap_only(&signals, weights);
        let tiny_entity_free = tc < TOKEN_MIN as f32 && chunk.entities.is_empty();
        let kept = !tiny_entity_free && cheap_total >= self.config.drop_threshold;
        let drop_reason = if !kept {
            Some(if tiny_entity_free {
                format!("token_count {tc} < {TOKEN_MIN} and no entities")
            } else {
                format!("total {cheap_total:.3} < threshold {:.3}", self.config.drop_threshold)
            })
        } else {
            None
        };

        ScoreResult {
            chunk_id: chunk.id.clone(),
            total: cheap_total,
            signals,
            kept,
            drop_reason,
        }
    }

    // ── 内部辅助 ──

    fn make_chunk(&self, content: &str, kind: &SourceKind, source_id: &str,
                  index: usize, now: DateTime<Utc>) -> Chunk {
        Chunk {
            id: format!("{}_{}_{}", kind.as_str_lossy(), source_id, index),
            source_kind: kind.clone(),
            source_id: source_id.to_string(),
            content: content.to_string(),
            token_count: approx_token_count(content),
            timestamp: now,
            entities: Vec::new(),
            topics: Vec::new(),
            metadata: Metadata::default(),
            score: 0.0,
        }
    }

    fn looks_like_markdown(&self, text: &str) -> bool {
        text.contains("# ") || text.contains("## ") || text.contains("```") || text.contains("|")
    }
}

// ── 全局辅助函数 ──

/// 估算 token 数（4 字符 ≈ 1 token）。
pub fn approx_token_count(text: &str) -> u32 {
    (text.len() / 4).max(1) as u32
}

/// 唯一词占比。
fn unique_word_ratio(text: &str) -> f32 {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return 0.0;
    }
    let unique: HashSet<&str> = words.iter().copied().collect();
    unique.len() as f32 / words.len() as f32
}

/// 仅用廉价信号计算总分（排除 llm_importance）。
pub fn combine_cheap_only(signals: &ScoreSignals, w: &SignalWeights) -> f32 {
    let num = signals.token_count * w.token_count
        + signals.unique_words * w.unique_words
        + signals.entity_density * w.entity_density
        + signals.metadata_weight * w.metadata
        + signals.source_weight * w.source
        + signals.interaction_weight * w.interaction;
    let denom = w.token_count + w.unique_words + w.entity_density + w.metadata + w.source + w.interaction;
    if denom == 0.0 { 0.0 } else { num / denom }
}

/// 使用全权重计算总分。
pub fn combine_full(signals: &ScoreSignals, w: &SignalWeights) -> f32 {
    let llm = signals.llm_importance.unwrap_or(0.0);
    let num = combine_cheap_only(signals, w) * (w.token_count + w.unique_words + w.entity_density + w.metadata + w.source + w.interaction)
        + llm * w.llm_importance;
    let denom = w.token_count + w.unique_words + w.entity_density + w.metadata + w.source + w.interaction + w.llm_importance;
    if denom == 0.0 { 0.0 } else { num / denom }
}

impl SourceKind {
    pub(crate) fn as_str_lossy(&self) -> &str {
        match self {
            SourceKind::Chat => "chat",
            SourceKind::Email => "email",
            SourceKind::Document => "doc",
            SourceKind::Code => "code",
            SourceKind::Web => "web",
            SourceKind::Other(s) => s.as_str(),
        }
    }
}
