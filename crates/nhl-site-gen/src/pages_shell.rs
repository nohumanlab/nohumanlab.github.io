// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Outer HTML shell (Strict CSP, hreflang, skip-link), 2-column dossier reader, and bilingual security pages.

use crate::markdown::html_escape;
use crate::ssot::{
    nav_labels, render_brand_mark, APEX_URL, BRAND_APPLE_TOUCH, BRAND_FAVICON_64, BRAND_LOGO_DARK,
    BRAND_LOGO_LIGHT, BRAND_LOGO_MARK_512, CANONICAL_ORIGIN, CONTACT_EMAIL, CSP_SUMMARY_DISPLAY,
    FOOTER_TAGLINE, GITHUB_ORG_URL, LINKEDIN_COMPANY_URL, SECURITY_EMAIL, SITE_LASTMOD_DATE,
    SITE_NAME,
};

pub struct PageMeta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub lang: &'a str,
    pub canonical_path: &'a str,
    pub en_path: &'a str,
    pub th_path: &'a str,
    pub alt_lang_href: &'a str,
    pub alt_lang_label: &'a str,
    pub include_rehoboam_js: bool,
    pub preload_serif: bool,
    pub is_error_page: bool,
    pub published_date: Option<&'a str>,
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            _ => out.push(ch),
        }
    }
    out
}

fn build_json_ld(meta: &PageMeta<'_>, canonical_url: &str) -> String {
    if meta.is_error_page {
        return String::new();
    }
    let title_j = json_escape(meta.title);
    let desc_j = json_escape(meta.description);
    let lang_j = json_escape(meta.lang);
    let url_j = json_escape(canonical_url);
    let img_url = format!("{CANONICAL_ORIGIN}/assets/og-card.png");

    let payload = if let Some(pub_date) = meta.published_date {
        let date_j = json_escape(pub_date);
        format!(
            "{{\"@context\":\"https://schema.org\",\"@type\":\"TechArticle\",\"headline\":\"{title_j}\",\"description\":\"{desc_j}\",\"inLanguage\":\"{lang_j}\",\"datePublished\":\"{date_j}\",\"dateModified\":\"{SITE_LASTMOD_DATE}\",\"url\":\"{url_j}\",\"image\":\"{img_url}\",\"author\":{{\"@type\":\"ResearchOrganization\",\"name\":\"{SITE_NAME}\",\"url\":\"{CANONICAL_ORIGIN}/\"}},\"publisher\":{{\"@type\":\"ResearchOrganization\",\"name\":\"{SITE_NAME}\",\"url\":\"{CANONICAL_ORIGIN}/\",\"logo\":{{\"@type\":\"ImageObject\",\"url\":\"{CANONICAL_ORIGIN}{BRAND_LOGO_MARK_512}\"}}}}}}"
        )
    } else {
        let same_as = if let Some(li_url) = LINKEDIN_COMPANY_URL {
            format!("\"{GITHUB_ORG_URL}\",\"{}\"", json_escape(li_url))
        } else {
            format!("\"{GITHUB_ORG_URL}\"")
        };
        format!(
            "{{\"@context\":\"https://schema.org\",\"@graph\":[{{\"@type\":\"ResearchOrganization\",\"@id\":\"{CANONICAL_ORIGIN}/#organization\",\"name\":\"{SITE_NAME}\",\"url\":\"{CANONICAL_ORIGIN}/\",\"logo\":\"{CANONICAL_ORIGIN}{BRAND_LOGO_MARK_512}\",\"sameAs\":[{same_as}]}},{{\"@type\":\"WebPage\",\"url\":\"{url_j}\",\"name\":\"{title_j}\",\"description\":\"{desc_j}\",\"inLanguage\":\"{lang_j}\",\"isPartOf\":{{\"@id\":\"{CANONICAL_ORIGIN}/#organization\"}}}}]}}"
        )
    };
    format!("\n  <script type=\"application/ld+json\">{payload}</script>")
}

