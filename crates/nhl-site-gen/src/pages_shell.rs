// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Outer HTML shell (Strict CSP, hreflang, skip-link), 2-column dossier reader, and bilingual security pages.

use crate::geo_seo::{build_json_ld_graph, build_scholar_meta_tags};
use crate::markdown::html_escape;
use crate::posts_catalog::{
    build_post_cite_html, PostEntry, POSTS_INDEX_EN_PATH, POSTS_INDEX_TH_PATH, POSTS_INDEX_ZH_PATH,
};
use crate::ssot::{
    nav_labels, render_brand_mark, SiteLang, SiteRoute, APEX_URL, BRAND_APPLE_TOUCH,
    BRAND_FAVICON_64, CANONICAL_ORIGIN, CONTACT_EMAIL, CSP_SUMMARY_DISPLAY, FACEBOOK_PAGE_URL,
    FOOTER_TAGLINE, GITHUB_ORG_URL, HUGGINGFACE_ORG_URL, LINKEDIN_COMPANY_URL, SECURITY_EMAIL,
    SITE_NAME, X_HANDLE, X_PROFILE_URL,
};

pub struct PageMeta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub lang: &'a str,
    pub canonical_path: &'a str,
    pub en_path: &'a str,
    pub th_path: &'a str,
    pub zh_path: &'a str,
    pub md_path: Option<&'a str>,
    pub breadcrumb_label: &'a str,
    pub include_rehoboam_js: bool,
    pub include_audit_js: bool,
    pub preload_serif: bool,
    pub is_error_page: bool,
    pub published_date: Option<&'a str>,
}

impl<'a> PageMeta<'a> {
    pub fn from_route(r: &'a SiteRoute) -> Self {
        Self {
            title: r.title,
            description: r.description,
            lang: r.lang,
            canonical_path: r.canonical_path,
            en_path: r.en_path,
            th_path: r.th_path,
            zh_path: r.zh_path,
            md_path: Some(r.md_path),
            breadcrumb_label: r.breadcrumb_label,
            include_rehoboam_js: r.include_rehoboam_js,
            include_audit_js: r.en_path == "/audit/",
            preload_serif: r.preload_serif,
            is_error_page: false,
            published_date: r.published_date,
        }
    }

    pub const fn path_for(&self, lang: SiteLang) -> &'a str {
        match lang {
            SiteLang::En => self.en_path,
            SiteLang::Th => self.th_path,
            SiteLang::Zh => self.zh_path,
        }
    }
}

fn render_optional_footer_link(url: Option<&str>, label: &str) -> String {
    match url {
        Some(u) => format!(
            "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{}</a>",
            html_escape(u),
            html_escape(label),
        ),
        None => String::new(),
    }
}

