// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Zero-dependency Markdown-to-HTML + TOC renderer for Dossier postmortems.

use std::fmt::Write as _;

use crate::posts_catalog::FigureSlot;
use crate::ssot::SiteLang;

/// Returns the exact UTF-8 byte length of `s` after HTML entity escaping.
pub fn html_escaped_len(s: &str) -> usize {
    s.bytes()
        .map(|b| match b {
            b'&' => 5,
            b'<' | b'>' => 4,
            b'"' | b'\'' => 6,
            _ => 1,
        })
        .sum()
}

/// Appends HTML-escaped `s` directly onto `out` without intermediate allocations.
pub fn push_html_escaped(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(html_escaped_len(s));
    push_html_escaped(&mut out, s);
    out
}

fn slugify(text: &str, idx: usize) -> String {
    let mut slug = String::new();
    let mut prev_dash = true;
    for ch in text.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.len() >= 4 {
        slug
    } else {
        format!("section-{idx}")
    }
}

fn strip_backticks(s: &str) -> String {
    s.chars().filter(|&c| c != '`').collect()
}

pub fn render_inline(raw: &str) -> String {
    let mut code_spans: Vec<String> = Vec::new();
    let mut stashed = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open) = rest.find('`') {
        stashed.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(close) = after.find('`') {
            let idx = code_spans.len();
            code_spans.push(format!("<code>{}</code>", html_escape(&after[..close])));
            stashed.push_str(&format!("\x00CODE{idx}\x00"));
            rest = &after[close + 1..];
        } else {
            stashed.push('`');
            rest = after;
        }
    }
    stashed.push_str(rest);

    let escaped = html_escape(&stashed);
    let with_links = replace_markdown_links(&escaped);
    let with_bold = replace_delimited(&with_links, "**", "<strong>", "</strong>");
    let mut out = replace_delimited(&with_bold, "*", "<em>", "</em>");
    for (idx, span) in code_spans.iter().enumerate() {
        out = out.replace(&format!("\x00CODE{idx}\x00"), span);
    }
    out
}

fn replace_markdown_links(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(lb) = rest.find('[') {
        out.push_str(&rest[..lb]);
        let after_lb = &rest[lb + 1..];
        if let Some(rb_paren) = after_lb.find("](") {
            let label = &after_lb[..rb_paren];
            let after_paren = &after_lb[rb_paren + 2..];
            if let Some(rp) = after_paren.find(')') {
                let url = &after_paren[..rp];
                if (url.starts_with("https://") || url.starts_with("http://") || url.starts_with('/'))
                    && !url.contains(char::is_whitespace)
                {
                    out.push_str(&format!("<a href=\"{url}\">{label}</a>"));
                    rest = &after_paren[rp + 1..];
                    continue;
                }
            }
        }
        out.push('[');
        rest = after_lb;
    }
    out.push_str(rest);
    out
}

fn replace_delimited(s: &str, delim: &str, open_tag: &str, close_tag: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    let dlen = delim.len();
    while let Some(start) = rest.find(delim) {
        out.push_str(&rest[..start]);
        let after = &rest[start + dlen..];
        if let Some(end) = after.find(delim) {
            let inner = &after[..end];
            if !inner.is_empty() && !inner.contains(delim) {
                out.push_str(open_tag);
                out.push_str(inner);
                out.push_str(close_tag);
                rest = &after[end + dlen..];
                continue;
            }
        }
        out.push_str(delim);
        rest = after;
    }
    out.push_str(rest);
    out
}

fn is_ordered_item(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let digits = t.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 {
        let rem = &t[digits..];
        if let Some(body) = rem.strip_prefix(". ") {
            return Some(body.trim());
        }
    }
    None
}

