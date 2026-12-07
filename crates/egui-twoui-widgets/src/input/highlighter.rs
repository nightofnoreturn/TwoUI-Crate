use std::ops::Range;

use egui::{text::LayoutJob, Color32, TextFormat, Ui};
use egui_twoui_tokens::{font_id, theme_from_ui, TwoUiFontWeight};

/// Token-based case-insensitive text highlighter for search results and autocomplete lists.
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchHighlighter {
    highlight_color: Option<Color32>,
    bold_match: bool,
}

impl SearchHighlighter {
    /// Creates a highlighter with accent color and SemiBold emphasis on matched spans.
    pub fn new() -> Self {
        Self {
            highlight_color: None,
            bold_match: true,
        }
    }

    /// Overrides the accent color used for matched tokens.
    pub fn highlight_color(mut self, color: Color32) -> Self {
        self.highlight_color = Some(color);
        self
    }

    /// Enables or disables SemiBold weight on matched spans.
    pub fn bold_match(mut self, bold: bool) -> Self {
        self.bold_match = bold;
        self
    }

    /// Returns merged, non-overlapping UTF-8 byte ranges in `text` matching any whitespace-delimited
    /// token in `query` (case-insensitive).
    pub fn match_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
        let tokens: Vec<String> = query
            .split_whitespace()
            .filter(|t| !t.is_empty())
            .map(|t| t.to_lowercase())
            .collect();
        if text.is_empty() || tokens.is_empty() {
            return Vec::new();
        }

        // Index each Unicode scalar's byte bounds and lowercased text so slices stay UTF-8 valid.
        let mut char_spans: Vec<(usize, usize)> = Vec::new();
        let mut folded = String::with_capacity(text.len());
        let mut orig_bounds: Vec<(usize, usize)> = Vec::new();
        for (byte_start, ch) in text.char_indices() {
            let byte_end = byte_start + ch.len_utf8();
            let f_start = folded.len();
            for lc in ch.to_lowercase() {
                folded.push(lc);
            }
            let f_end = folded.len();
            char_spans.push((f_start, f_end));
            orig_bounds.push((byte_start, byte_end));
        }

        let mut ranges: Vec<Range<usize>> = Vec::new();
        for token in &tokens {
            let mut search_from = 0usize;
            while search_from < folded.len() {
                let Some(rel_idx) = folded[search_from..].find(token.as_str()) else {
                    break;
                };
                let match_f_start = search_from + rel_idx;
                let match_f_end = match_f_start + token.len();

                let first_char = char_spans
                    .iter()
                    .position(|&(_, fe)| fe > match_f_start);
                let last_char = char_spans
                    .iter()
                    .rposition(|&(fs, _)| fs < match_f_end);

                if let (Some(c0), Some(c1)) = (first_char, last_char) {
                    if c0 <= c1 {
                        ranges.push(orig_bounds[c0].0..orig_bounds[c1].1);
                    }
                }

                // Advance by at least one UTF-8 character in `folded` to avoid infinite loops.
                let next_step = folded[match_f_start..]
                    .chars()
                    .next()
                    .map_or(1, char::len_utf8);
                search_from = match_f_start + next_step;
            }
        }

        if ranges.is_empty() {
            return ranges;
        }
        ranges.sort_by_key(|r| (r.start, r.end));

        let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
        for r in ranges {
            if let Some(last) = merged.last_mut() {
                if r.start <= last.end {
                    last.end = last.end.max(r.end);
                    continue;
                }
            }
            merged.push(r);
        }
        merged
    }

    /// Builds a styled `LayoutJob` highlighting query matches within `text`.
    pub fn layout_job(
        &self,
        ui: &Ui,
        text: &str,
        query: &str,
        font_size: f32,
        base_color: Color32,
    ) -> LayoutJob {
        let hi_col = self
            .highlight_color
            .unwrap_or_else(|| theme_from_ui(ui).palette.primary_high);
        let normal_fmt = TextFormat {
            font_id: font_id(ui, font_size, TwoUiFontWeight::Regular),
            color: base_color,
            ..Default::default()
        };
        let match_fmt = TextFormat {
            font_id: font_id(
                ui,
                font_size,
                if self.bold_match {
                    TwoUiFontWeight::SemiBold
                } else {
                    TwoUiFontWeight::Regular
                },
            ),
            color: hi_col,
            ..Default::default()
        };

        let mut job = LayoutJob::default();
        let ranges = Self::match_ranges(text, query);
        if ranges.is_empty() {
            job.append(text, 0.0, normal_fmt);
            return job;
        }

        let mut cursor = 0usize;
        for range in ranges {
            if range.start > cursor {
                job.append(&text[cursor..range.start], 0.0, normal_fmt.clone());
            }
            job.append(&text[range.start..range.end], 0.0, match_fmt.clone());
            cursor = range.end;
        }
        if cursor < text.len() {
            job.append(&text[cursor..], 0.0, normal_fmt);
        }
        job
    }

    /// Builds a wrapped `LayoutJob` highlighting query matches within `text`.
    pub fn layout_job_wrapped(
        &self,
        ui: &Ui,
        text: &str,
        query: &str,
        font_size: f32,
        base_color: Color32,
        max_width: f32,
    ) -> LayoutJob {
        let mut job = self.layout_job(ui, text, query, font_size, base_color);
        job.wrap.max_width = max_width.max(1.0);
        job
    }
}

#[cfg(test)]
mod tests {
    use super::SearchHighlighter;

    #[test]
    fn empty_query_returns_no_ranges() {
        assert!(SearchHighlighter::match_ranges("Desktop Widget", "").is_empty());
        assert!(SearchHighlighter::match_ranges("Desktop Widget", "   ").is_empty());
    }

    #[test]
    fn multi_token_case_insensitive_and_merges_overlaps() {
        let text = "Smooth Desktop Filter";
        let ranges = SearchHighlighter::match_ranges(text, "desk top filt");
        assert_eq!(ranges.len(), 2);
        assert_eq!(&text[ranges[0].clone()], "Desktop");
        assert_eq!(&text[ranges[1].clone()], "Filt");
    }

    #[test]
    fn unicode_case_folding_preserves_char_boundaries() {
        let text = "Café Résumé";
        let ranges = SearchHighlighter::match_ranges(text, "café résumé");
        assert_eq!(ranges.len(), 2);
        assert_eq!(&text[ranges[0].clone()], "Café");
        assert_eq!(&text[ranges[1].clone()], "Résumé");
    }
}