pub fn wrap_shell(meta: &PageMeta<'_>, main_html: &str) -> String {
    let site_lang = SiteLang::from_tag(meta.lang);
    let canonical_url = format!("{CANONICAL_ORIGIN}{}", meta.canonical_path);
    let en_url = format!("{CANONICAL_ORIGIN}{}", meta.en_path);
    let th_url = format!("{CANONICAL_ORIGIN}{}", meta.th_path);
    let zh_url = format!("{CANONICAL_ORIGIN}{}", meta.zh_path);
    let home_href = site_lang.home_path();
    let aud_href = site_lang.audit_path();
    let chr_href = site_lang.chronicle_path();
    let sec_href = site_lang.security_path();
    let nav = nav_labels(meta.lang);
    let skip_label = nav.skip;
    let cap_label = nav.cap;
    let res_label = nav.res;
    let vis_label = nav.vis;
    let aud_label = nav.aud;
    let chr_label = nav.chr;
    let sec_label = nav.sec;
    let brand_nav_html = render_brand_mark(28);
    let brand_footer_html = render_brand_mark(24);
    let mut lang_switch_html = String::new();
    for alt in site_lang.alt_langs() {
        let alt_href = meta.path_for(alt);
        let alt_aria = alt.switch_aria_label();
        let alt_short = alt.short_pill_label();
        if meta.is_error_page {
            lang_switch_html.push_str(&format!(
                "<a class=\"pill-btn lang-pill\" href=\"{alt_href}\" aria-label=\"{alt_aria}\">{alt_short}</a>"
            ));
        } else {
            let alt_code = alt.html_lang();
            lang_switch_html.push_str(&format!(
                "<a class=\"pill-btn lang-pill\" href=\"{alt_href}\" hreflang=\"{alt_code}\" aria-label=\"{alt_aria}\">{alt_short}</a>"
            ));
        }
    }
    let md_link = if let Some(mp) = meta.md_path {
        format!("<link rel=\"alternate\" type=\"text/markdown\" href=\"{mp}\"/>")
    } else {
        String::new()
    };
    let seo_links = if meta.is_error_page {
        "<meta name=\"robots\" content=\"noindex, follow\"/>".to_string()
    } else {
        format!(
            "<link rel=\"canonical\" href=\"{canonical_url}\"/>\
             <link rel=\"alternate\" hreflang=\"en\" href=\"{en_url}\"/>\
             <link rel=\"alternate\" hreflang=\"th\" href=\"{th_url}\"/>\
             <link rel=\"alternate\" hreflang=\"zh-Hans\" href=\"{zh_url}\"/>\
             <link rel=\"alternate\" hreflang=\"x-default\" href=\"{en_url}\"/>{md_link}"
        )
    };
    let og_locale = site_lang.og_locale();
    let [og_alt_1, og_alt_2] = site_lang.og_alt_locales();
    let og_meta = if meta.is_error_page {
        format!("<meta property=\"og:type\" content=\"website\"/><meta property=\"og:locale\" content=\"{og_locale}\"/>")
    } else if let Some(pub_date) = meta.published_date {
        let d_esc = html_escape(pub_date);
        format!(
            "<meta property=\"og:type\" content=\"article\"/>\
             <meta property=\"article:published_time\" content=\"{d_esc}T00:00:00Z\"/>\
             <meta property=\"og:url\" content=\"{canonical_url}\"/>\
             <meta property=\"og:locale\" content=\"{og_locale}\"/>\
             <meta property=\"og:locale:alternate\" content=\"{og_alt_1}\"/>\
             <meta property=\"og:locale:alternate\" content=\"{og_alt_2}\"/>"
        )
    } else {
        format!(
            "<meta property=\"og:type\" content=\"website\"/>\
             <meta property=\"og:url\" content=\"{canonical_url}\"/>\
             <meta property=\"og:locale\" content=\"{og_locale}\"/>\
             <meta property=\"og:locale:alternate\" content=\"{og_alt_1}\"/>\
             <meta property=\"og:locale:alternate\" content=\"{og_alt_2}\"/>"
        )
    };
    let scholar_meta = build_scholar_meta_tags(meta, &canonical_url);
    let json_ld = build_json_ld_graph(meta, &canonical_url);
    let serif_preload = if meta.preload_serif {
        "<link rel=\"preload\" href=\"/assets/fonts/instrument-serif-latin-400.woff2\" as=\"font\" type=\"font/woff2\" crossorigin/>"
    } else {
        ""
    };
    let thai_preload = if site_lang == SiteLang::Th {
        "<link rel=\"preload\" href=\"/assets/fonts/noto-sans-thai-looped.woff2\" as=\"font\" type=\"font/woff2\" crossorigin/>"
    } else {
        ""
    };
    let extra_script = match (meta.include_rehoboam_js, meta.include_audit_js) {
        (true, false) => "<script src=\"/assets/js/rehoboam.js\" defer></script>",
        (false, true) => "<script src=\"/assets/js/audit-ui.js\" defer></script>",
        (true, true) => "<script src=\"/assets/js/rehoboam.js\" defer></script><script src=\"/assets/js/audit-ui.js\" defer></script>",
        (false, false) => "",
    };
    let hf_footer_link = render_optional_footer_link(HUGGINGFACE_ORG_URL, "Hugging Face ↗");
    let linkedin_footer_link = render_optional_footer_link(LINKEDIN_COMPANY_URL, "LinkedIn ↗");
    let x_footer_link = render_optional_footer_link(X_PROFILE_URL, "X ↗");
    let facebook_footer_link = render_optional_footer_link(FACEBOOK_PAGE_URL, "Facebook ↗");
    let twitter_site_meta = if let Some(x_handle) = X_HANDLE {
        format!(
            "<meta name=\"twitter:site\" content=\"{}\"/>",
            html_escape(x_handle)
        )
    } else {
        String::new()
    };
    let t_esc = html_escape(meta.title);
    let d_esc = html_escape(meta.description);

    format!(
        r##"<!DOCTYPE html>
<html lang="{lang}" data-theme="light">
<head><meta charset="utf-8"/><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/><meta name="theme-color" content="#ffffff"/><title>{t_esc}</title><meta name="description" content="{d_esc}"/>{seo_links}<link rel="icon" type="image/svg+xml" href="/favicon.svg"/><link rel="icon" type="image/png" sizes="64x64" href="{BRAND_FAVICON_64}"/><link rel="apple-touch-icon" sizes="180x180" href="{BRAND_APPLE_TOUCH}"/><link rel="alternate" type="application/atom+xml" title="{SITE_NAME} Research Feed" href="/feed.xml"/><meta property="og:site_name" content="{SITE_NAME}"/><meta property="og:title" content="{t_esc}"/><meta property="og:description" content="{d_esc}"/>{og_meta}<meta property="og:image" content="{CANONICAL_ORIGIN}/assets/og-card.png"/><meta property="og:image:alt" content="{SITE_NAME} — We do not predict the future. We author it. Outcome-enforcing AI architecture."/><meta property="og:image:width" content="1200"/><meta property="og:image:height" content="630"/><meta name="twitter:card" content="summary_large_image"/>{twitter_site_meta}<meta name="twitter:title" content="{t_esc}"/><meta name="twitter:description" content="{d_esc}"/><meta name="twitter:image" content="{CANONICAL_ORIGIN}/assets/og-card.png"/><meta name="twitter:image:alt" content="{SITE_NAME} — We do not predict the future. We author it. Outcome-enforcing AI architecture."/>{scholar_meta}{json_ld}{serif_preload}<link rel="preload" href="/assets/fonts/geist-latin.woff2" as="font" type="font/woff2" crossorigin/><link rel="preload" href="/assets/fonts/geist-mono-latin.woff2" as="font" type="font/woff2" crossorigin/>{thai_preload}<link rel="stylesheet" href="/style.css"/><script src="/assets/js/theme.js"></script></head>
<body>
  <a class="skip-link" href="#main-content">{skip_label}</a>
  <header class="topbar"><div class="topbar-inner"><a class="brand" href="{home_href}">{brand_nav_html}<span>{SITE_NAME}</span></a><nav class="nav-links" aria-label="Primary"><a href="{home_href}#capabilities">{cap_label}</a><a href="{home_href}#research">{res_label}</a><a href="{home_href}#vision">{vis_label}</a><a href="{aud_href}">{aud_label}</a><a href="{chr_href}">{chr_label}</a><a href="{sec_href}">{sec_label}</a></nav><div class="nav-controls"><div class="lang-switch" role="group" aria-label="Language">{lang_switch_html}</div><button id="theme-toggle" class="pill-btn" type="button" aria-pressed="false" aria-label="Switch light or dark theme">◐ Theme</button><a class="pill-btn" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">GitHub ↗</a></div></div></header>
{main_html}
  <footer class="site-footer"><div class="container"><div class="footer-compact"><div class="footer-brand">{brand_footer_html}<strong>{SITE_NAME}</strong><span>{FOOTER_TAGLINE}</span></div><div class="footer-links"><a href="{aud_href}">{aud_label}</a><a href="{chr_href}">{chr_label}</a><a href="{POSTS_INDEX_EN_PATH}">Research (EN)</a><a href="{POSTS_INDEX_TH_PATH}">คลังวิจัย (TH)</a><a href="{POSTS_INDEX_ZH_PATH}">研究档案 (中文)</a><a href="{sec_href}">{sec_label}</a><a href="/.well-known/security.txt">security.txt</a><a href="{APEX_URL}" target="_blank" rel="noopener noreferrer">APEX ↗</a>{hf_footer_link}{linkedin_footer_link}{x_footer_link}{facebook_footer_link}<a href="/llms.txt">llms.txt</a><a href="/feed.xml">RSS</a><a href="mailto:{CONTACT_EMAIL}">{CONTACT_EMAIL}</a></div></div></div></footer>{extra_script}
</body>
</html>
"##,
        lang = meta.lang,
    )
}

