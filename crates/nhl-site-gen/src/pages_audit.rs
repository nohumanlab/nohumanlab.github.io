// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Trilingual B2B AI Security Audit & Agentic Red-Teaming landing page dispatcher (`EN` / `TH` / `ZH-Hans`).

use crate::audit_ssot::{format_bytes_comma, AUDIT_PDFS};
use crate::markdown::html_escape;
use crate::pages_audit_en::build_audit_en_main;
use crate::pages_audit_th::build_audit_th_main;
use crate::pages_audit_zh::build_audit_zh_main;
use crate::ssot::SiteLang;

fn render_download_cards(lang: SiteLang) -> String {
    let order: [usize; 4] = match lang {
        SiteLang::Th => [1, 0, 2, 3],
        SiteLang::En | SiteLang::Zh => [0, 1, 2, 3],
    };
    let (size_label, sha_label) = match lang {
        SiteLang::Th => ("ขนาด", "SHA-256"),
        SiteLang::Zh => ("文件大小", "SHA-256"),
        SiteLang::En => ("Size", "SHA-256"),
    };
    let mut out = String::with_capacity(2400);
    for idx in order {
        let pdf = &AUDIT_PDFS[idx];
        let (tag, title, desc, cta) = pdf.text_for(lang);
        let btn_class = if pdf.is_primary {
            "btn-primary"
        } else {
            "btn-secondary"
        };
        let bytes_str = format_bytes_comma(pdf.size_bytes);
        out.push_str(&format!(
            r##"        <article class="download-card">
          <div>
            <div class="collab-tag">{tag}</div>
            <h3>{title}</h3>
            <p>{desc}</p>
          </div>
          <div class="download-meta">{size_label}: {bytes_str} B · {sha_label}: <code>{prefix}...</code></div>
          <div class="dl-actions">
            <a class="{btn_class}" href="{url}">{cta}</a>
          </div>
        </article>
"##,
            tag = html_escape(tag),
            title = html_escape(title),
            desc = html_escape(desc),
            prefix = pdf.sha256_prefix,
            url = pdf.url_path,
            cta = html_escape(cta),
        ));
    }
    out
}

pub fn build_audit_main(lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let downloads_html = render_download_cards(site_lang);
    match site_lang {
        SiteLang::Th => build_audit_th_main(&downloads_html),
        SiteLang::Zh => build_audit_zh_main(&downloads_html),
        SiteLang::En => build_audit_en_main(&downloads_html),
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ssot::SiteLang;

    #[test]
    fn audit_html_pages_enforce_zero_preview_banner_zero_leaks_and_ssot_pdf_links() {
        let forbidden_ai = ["nohumanlab", "ai"].join(".");
        let forbidden_gh = ["nohumanlab", "github", "io"].join(".");
        for lang in SiteLang::ALL {
            let html = build_audit_main(lang.html_lang());
            assert!(html.contains("class=\"page-shell audit-page\""));
            assert!(!html.contains("PRE-DEPLOY OFFLINE PREVIEW"));
            assert!(!html.contains("ตัวอย่างออฟไลน์"));
            assert!(!html.contains("<script"));
            assert!(!html.contains(" style=\""));
            assert!(!html.contains("onclick="));
            assert!(!html.to_ascii_lowercase().contains(&forbidden_ai));
            assert!(!html.to_ascii_lowercase().contains(&forbidden_gh));
            assert!(!html.contains(".db") && !html.contains(".sqlite"));
            for pdf in &AUDIT_PDFS {
                assert!(
                    html.contains(&format!("href=\"{}\"", pdf.url_path)),
                    "Missing PDF link {} in {}",
                    pdf.url_path,
                    lang.html_lang()
                );
            }
            for female_particle in ["ค่ะ", "นะคะ", "ดิฉัน", "หนู"] {
                assert!(!html.contains(female_particle), "Unexpected female particle in {}", lang.html_lang());
            }
        }
    }
}