pub fn wrap_shell(meta: &PageMeta<'_>, main_html: &str) -> String {
    let canonical_url = format!("{CANONICAL_ORIGIN}{}", meta.canonical_path);
    let en_url = format!("{CANONICAL_ORIGIN}{}", meta.en_path);
    let th_url = format!("{CANONICAL_ORIGIN}{}", meta.th_path);
    let home_href = if meta.lang == "th" { "/th/" } else { "/" };
    let chr_href = if meta.lang == "th" { "/th/chronicle/" } else { "/chronicle/" };
    let sec_href = if meta.lang == "th" { "/th/security/" } else { "/security/" };
    let nav = nav_labels(meta.lang);
    let skip_label = nav.skip;
    let cap_label = nav.cap;
    let res_label = nav.res;
    let vis_label = nav.vis;
    let chr_label = nav.chr;
    let sec_label = nav.sec;
    let brand_nav_html = render_brand_mark(BRAND_LOGO_LIGHT, BRAND_LOGO_DARK, 28);
    let brand_footer_html = render_brand_mark(BRAND_LOGO_LIGHT, BRAND_LOGO_DARK, 24);
    let seo_links = if meta.is_error_page {
        "\n  <meta name=\"robots\" content=\"noindex, follow\"/>".to_string()
    } else {
        format!(
            "\n  <link rel=\"canonical\" href=\"{canonical_url}\"/>\
             \n  <link rel=\"alternate\" hreflang=\"en\" href=\"{en_url}\"/>\
             \n  <link rel=\"alternate\" hreflang=\"th\" href=\"{th_url}\"/>\
             \n  <link rel=\"alternate\" hreflang=\"x-default\" href=\"{en_url}\"/>"
        )
    };
    let (og_locale, og_alt_locale) = if meta.lang == "th" {
        ("th_TH", "en_US")
    } else {
        ("en_US", "th_TH")
    };
    let og_meta = if meta.is_error_page {
        format!("\n  <meta property=\"og:type\" content=\"website\"/>\n  <meta property=\"og:locale\" content=\"{og_locale}\"/>")
    } else if let Some(pub_date) = meta.published_date {
        let d_esc = html_escape(pub_date);
        format!(
            "\n  <meta property=\"og:type\" content=\"article\"/>\
             \n  <meta property=\"article:published_time\" content=\"{d_esc}T00:00:00Z\"/>\
             \n  <meta property=\"og:url\" content=\"{canonical_url}\"/>\
             \n  <meta property=\"og:locale\" content=\"{og_locale}\"/>\
             \n  <meta property=\"og:locale:alternate\" content=\"{og_alt_locale}\"/>"
        )
    } else {
        format!(
            "\n  <meta property=\"og:type\" content=\"website\"/>\
             \n  <meta property=\"og:url\" content=\"{canonical_url}\"/>\
             \n  <meta property=\"og:locale\" content=\"{og_locale}\"/>\
             \n  <meta property=\"og:locale:alternate\" content=\"{og_alt_locale}\"/>"
        )
    };
    let json_ld = build_json_ld(meta, &canonical_url);
    let serif_preload = if meta.preload_serif {
        "\n  <link rel=\"preload\" href=\"/assets/fonts/instrument-serif-latin-400.woff2\" as=\"font\" type=\"font/woff2\" crossorigin/>"
    } else {
        ""
    };
    let thai_preload = if meta.lang == "th" {
        "\n  <link rel=\"preload\" href=\"/assets/fonts/noto-sans-thai-looped.woff2\" as=\"font\" type=\"font/woff2\" crossorigin/>"
    } else {
        ""
    };
    let extra_script = if meta.include_rehoboam_js {
        "\n  <script src=\"/assets/js/rehoboam.js\" defer></script>"
    } else {
        ""
    };
    let linkedin_footer_link = if let Some(li_url) = LINKEDIN_COMPANY_URL {
        format!(
            "\n          <a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">LinkedIn ↗</a>",
            html_escape(li_url)
        )
    } else {
        String::new()
    };
    let t_esc = html_escape(meta.title);
    let d_esc = html_escape(meta.description);

    format!(
        r##"<!DOCTYPE html>
<html lang="{lang}" data-theme="light">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
  <meta name="theme-color" content="#ffffff"/>
  <title>{t_esc}</title>
  <meta name="description" content="{d_esc}"/>{seo_links}
  <link rel="icon" type="image/svg+xml" href="/favicon.svg"/>
  <link rel="icon" type="image/png" sizes="64x64" href="{BRAND_FAVICON_64}"/>
  <link rel="apple-touch-icon" sizes="180x180" href="{BRAND_APPLE_TOUCH}"/>
  <link rel="alternate" type="application/atom+xml" title="{SITE_NAME} Research Feed" href="/feed.xml"/>
  <meta property="og:site_name" content="{SITE_NAME}"/>
  <meta property="og:title" content="{t_esc}"/>
  <meta property="og:description" content="{d_esc}"/>{og_meta}
  <meta property="og:image" content="{CANONICAL_ORIGIN}/assets/og-card.png"/>
  <meta property="og:image:alt" content="{SITE_NAME} — We do not predict the future. We author it. Outcome-enforcing AI architecture."/>
  <meta property="og:image:width" content="1200"/>
  <meta property="og:image:height" content="630"/>
  <meta name="twitter:card" content="summary_large_image"/>
  <meta name="twitter:title" content="{t_esc}"/>
  <meta name="twitter:description" content="{d_esc}"/>
  <meta name="twitter:image" content="{CANONICAL_ORIGIN}/assets/og-card.png"/>
  <meta name="twitter:image:alt" content="{SITE_NAME} — We do not predict the future. We author it. Outcome-enforcing AI architecture."/>{json_ld}{serif_preload}
  <link rel="preload" href="/assets/fonts/geist-latin.woff2" as="font" type="font/woff2" crossorigin/>
  <link rel="preload" href="/assets/fonts/geist-mono-latin.woff2" as="font" type="font/woff2" crossorigin/>{thai_preload}
  <link rel="stylesheet" href="/style.css"/>
  <script src="/assets/js/theme.js"></script>
</head>
<body>
  <a class="skip-link" href="#main-content">{skip_label}</a>
  <header class="topbar">
    <div class="topbar-inner">
      <a class="brand" href="{home_href}">
        {brand_nav_html}
        <span>{SITE_NAME}</span>
      </a>
      <nav class="nav-links" aria-label="Primary">
        <a href="{home_href}#capabilities">{cap_label}</a>
        <a href="{home_href}#research">{res_label}</a>
        <a href="{home_href}#vision">{vis_label}</a>
        <a href="{chr_href}">{chr_label}</a>
        <a href="{sec_href}">{sec_label}</a>
      </nav>
      <div class="nav-controls">
        <a class="pill-btn" href="{alt_href}">{alt_lbl}</a>
        <button id="theme-toggle" class="pill-btn" type="button" aria-pressed="false" aria-label="Switch light or dark theme">◐ Theme</button>
        <a class="pill-btn" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">GitHub ↗</a>
      </div>
    </div>
  </header>

{main_html}

  <footer class="site-footer">
    <div class="container">
      <div class="footer-compact">
        <div class="footer-brand">
          {brand_footer_html}
          <strong>{SITE_NAME}</strong>
          <span>{FOOTER_TAGLINE}</span>
        </div>
        <div class="footer-links">
          <a href="{chr_href}">{chr_label}</a>
          <a href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/">Dossier (EN)</a>
          <a href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/">Dossier (TH)</a>
          <a href="{sec_href}">{sec_label}</a>
          <a href="/.well-known/security.txt">security.txt</a>
          <a href="{APEX_URL}" target="_blank" rel="noopener noreferrer">APEX ↗</a>{linkedin_footer_link}
          <a href="/feed.xml">RSS</a>
          <a href="mailto:{CONTACT_EMAIL}">{CONTACT_EMAIL}</a>
        </div>
      </div>
    </div>
  </footer>{extra_script}
</body>
</html>
"##,
        lang = meta.lang,
        alt_href = meta.alt_lang_href,
        alt_lbl = meta.alt_lang_label,
    )
}