pub fn build_reader_shell(
    post: &PostEntry,
    article_html: &str,
    toc: &[(String, String)],
    lang: &str,
) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let toc_title = match site_lang {
        SiteLang::En => "DOSSIER INDEX",
        SiteLang::Th => "สารบัญแฟ้มรายงาน",
        SiteLang::Zh => "档案目录",
    };
    use std::fmt::Write as _;
    let mut toc_items = String::with_capacity((toc.len() + 1) * 64);
    for (sid, lbl) in toc {
        let _ = write!(toc_items, "<li><a href=\"#{sid}\">{}</a></li>", html_escape(lbl));
    }
    let cite_toc_lbl = match site_lang {
        SiteLang::En => "Cite (BibTeX)",
        SiteLang::Th => "อ้างอิง (BibTeX)",
        SiteLang::Zh => "引用 (BibTeX)",
    };
    let _ = write!(toc_items, "<li><a href=\"#how-to-cite\">{}</a></li>", html_escape(cite_toc_lbl));
    let report_esc = html_escape(post.report_number);
    let cite_html = build_post_cite_html(post, lang);
    let mut switch_links = String::with_capacity(site_lang.alt_langs().len() * 96);
    for alt in site_lang.alt_langs() {
        let href = post.route_for(alt).canonical_path;
        let lbl = alt.reader_switch_label();
        let _ = write!(switch_links, "<a class=\"toc-switch-link\" href=\"{href}\">{lbl}</a>");
    }
    let banner_left = match site_lang {
        SiteLang::En => post.banner_title_en,
        SiteLang::Th => post.banner_title_th,
        SiteLang::Zh => post.banner_title_zh,
    };
    let banner_right = html_escape(post.banner_right);
    let mut extra_meta = String::with_capacity(post.toc_meta_lines.len() * 48);
    for line in post.toc_meta_lines {
        let _ = write!(extra_meta, "<span>{}</span>", html_escape(line));
    }
    let next_nav = match site_lang {
        SiteLang::En => format!(
            r##"      <div class="chronicle-actions">
        <a class="btn-primary" href="{POSTS_INDEX_EN_PATH}">All Research Dossiers →</a>
        <a class="btn-secondary" href="/chronicle/">Read Origin Chronicle (4 min) →</a>
        <a class="btn-secondary" href="/">Return to Interactive Home →</a>
      </div>"##
        ),
        SiteLang::Th => format!(
            r##"      <div class="chronicle-actions">
        <a class="btn-primary" href="{POSTS_INDEX_TH_PATH}">ดูคลังแฟ้มวิจัยทั้งหมด →</a>
        <a class="btn-secondary" href="/th/chronicle/">อ่านบันทึกจุดกำเนิดแล็บต่อ (4 นาที) →</a>
        <a class="btn-secondary" href="/th/">กลับหน้าหลักแบบโต้ตอบ →</a>
      </div>"##
        ),
        SiteLang::Zh => format!(
            r##"      <div class="chronicle-actions">
        <a class="btn-primary" href="{POSTS_INDEX_ZH_PATH}">浏览全部研究档案 →</a>
        <a class="btn-secondary" href="/zh/chronicle/">阅读实验室起源纪要（4 分钟） →</a>
        <a class="btn-secondary" href="/zh/">返回交互式首页 →</a>
      </div>"##
        ),
    };
    format!(
        r##"  <div class="dossier-classification-bar">
    <span>{banner_left}</span>
    <span>{banner_right}</span>
  </div>
  <main id="main-content" class="reader-shell">
    <aside class="toc-rail" aria-label="{toc_title}">
      <div class="toc-title">{toc_title}</div>
      <ul class="toc-list">
        {toc_items}
      </ul>
      <div class="toc-meta">
        <span>REPORT: {report_esc}</span>
        <span>DATE: <time datetime="{pub_date}">{pub_date}</time></span>{extra_meta}{switch_links}
      </div>
    </aside>
    <article class="prose">
{article_html}
{cite_html}
{next_nav}
    </article>
  </main>"##,
        pub_date = post.published_date,
    )
}