pub fn markdown_to_article_html(
    md_text: &str,
    lang: &str,
    figures: &[FigureSlot],
) -> (String, Vec<(String, String)>) {
    let lines: Vec<&str> = md_text.lines().collect();
    let mut out = String::with_capacity(md_text.len());
    let mut toc: Vec<(String, String)> = Vec::new();
    let (mut i, n, mut h2_count) = (0_usize, lines.len(), 0_usize);

    while i < n {
        let stripped = lines[i].trim();
        if stripped.is_empty() {
            i += 1;
            continue;
        }
        if let Some(code_lang_raw) = stripped.strip_prefix("```") {
            let code_lang = code_lang_raw.trim();
            i += 1;
            let mut code_lines = Vec::new();
            while i < n && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < n {
                i += 1;
            }
            out.push_str("<div class=\"code-block\"><button class=\"copy-btn\" type=\"button\" data-copy>Copy</button><pre><code");
            if !code_lang.is_empty() {
                out.push_str(" class=\"language-");
                push_html_escaped(&mut out, code_lang);
                out.push('"');
            }
            out.push('>');
            for (idx, line) in code_lines.iter().enumerate() {
                if idx > 0 {
                    out.push('\n');
                }
                push_html_escaped(&mut out, line);
            }
            out.push_str("</code></pre></div>");
            continue;
        }
        if stripped == "---" {
            out.push_str("<hr/>");
            i += 1;
            continue;
        }
        if stripped.starts_with("> ") || stripped == ">" {
            let mut q_lines: Vec<&str> = Vec::new();
            while i < n {
                let cur = lines[i].trim();
                if let Some(body) = cur.strip_prefix("> ") {
                    q_lines.push(body.trim());
                    i += 1;
                } else if cur == ">" {
                    i += 1;
                } else {
                    break;
                }
            }
            let _ = write!(
                out,
                "<blockquote class=\"chronicle-quote\">{}</blockquote>",
                render_inline(&q_lines.join(" "))
            );
            continue;
        }
        if stripped.starts_with('#') {
            let hashes = stripped.bytes().take_while(|&b| b == b'#').count();
            if (1..=3).contains(&hashes) && stripped[hashes..].starts_with(' ') {
                let raw_heading = stripped[hashes..].trim();
                let clean_label = strip_backticks(raw_heading);
                if hashes == 2 {
                    h2_count += 1;
                    let sec_id = slugify(&clean_label, h2_count);
                    toc.push((sec_id.clone(), clean_label));
                    let _ = write!(out, "<h2 id=\"{sec_id}\">{}</h2>", render_inline(raw_heading));
                    for fig in figures {
                        if fig.after_h2 == h2_count {
                            let cap = match SiteLang::from_tag(lang) {
                                SiteLang::En => fig.caption_en,
                                SiteLang::Th => fig.caption_th,
                                SiteLang::Zh => fig.caption_zh,
                            };
                            let esc = html_escape(cap);
                            let _ = write!(
                                out,
                                "<figure class=\"diagram\" data-reveal><img class=\"svg-light\" src=\"{}\" width=\"{}\" height=\"{}\" decoding=\"async\" alt=\"{esc}\"/><img class=\"svg-dark\" src=\"{}\" width=\"{}\" height=\"{}\" decoding=\"async\" alt=\"{esc}\"/><figcaption>{esc}</figcaption></figure>",
                                fig.light_src, fig.width, fig.height, fig.dark_src, fig.width, fig.height
                            );
                        }
                    }
                } else {
                    let _ = write!(out, "<h{hashes}>{}</h{hashes}>", render_inline(raw_heading));
                }
                i += 1;
                continue;
            }
        }
        if stripped.starts_with('|') && stripped.ends_with('|') {
            let mut tbl_lines = Vec::new();
            while i < n && lines[i].trim().starts_with('|') {
                tbl_lines.push(lines[i].trim());
                i += 1;
            }
            if tbl_lines.len() >= 2 {
                let headers: Vec<&str> = tbl_lines[0].trim_matches('|').split('|').map(str::trim).collect();
                let col_count = headers.len();
                if col_count >= 5 {
                    match SiteLang::from_tag(lang) {
                        SiteLang::En => {
                            let _ = write!(out, "<div class=\"table-scroll-hint\" aria-hidden=\"true\">← Swipe table horizontally to inspect all {col_count} columns →</div>");
                        }
                        SiteLang::Th => {
                            let _ = write!(out, "<div class=\"table-scroll-hint\" aria-hidden=\"true\">← ปัดตารางไปทางซ้ายเพื่อดูครบทั้ง {col_count} คอลัมน์ →</div>");
                        }
                        SiteLang::Zh => {
                            let _ = write!(out, "<div class=\"table-scroll-hint\" aria-hidden=\"true\">← 左右滑动表格查看全部 {col_count} 列 →</div>");
                        }
                    }
                }
                out.push_str("<div class=\"table-wrap\"><table><thead><tr>");
                for h_cell in headers {
                    let _ = write!(out, "<th>{}</th>", render_inline(h_cell));
                }
                out.push_str("</tr></thead><tbody>");
                for r_line in tbl_lines.iter().skip(2) {
                    out.push_str("<tr>");
                    for cell in r_line.trim_matches('|').split('|').map(str::trim) {
                        let _ = write!(out, "<td>{}</td>", render_inline(cell));
                    }
                    out.push_str("</tr>");
                }
                out.push_str("</tbody></table></div>");
            }
            continue;
        }
        if stripped.starts_with("- ") {
            out.push_str("<ul>");
            while i < n {
                let t = lines[i].trim_start();
                if let Some(item) = t.strip_prefix("- ") {
                    let _ = write!(out, "<li>{}</li>", render_inline(item.trim()));
                    i += 1;
                } else {
                    break;
                }
            }
            out.push_str("</ul>");
            continue;
        }
        if is_ordered_item(lines[i]).is_some() {
            out.push_str("<ol>");
            while i < n {
                if let Some(item) = is_ordered_item(lines[i]) {
                    let _ = write!(out, "<li>{}</li>", render_inline(item));
                    i += 1;
                } else {
                    break;
                }
            }
            out.push_str("</ol>");
            continue;
        }
        let mut para = vec![stripped];
        i += 1;
        while i < n {
            let cur = lines[i].trim();
            if cur.is_empty()
                || cur.starts_with('#')
                || cur.starts_with("```")
                || cur.starts_with('|')
                || cur.starts_with("- ")
                || cur.starts_with("> ")
                || cur == ">"
                || cur == "---"
                || is_ordered_item(cur).is_some()
            {
                break;
            }
            para.push(cur);
            i += 1;
        }
        let _ = write!(out, "<p>{}</p>", render_inline(&para.join(" ")));
    }

    (out, toc)
}