pub fn build_reader_shell(
    article_html: &str,
    toc: &[(String, String)],
    lang: &str,
    switch_href: &str,
) -> String {
    let toc_title = if lang == "en" { "DOSSIER INDEX" } else { "สารบัญแฟ้มรายงาน" };
    let mut toc_items = String::new();
    for (sid, lbl) in toc {
        toc_items.push_str(&format!("<li><a href=\"#{sid}\">{}</a></li>\n", html_escape(lbl)));
    }
    let switch_lbl = if lang == "en" {
        "อ่านฉบับภาษาไทย (TH) →"
    } else {
        "Read in English (EN) →"
    };
    let banner_left = if lang == "en" {
        "+ DOSSIER CLASSIFICATION // EMPIRICAL POSTMORTEM #2026-01"
    } else {
        "+ DOSSIER CLASSIFICATION // แฟ้มบันทึกพิสูจน์ผลเชิงประจักษ์ #2026-01"
    };
    let next_nav = if lang == "en" {
        r##"      <div class="chronicle-actions">
        <a class="btn-primary" href="/chronicle/">Read Origin Chronicle (4 min) →</a>
        <a class="btn-secondary" href="/">Return to Interactive Home →</a>
      </div>"##
    } else {
        r##"      <div class="chronicle-actions">
        <a class="btn-primary" href="/th/chronicle/">อ่านบันทึกจุดกำเนิดแล็บต่อ (4 นาที) →</a>
        <a class="btn-secondary" href="/th/">กลับหน้าหลักแบบโต้ตอบ →</a>
      </div>"##
    };
    format!(
        r##"  <div class="dossier-classification-bar">
    <span>{banner_left}</span>
    <span>[ SHA-256 IMMUTABLE PLANE · HARDWARE &amp; LEAN 4 VERIFIED ]</span>
  </div>
  <main id="main-content" class="reader-shell">
    <aside class="toc-rail" aria-label="{toc_title}">
      <div class="toc-title">{toc_title}</div>
      <ul class="toc-list">
        {toc_items}
      </ul>
      <div class="toc-meta">
        <span>DATE: 2026-11-24</span>
        <span>SILICON: H100 &amp; H200 SXM</span>
        <span>AXIOM KERNEL: LEAN 4.36 (--trust=0)</span>
        <a class="toc-switch-link" href="{switch_href}">{switch_lbl}</a>
      </div>
    </aside>
    <article class="prose">
{article_html}
{next_nav}
    </article>
  </main>"##
    )
}

pub fn build_security_main(lang: &str) -> String {
    if lang == "th" {
        return format!(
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
        );
    }

    format!(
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
    )
}

pub fn build_404_main() -> &'static str {
    r##"  <main id="main-content" class="container security-main">
    <div>
      <div class="eyebrow">+ BOUNDARY GUARD // HTTP 404</div>
      <h1 class="security-title">Route Outside Verified Bounds</h1>
      <p class="chronicle-lead">The requested URL does not match any SHA-256 verified artifact on NoHuman Lab. · ไม่พบหน้าเว็บหรือเอกสารที่ตรงกับรายการตรวจสอบ SHA-256 ของแล็บ</p>
    </div>
    <pre class="hz-unwritten-log">&gt; status: 404_route_not_found
&gt; policy: fail_closed_navigation
&gt; recovery: return_to_verified_root ("/" || "/th/")</pre>
    <div class="chronicle-actions">
      <a class="btn-primary" href="/">Return Home (EN) →</a>
      <a class="btn-secondary" href="/th/">กลับหน้าหลัก (TH) →</a>
    </div>
  </main>"##
}
