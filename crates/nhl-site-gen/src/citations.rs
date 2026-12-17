// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Academic citation emitter: LaTeX-safe BibTeX `@techreport` builder and bilingual
//! "How to Cite" reader section derived from `PostEntry` SSOT fields.

use crate::markdown::html_escape;
use crate::posts_catalog::PostEntry;
use crate::ssot::{SiteLang, CANONICAL_ORIGIN, LAB_LOCATION_EN, SITE_NAME};

/// Escapes LaTeX/BibTeX special characters inside text fields so generated `@techreport` entries
/// compile cleanly under `pdflatex`, `xelatex`, and `biber` without unescaped `$`, `%`, or `&`.
pub fn bibtex_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\textbackslash{}"),
            '$' => out.push_str("\\$"),
            '%' => out.push_str("\\%"),
            '&' => out.push_str("\\&"),
            '#' => out.push_str("\\#"),
            '_' => out.push_str("\\_"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '~' => out.push_str("\\textasciitilde{}"),
            '\u{2192}' => out.push_str("to"),
            '\u{2014}' => out.push_str("---"),
            '\u{2013}' => out.push_str("--"),
            '\u{00D7}' => out.push('x'),
            _ => out.push(ch),
        }
    }
    out
}

/// Maps an ISO `YYYY-MM-DD` date string to a standard unbraced BibTeX 3-letter month macro.
pub fn bibtex_month_macro(iso_date: &str) -> Option<&'static str> {
    match iso_date.split('-').nth(1) {
        Some("01") => Some("jan"),
        Some("02") => Some("feb"),
        Some("03") => Some("mar"),
        Some("04") => Some("apr"),
        Some("05") => Some("may"),
        Some("06") => Some("jun"),
        Some("07") => Some("jul"),
        Some("08") => Some("aug"),
        Some("09") => Some("sep"),
        Some("10") => Some("oct"),
        Some("11") => Some("nov"),
        Some("12") => Some("dec"),
        _ => None,
    }
}

/// Returns the monograph citation title in the requested language without the SERP site suffix.
pub fn post_citation_title(post: &PostEntry, lang: &str) -> &'static str {
    match SiteLang::from_tag(lang) {
        SiteLang::Th => post.card_title_th,
        SiteLang::Zh => post.card_title_zh,
        SiteLang::En => post.card_title_en,
    }
}

/// Builds a canonical BibTeX `@techreport` entry derived from SSOT fields for a research dossier.
pub fn build_post_bibtex(post: &PostEntry, lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let key = match site_lang {
        SiteLang::Th => format!("{}_th", post.bibtex_key),
        SiteLang::Zh => format!("{}_zh", post.bibtex_key),
        SiteLang::En => post.bibtex_key.to_string(),
    };
    let title = bibtex_escape(post_citation_title(post, lang));
    let author = bibtex_escape(SITE_NAME);
    let address = bibtex_escape(LAB_LOCATION_EN);
    let number = bibtex_escape(post.report_number);
    let year = post.published_date.split('-').next().unwrap_or("2026");
    let month_line = if let Some(m) = bibtex_month_macro(post.published_date) {
        format!("  month       = {m},\n")
    } else {
        String::new()
    };
    let path = post.route_for(site_lang).canonical_path;
    let url = format!("{CANONICAL_ORIGIN}{path}");
    let bib_lang = site_lang.scholar_lang();

    format!(
        "@techreport{{{key},\n\
         \x20 author      = {{{{{author}}}}},\n\
         \x20 title       = {{{{{title}}}}},\n\
         \x20 institution = {{{{{author}}}}},\n\
         \x20 address     = {{{address}}},\n\
         \x20 type        = {{Research Dossier}},\n\
         \x20 number      = {{{number}}},\n\
         \x20 year        = {{{year}}},\n\
         {month_line}\
         \x20 language    = {{{bib_lang}}},\n\
         \x20 url         = {{{url}}}\n\
         }}"
    )
}