pub fn build_security_main(lang: &str) -> String {
    match SiteLang::from_tag(lang) {
        SiteLang::Th => format!(
            r##"  <main id="main-content" class="container security-main">
    <div data-reveal>
      <div class="eyebrow">+ ASSURANCE &amp; GOVERNANCE</div>
      <h1 class="security-title">มาตรฐานความปลอดภัย การตรวจสอบซ้ำ และการพิสูจน์ผล</h1>
    </div>
    <div class="table-wrap reveal-d1" data-reveal>
      <table>
        <thead>
          <tr><th>ระนาบควบคุม (Control Plane)</th><th>มาตรฐานที่บังคับใช้จริง</th></tr>
        </thead>
        <tbody>
          <tr><td><strong>1. Reproducible Artifacts</strong></td><td>ลงรหัส <a href="/MANIFEST.sha256"><code>MANIFEST.sha256</code></a> ควบคู่ชุดทดสอบ Rust ล้วนแบบออฟไลน์ (&lt; 1 วินาที, ไม่พึ่ง GPU) และ <code>#![forbid(unsafe_code)]</code></td></tr>
          <tr><td><strong>2. Hardware-Signed Releases</strong></td><td>สแกนป้องกันข้อมูลรั่วและ BiDi Trojan-Source (CVE-2021-42574) อัตโนมัติ พร้อมอนุมัติแบบออฟไลน์ด้วย Ed25519</td></tr>
          <tr><td><strong>3. Strict Zero-Inline CSP</strong></td><td>บังคับ <code>{CSP_SUMMARY_DISPLAY}</code> ไร้ <code>'unsafe-inline'</code> ไร้คุกกี้ ไร้ตัวติดตาม และไร้ CDN ภายนอก</td></tr>
          <tr><td><strong>4. RFC 9116 Disclosure</strong></td><td>แจ้งช่องโหว่ความปลอดภัยโดยตรงที่ <a href="mailto:{SECURITY_EMAIL}">{SECURITY_EMAIL}</a> (<a href="/.well-known/security.txt">security.txt</a>)</td></tr>
        </tbody>
      </table>
    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/MANIFEST.sha256">เปิดตรวจไฟล์ MANIFEST.sha256 →</a>
      <a class="btn-secondary" href="/th/">กลับหน้าหลักแบบโต้ตอบ →</a>
    </div>
  </main>"##
        ),
        SiteLang::Zh => format!(
            r##"  <main id="main-content" class="container security-main">
    <div data-reveal>
      <div class="eyebrow">+ ASSURANCE &amp; GOVERNANCE</div>
      <h1 class="security-title">安全规范、可复现性与形式化验证标准</h1>
    </div>
    <div class="table-wrap reveal-d1" data-reveal>
      <table>
        <thead>
          <tr><th>控制平面（Control Plane）</th><th>强制执行标准</th></tr>
        </thead>
        <tbody>
          <tr><td><strong>1. 可复现构建产物</strong></td><td>使用密码学 <a href="/MANIFEST.sha256"><code>MANIFEST.sha256</code></a> 封存全部静态产物，配合离线确定性 Pure-Std Rust 自检套件（&lt; 1 秒，无需 GPU，强制 <code>#![forbid(unsafe_code)]</code>）。</td></tr>
          <tr><td><strong>2. 硬件离线签名发布</strong></td><td>自动执行零机密泄漏扫描与 BiDi Trojan-Source 源码防御检测（CVE-2021-42574），并结合离线 Ed25519 硬件签名审批。</td></tr>
          <tr><td><strong>3. Strict Zero-Inline CSP</strong></td><td>强制执行 <code>{CSP_SUMMARY_DISPLAY}</code>，零 <code>'unsafe-inline'</code>、零 Cookie、零统计埋点、零第三方 CDN。</td></tr>
          <tr><td><strong>4. RFC 9116 漏洞披露</strong></td><td>安全漏洞请直接联系 <a href="mailto:{SECURITY_EMAIL}">{SECURITY_EMAIL}</a>（<a href="/.well-known/security.txt">security.txt</a>）。</td></tr>
        </tbody>
      </table>
    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/MANIFEST.sha256">检查 MANIFEST.sha256 校验清单 →</a>
      <a class="btn-secondary" href="/zh/">返回交互式首页 →</a>
    </div>
  </main>"##
        ),
        SiteLang::En => format!(
            r##"  <main id="main-content" class="container security-main">
    <div data-reveal>
      <div class="eyebrow">+ ASSURANCE &amp; GOVERNANCE</div>
      <h1 class="security-title">Security, Reproducibility &amp; Verification Standards</h1>
    </div>
    <div class="table-wrap reveal-d1" data-reveal>
      <table>
        <thead>
          <tr><th>Control Plane</th><th>Enforcement Standard</th></tr>
        </thead>
        <tbody>
          <tr><td><strong>1. Reproducible Artifacts</strong></td><td>Cryptographic <a href="/MANIFEST.sha256"><code>MANIFEST.sha256</code></a> + deterministic offline pure-std Rust self-tests (&lt; 1s, zero GPU required, <code>#![forbid(unsafe_code)]</code>).</td></tr>
          <tr><td><strong>2. Hardware-Signed Releases</strong></td><td>Automated zero-leakage &amp; BiDi Trojan-Source scan (CVE-2021-42574) + offline Ed25519 sign-off.</td></tr>
          <tr><td><strong>3. Strict Zero-Inline CSP</strong></td><td>Strict CSP (<code>{CSP_SUMMARY_DISPLAY}</code>), zero <code>'unsafe-inline'</code>, zero cookies, zero analytics pixels, zero third-party CDNs.</td></tr>
          <tr><td><strong>4. RFC 9116 Disclosure</strong></td><td>Report vulnerabilities to <a href="mailto:{SECURITY_EMAIL}">{SECURITY_EMAIL}</a> (<a href="/.well-known/security.txt">security.txt</a>).</td></tr>
        </tbody>
      </table>
    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/MANIFEST.sha256">Inspect SHA-256 Manifest →</a>
      <a class="btn-secondary" href="/">Return to Interactive Home →</a>
    </div>
  </main>"##
        ),
    }
}

pub fn build_404_main() -> &'static str {
    r##"  <main id="main-content" class="container security-main">
    <div>
      <div class="eyebrow">+ BOUNDARY GUARD // HTTP 404</div>
      <h1 class="security-title">Route Outside Verified Bounds</h1>
      <p class="chronicle-lead">The requested URL does not match any SHA-256 verified artifact on NoHuman Lab. · ไม่พบหน้าเว็บหรือเอกสารที่ตรงกับรายการตรวจสอบ SHA-256 ของแล็บ · 请求的路径未匹配 NoHuman Lab 任何经 SHA-256 校验的页面或文档。</p>
    </div>
    <pre class="hz-unwritten-log">&gt; status: 404_route_not_found
&gt; policy: fail_closed_navigation
&gt; recovery: return_to_verified_root ("/" || "/th/" || "/zh/")</pre>
    <div class="chronicle-actions">
      <a class="btn-primary" href="/">Return Home (EN) →</a>
      <a class="btn-secondary" href="/th/">กลับหน้าหลัก (TH) →</a>
      <a class="btn-secondary" href="/zh/">返回中文首页 (中文) →</a>
    </div>
  </main>"##
}