#[cfg(test)]
mod tests {
    use super::{html_escape, html_escaped_len, markdown_to_article_html, push_html_escaped};
    use crate::posts_catalog::FigureSlot;

    #[test]
    fn html_escaped_len_matches_emitted_bytes_across_scripts_and_entities() {
        for sample in [
            "",
            "plain ascii",
            "<script attr=\"x\" 'quote'>&amp;</script>",
            "ร่วมมือวิจัย & Scoped Co-PoC 'ไทย'",
            "科研合作 & \"洁净室\" <PoC>",
        ] {
            let escaped = html_escape(sample);
            assert_eq!(escaped.len(), html_escaped_len(sample));
            let mut streamed = String::with_capacity(html_escaped_len(sample));
            let cap_before = streamed.capacity();
            push_html_escaped(&mut streamed, sample);
            assert_eq!(streamed, escaped);
            assert_eq!(streamed.capacity(), cap_before);
        }
    }

    #[test]
    fn renders_blockquotes_dynamic_table_hint_and_figure_slots() {
        let figs = [FigureSlot {
            after_h2: 1,
            light_src: "/assets/test.svg",
            dark_src: "/assets/test-dark.svg",
            width: 820,
            height: 300,
            caption_en: "Figure 1 — Test",
            caption_th: "รูปที่ 1 — ทดสอบ",
            caption_zh: "图 1 — 测试",
        }];
        let md = "## 1. Intro\n\n> Quoted physics `x = 8192`.\n\n| A | B | C | D | E | F |\n| - | - | - | - | - | - |\n| 1 | 2 | 3 | 4 | 5 | 6 |\n";
        let (html, toc) = markdown_to_article_html(md, "en", &figs);
        assert_eq!(toc.len(), 1);
        assert!(html.contains("<blockquote class=\"chronicle-quote\">Quoted physics <code>x = 8192</code>.</blockquote>"));
        assert!(html.contains("all 6 columns"));
        assert!(html.contains("/assets/test.svg\" width=\"820\" height=\"300\""));
        assert!(html.contains("/assets/test-dark.svg\" width=\"820\" height=\"300\""));
        let (zh_html, _) = markdown_to_article_html(md, "zh-Hans", &figs);
        assert!(zh_html.contains("查看全部 6 列"));
        assert!(zh_html.contains("图 1 — 测试"));
    }

    #[test]
    fn compact_block_join_preserves_block_boundaries_and_code_newlines() {
        let figs = [FigureSlot {
            after_h2: 1,
            light_src: "/assets/test.svg",
            dark_src: "/assets/test-dark.svg",
            width: 820,
            height: 340,
            caption_en: "Fig 1",
            caption_th: "รูป 1",
            caption_zh: "图 1",
        }];
        let md = "## 1. Head\n\n### Sub\n\nPara **bold** & `code`.\n\n---\n\n> Quote\n\n- u1\n- u2\n\n1. o1\n2. o2\n\n| A | B | C | D | E |\n|---|---|---|---|---|\n| 1 | 2 | 3 | 4 | 5 |\n\n```bash\ncmd1\ncmd2\n```\n\nEnd.\n";
        let (html, _) = markdown_to_article_html(md, "en", &figs);
        assert!(html.contains("</h2><figure class=\"diagram\" data-reveal>"));
        assert!(html.contains("</figure><h3>Sub</h3><p>Para <strong>bold</strong> &amp; <code>code</code>.</p><hr/><blockquote class=\"chronicle-quote\">Quote</blockquote><ul><li>u1</li><li>u2</li></ul><ol><li>o1</li><li>o2</li></ol><div class=\"table-scroll-hint\""));
        assert!(html.contains("</table></div><div class=\"code-block\">"));
        assert!(html.contains("<pre><code class=\"language-bash\">cmd1\ncmd2</code></pre></div><p>End.</p>"));

        // Negative / boundary cases: empty input, whitespace-only, and unclosed code fence.
        let (empty_html, empty_toc) = markdown_to_article_html("", "en", &figs);
        assert!(empty_html.is_empty() && empty_toc.is_empty());
        let (ws_html, ws_toc) = markdown_to_article_html("   \n\n  \n", "th", &figs);
        assert!(ws_html.is_empty() && ws_toc.is_empty());
        let (unclosed_html, _) = markdown_to_article_html("```rust\nlet x = 1;", "en", &[]);
        assert!(unclosed_html.contains("<pre><code class=\"language-rust\">let x = 1;</code></pre></div>"));
    }
}