/// Renders the trilingual "How to Cite (BibTeX)" section embedded at the end of every dossier page.
pub fn build_post_cite_html(post: &PostEntry, lang: &str) -> String {
    let bibtex_esc = html_escape(&build_post_bibtex(post, lang));
    let report_esc = html_escape(post.report_number);
    let (heading, note, btn_lbl, btn_aria) = match SiteLang::from_tag(lang) {
        SiteLang::Th => (
            "วิธีอ้างอิงเอกสารวิจัย (BibTeX)",
            "คัดลอกรายการ @techreport ด้านล่างสำหรับ LaTeX, BibLaTeX หรือโปรแกรมจัดการบรรณานุกรม (ฝังเมทาดาทา Google Scholar ครบในส่วนหัวหน้าเว็บแล้ว)",
            "คัดลอก BibTeX",
            "คัดลอกรหัสอ้างอิง BibTeX",
        ),
        SiteLang::Zh => (
            "如何引用本技术报告（BibTeX）",
            "可直接复制下方 @techreport 条目用于 LaTeX、BibLaTeX 或文献管理软件（页面头部已嵌入完整 Google Scholar 引用元数据）。",
            "复制 BibTeX",
            "复制 BibTeX 引用条目",
        ),
        SiteLang::En => (
            "How to Cite This Monograph",
            "Cite this technical report directly in LaTeX, BibLaTeX, or reference managers (Google Scholar citation metadata is embedded in the document head).",
            "Copy BibTeX",
            "Copy BibTeX citation",
        ),
    };
    format!(
        r##"      <section id="how-to-cite" class="cite-block" aria-labelledby="how-to-cite-heading">
        <div class="cite-block-head">
          <div class="cite-head-meta">
            <span class="cite-kicker">BIBTEX · {report_esc}</span>
            <h2 id="how-to-cite-heading">{heading}</h2>
          </div>
          <button class="pill-btn cite-copy-btn" type="button" data-copy aria-label="{btn_aria}">{btn_lbl}</button>
        </div>
        <p class="cite-note">{note}</p>
        <div class="code-block cite-code-block"><pre><code class="language-bibtex">{bibtex_esc}</code></pre></div>
      </section>"##
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{bibtex_escape, bibtex_month_macro, build_post_bibtex, build_post_cite_html};
    use crate::posts_catalog::{
        POSTS, POST_01, POST_02, POST_03, POST_04, POST_05, POST_06, POST_07, POST_08,
    };

    #[test]
    fn bibtex_escape_and_techreport_generation_handle_latex_specials() {
        let raw = r"Cost $0.14 (+28% & #1_a) {x} ^~ \ H100 → H200 — 3×";
        let esc = bibtex_escape(raw);
        assert!(esc.contains(r"\$0.14"));
        assert!(esc.contains(r"+28\%"));
        assert!(esc.contains(r"\&"));
        assert!(esc.contains(r"\#1\_a"));
        assert!(esc.contains(r"\{x\}"));
        assert!(esc.contains(r"\textasciicircum{}"));
        assert!(esc.contains(r"\textasciitilde{}"));
        assert!(esc.contains(r"\textbackslash{}"));
        assert!(esc.contains("H100 to H200 --- 3x"));

        assert_eq!(bibtex_month_macro("2026-11-24"), Some("nov"));
        assert_eq!(bibtex_month_macro("2026-12-03"), Some("dec"));
        assert_eq!(bibtex_month_macro("2026-99-01"), None);
        assert_eq!(bibtex_month_macro("invalid"), None);

        let mut seen_keys = HashSet::new();
        let mut seen_reports = HashSet::new();
        for post in &POSTS {
            assert!(seen_keys.insert(post.bibtex_key), "Duplicate bibtex_key: {}", post.bibtex_key);
            assert!(
                seen_reports.insert(post.report_number),
                "Duplicate report_number: {}",
                post.report_number
            );
            for (lang, exp_bib_lang) in [("en", "en"), ("th", "th"), ("zh-Hans", "zh")] {
                let bib = build_post_bibtex(post, lang);
                assert!(bib.starts_with("@techreport{"));
                assert!(bib.contains("author      = {{NoHuman Lab}},"));
                assert!(bib.contains("address     = {Bangkok, Thailand},"));
                assert!(bib.contains(&format!("number      = {{{}}},", post.report_number)));
                assert!(bib.contains(&format!("language    = {{{exp_bib_lang}}},")));
                let opens = bib.chars().filter(|&c| c == '{').count();
                let closes = bib.chars().filter(|&c| c == '}').count();
                assert_eq!(opens, closes, "Unbalanced braces in BibTeX for {} ({lang})", post.id);
            }
        }

        let p1_bib = build_post_bibtex(&POST_01, "en");
        assert!(p1_bib.contains(r"\$0.14"));
        assert!(p1_bib.contains(r"+28\%"));
        assert!(p1_bib.contains("month       = nov,"));

        let p2_bib = build_post_bibtex(&POST_02, "th");
        assert!(p2_bib.contains("@techreport{nohumanlab2026hopper_nvfp4_moe_th,"));
        assert!(p2_bib.contains("month       = dec,"));

        let p2_zh_bib = build_post_bibtex(&POST_02, "zh-Hans");
        assert!(p2_zh_bib.contains("@techreport{nohumanlab2026hopper_nvfp4_moe_zh,"));
        assert!(p2_zh_bib.contains("language    = {zh},"));

        let p3_html = build_post_cite_html(&POST_03, "en");
        assert!(p3_html.contains("id=\"how-to-cite\""));
        assert!(p3_html.contains("data-copy"));
        assert!(p3_html.contains("language-bibtex"));
        assert!(p3_html.contains("NHL-TR-2026-03"));

        let p4_bib = build_post_bibtex(&POST_04, "zh-Hans");
        assert!(p4_bib.contains("@techreport{nohumanlab2026rtx5090_sub7ms_qwen4_zh,"));
        assert!(p4_bib.contains("month       = dec,"));
        let p4_html = build_post_cite_html(&POST_04, "en");
        assert!(p4_html.contains("NHL-TR-2026-04"));
        assert!(p4_html.contains("nohumanlab2026rtx5090_sub7ms_qwen4"));

        let p5_bib = build_post_bibtex(&POST_05, "en");
        assert!(p5_bib.contains("@techreport{nohumanlab2026pm_blind_spot,"));
        assert!(p5_bib.contains(r"61\%"));
        assert!(p5_bib.contains("month       = dec,"));
        let p5_html = build_post_cite_html(&POST_05, "th");
        assert!(p5_html.contains("NHL-TR-2026-05"));
        assert!(p5_html.contains("nohumanlab2026pm_blind_spot_th"));

        let p6_bib = build_post_bibtex(&POST_06, "en");
        assert!(
            p6_bib.contains("@techreport{nohumanlab2026cs_eureka,"),
            "POST_06 EN BibTeX missing canonical citation key"
        );
        assert!(
            p6_bib.contains("month       = dec,"),
            "POST_06 EN BibTeX missing dec month macro"
        );
        let p6_bib_th = build_post_bibtex(&POST_06, "th");
        assert!(
            p6_bib_th.contains("@techreport{nohumanlab2026cs_eureka_th,"),
            "POST_06 TH BibTeX missing _th citation key"
        );
        assert!(
            p6_bib_th.contains("language    = {th},"),
            "POST_06 TH BibTeX missing language = {{th}} field"
        );
        assert!(
            !p6_bib_th.contains("_zh,") && !p6_bib_th.contains("language    = {en},"),
            "POST_06 TH BibTeX leaked zh or en language markers"
        );
        let p6_html_en = build_post_cite_html(&POST_06, "en");
        assert!(
            p6_html_en.contains("NHL-TR-2026-06"),
            "POST_06 EN cite HTML missing report number NHL-TR-2026-06"
        );
        let p6_html_th = build_post_cite_html(&POST_06, "th");
        assert!(
            p6_html_th.contains("NHL-TR-2026-06"),
            "POST_06 TH cite HTML missing report number NHL-TR-2026-06"
        );
        assert!(
            p6_html_th.contains("nohumanlab2026cs_eureka_th"),
            "POST_06 TH cite HTML missing _th BibTeX key"
        );
        assert!(
            p6_html_th.contains("คัดลอก BibTeX") && !p6_html_th.contains("Copy BibTeX") && !p6_html_th.contains("_zh"),
            "POST_06 TH cite HTML must isolate Thai UI copy from EN/ZH markers"
        );
        let p6_html = build_post_cite_html(&POST_06, "zh-Hans");
        assert!(
            p6_html.contains("NHL-TR-2026-06"),
            "POST_06 ZH cite HTML missing report number NHL-TR-2026-06"
        );
        assert!(
            p6_html.contains("nohumanlab2026cs_eureka_zh"),
            "POST_06 ZH cite HTML missing _zh BibTeX key"
        );
        assert!(
            p6_html.contains("复制 BibTeX") && !p6_html.contains("คัดลอก BibTeX") && !p6_html.contains("_th"),
            "POST_06 ZH cite HTML must isolate Chinese UI copy from TH markers"
        );

        // Negative & boundary language-tag checks: unsupported or prefix-colliding tags
        // must fail-closed to canonical EN without emitting _th/_zh keys or non-EN UI text.
        for unsupported_tag in ["", "fr", "thx", "zhx", "t"] {
            let fallback_bib = build_post_bibtex(&POST_06, unsupported_tag);
            assert!(
                fallback_bib.contains("@techreport{nohumanlab2026cs_eureka,")
                    && fallback_bib.contains("language    = {en},")
                    && !fallback_bib.contains("_th,")
                    && !fallback_bib.contains("_zh,"),
                "Unsupported lang tag {unsupported_tag:?} must fall back strictly to EN BibTeX"
            );
            let fallback_html = build_post_cite_html(&POST_06, unsupported_tag);
            assert!(
                fallback_html.contains("Copy BibTeX")
                    && !fallback_html.contains("คัดลอก BibTeX")
                    && !fallback_html.contains("复制 BibTeX"),
                "Unsupported lang tag {unsupported_tag:?} must fall back strictly to EN cite HTML"
            );
        }

        let p7_bib = build_post_bibtex(&POST_07, "en");
        assert!(p7_bib.contains("@techreport{nohumanlab2026typhoon_thai_ai,"));
        assert!(p7_bib.contains("month       = dec,"));
        let p7_bib_th = build_post_bibtex(&POST_07, "th");
        assert!(p7_bib_th.contains("@techreport{nohumanlab2026typhoon_thai_ai_th,"));
        assert!(p7_bib_th.contains("language    = {th},"));
        let p7_bib_zh = build_post_bibtex(&POST_07, "zh-Hans");
        assert!(p7_bib_zh.contains("@techreport{nohumanlab2026typhoon_thai_ai_zh,"));
        assert!(p7_bib_zh.contains("language    = {zh},"));
        let p7_html = build_post_cite_html(&POST_07, "en");
        assert!(p7_html.contains("NHL-TR-2026-07"));
        assert!(p7_html.contains("nohumanlab2026typhoon_thai_ai"));

        let p8_bib = build_post_bibtex(&POST_08, "en");
        assert!(p8_bib.contains("@techreport{nohumanlab2026sea_tokenizer_index,"));
        assert!(p8_bib.contains("month       = dec,"));
        let p8_bib_th = build_post_bibtex(&POST_08, "th");
        assert!(p8_bib_th.contains("@techreport{nohumanlab2026sea_tokenizer_index_th,"));
        assert!(p8_bib_th.contains("language    = {th},"));
        let p8_bib_zh = build_post_bibtex(&POST_08, "zh-Hans");
        assert!(p8_bib_zh.contains("@techreport{nohumanlab2026sea_tokenizer_index_zh,"));
        assert!(p8_bib_zh.contains("language    = {zh},"));
        let p8_html = build_post_cite_html(&POST_08, "en");
        assert!(p8_html.contains("NHL-TR-2026-08"));
        assert!(p8_html.contains("nohumanlab2026sea_tokenizer_index"));
    }
}