#[cfg(test)]
mod tests {
    use super::render_optional_footer_link;

    #[test]
    fn optional_footer_link_omits_none_and_escapes_some() {
        assert!(render_optional_footer_link(None, "Hugging Face ↗").is_empty());
        let hf = render_optional_footer_link(
            Some("https://huggingface.co/nohumanlab"),
            "Hugging Face ↗",
        );
        assert!(hf.contains("href=\"https://huggingface.co/nohumanlab\""));
        assert!(hf.contains("rel=\"noopener noreferrer\""));
        assert!(hf.contains(">Hugging Face ↗</a>"));
        let xss = render_optional_footer_link(
            Some("https://example.com/\" onclick=\"alert(1)"),
            "<script>",
        );
        assert!(!xss.contains("<script>"));
        assert!(!xss.contains("onclick=\"alert"));
    }

    #[test]
    fn facebook_footer_link_omits_none_and_uses_ssot_url() {
        assert!(render_optional_footer_link(None, "Facebook ↗").is_empty());
        let fb = render_optional_footer_link(crate::ssot::FACEBOOK_PAGE_URL, "Facebook ↗");
        assert!(fb.contains("href=\"https://www.facebook.com/nohumanlab\""));
        assert!(fb.contains("target=\"_blank\" rel=\"noopener noreferrer\""));
        assert!(fb.contains(">Facebook ↗</a>"));
    }

    #[test]
    fn reader_shell_separates_toc_meta_and_switch_links_cleanly() {
        let post = &crate::posts_catalog::POST_08;
        let toc = vec![
            ("sec-1".to_string(), "1. Scope & <script>".to_string()),
        ];
        let html = super::build_reader_shell(post, "<p>Body</p>", &toc, "en");
        assert!(html.contains(
            "<li><a href=\"#sec-1\">1. Scope &amp; &lt;script&gt;</a></li><li><a href=\"#how-to-cite\">Cite (BibTeX)</a></li>"
        ));
        assert!(html.contains("<span>DATE: <time datetime=\"2026-12-17\">2026-12-17</time></span><span>SCOPE: 40 AUDITED"));
        assert!(html.contains("</span><a class=\"toc-switch-link\" href=\"/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/\">"));
        assert!(html.contains("</a><a class=\"toc-switch-link\" href=\"/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/\">"));

        let empty_toc_html = super::build_reader_shell(post, "<p>Body</p>", &[], "th");
        assert!(empty_toc_html.contains("<li><a href=\"#how-to-cite\">อ้างอิง (BibTeX)</a></li>"));
    }
}
