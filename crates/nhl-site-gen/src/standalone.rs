// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Zero-drift single-file standalone preview emitter (`--emit-standalone <out.html>`).

use std::fs;
use std::path::Path;

use crate::error::SiteError;
use crate::pages_home::build_home_main;
use crate::ssot::{
    js_escape_str, preview_origin, render_brand_mark, APEX_URL, BRAND_FAVICON_64, CONTACT_EMAIL,
    FOOTER_TAGLINE, GITHUB_ORG_URL, NAV_EN, NAV_TH, NAV_ZH, SITE_NAME,
};
use crate::theme_js::THEME_AND_REVEAL_JS;
use crate::wasm_client_js::build_rehoboam_client_js;
use crate::{base64_encode, read_utf8, write_utf8};

fn read_b64(path: &Path) -> Result<String, SiteError> {
    let raw = fs::read(path).map_err(|source| SiteError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(base64_encode(&raw))
}

fn js_string_literal(s: &str) -> String {
    format!("\"{}\"", js_escape_str(s))
}

fn rewrite_preview_links(html: &str, preview_base: &str) -> String {
    html.replace(
        "href=\"/posts/",
        &format!("target=\"_blank\" rel=\"noopener noreferrer\" href=\"{preview_base}/posts/"),
    )
    .replace(
        "href=\"/th/posts/",
        &format!("target=\"_blank\" rel=\"noopener noreferrer\" href=\"{preview_base}/th/posts/"),
    )
    .replace(
        "href=\"/chronicle/",
        &format!("target=\"_blank\" rel=\"noopener noreferrer\" href=\"{preview_base}/chronicle/"),
    )
    .replace(
        "href=\"/th/chronicle/",
        &format!("target=\"_blank\" rel=\"noopener noreferrer\" href=\"{preview_base}/th/chronicle/"),
    )
    .replace(
        "href=\"/zh/posts/",
        &format!("target=\"_blank\" rel=\"noopener noreferrer\" href=\"{preview_base}/zh/posts/"),
    )
    .replace(
        "href=\"/zh/chronicle/",
        &format!("target=\"_blank\" rel=\"noopener noreferrer\" href=\"{preview_base}/zh/chronicle/"),
    )
}

pub fn emit_standalone_html(root: &Path, out_path: &Path) -> Result<usize, SiteError> {
    let fonts_dir = root.join("assets").join("fonts");
    let f_serif = read_b64(&fonts_dir.join("instrument-serif-latin-400.woff2"))?;
    let f_serif_i = read_b64(&fonts_dir.join("instrument-serif-latin-400-italic.woff2"))?;
    let f_geist = read_b64(&fonts_dir.join("geist-latin.woff2"))?;
    let f_mono = read_b64(&fonts_dir.join("geist-mono-latin.woff2"))?;
    let f_thai = read_b64(&fonts_dir.join("noto-sans-thai-looped.woff2"))?;

    let wasm_b64 = base64_encode(&rehoboam_wasm::compile_rehoboam_wasm());

    let raw_css = read_utf8(&root.join("style.css"))?;
    let embedded_css = raw_css
        .replace(
            "url(\"/assets/fonts/instrument-serif-latin-400.woff2\")",
            &format!("url(\"data:font/woff2;base64,{f_serif}\")"),
        )
        .replace(
            "url(\"/assets/fonts/instrument-serif-latin-400-italic.woff2\")",
            &format!("url(\"data:font/woff2;base64,{f_serif_i}\")"),
        )
        .replace(
            "url(\"/assets/fonts/geist-latin.woff2\")",
            &format!("url(\"data:font/woff2;base64,{f_geist}\")"),
        )
        .replace(
            "url(\"/assets/fonts/geist-mono-latin.woff2\")",
            &format!("url(\"data:font/woff2;base64,{f_mono}\")"),
        )
        .replace(
            "url(\"/assets/fonts/noto-sans-thai-looped.woff2\")",
            &format!("url(\"data:font/woff2;base64,{f_thai}\")"),
        );

    let hz_dir = root.join("assets").join("horizons");
    let hz_imgs = [
        ("horizon-01-horse.webp", read_b64(&hz_dir.join("horizon-01-horse.webp"))?),
        ("horizon-02-bison.webp", read_b64(&hz_dir.join("horizon-02-bison.webp"))?),
        ("horizon-03-eagle.webp", read_b64(&hz_dir.join("horizon-03-eagle.webp"))?),
        ("horizon-04-fly.webp", read_b64(&hz_dir.join("horizon-04-fly.webp"))?),
    ];
    let embed_hz = |mut html: String| -> String {
        for (name, b64) in &hz_imgs {
            html = html.replace(
                &format!("src=\"/assets/horizons/{name}\""),
                &format!("src=\"data:image/webp;base64,{b64}\""),
            );
        }
        html
    };

    let fav_b64 = read_b64(&root.join(BRAND_FAVICON_64.trim_start_matches('/')))?;
    let brand_nav_html = render_brand_mark(28);
    let brand_footer_html = render_brand_mark(24);
    let preview_orig = preview_origin();
    let preview_base = if preview_orig == crate::ssot::CANONICAL_ORIGIN {
        preview_orig
    } else {
        format!("{preview_orig}/nohumanlab")
    };
    let nav_th_js = format!(
        "{{ skip: \"{}\", cap: \"{}\", res: \"{}\", vis: \"{}\", chr: \"{}\", sec: \"{}\", btn: \"{}\", chrHref: \"{preview_base}/th/chronicle/\", secHref: \"{preview_base}/th/security/\" }}",
        js_escape_str(NAV_TH.skip),
        js_escape_str(NAV_TH.cap),
        js_escape_str(NAV_TH.res),
        js_escape_str(NAV_TH.vis),
        js_escape_str(NAV_TH.chr),
        js_escape_str(NAV_TH.sec),
        js_escape_str(NAV_TH.alt_btn),
    );
    let nav_en_js = format!(
        "{{ skip: \"{}\", cap: \"{}\", res: \"{}\", vis: \"{}\", chr: \"{}\", sec: \"{}\", btn: \"中文\", chrHref: \"{preview_base}/chronicle/\", secHref: \"{preview_base}/security/\" }}",
        js_escape_str(NAV_EN.skip),
        js_escape_str(NAV_EN.cap),
        js_escape_str(NAV_EN.res),
        js_escape_str(NAV_EN.vis),
        js_escape_str(NAV_EN.chr),
        js_escape_str(NAV_EN.sec),
    );
    let nav_zh_js = format!(
        "{{ skip: \"{}\", cap: \"{}\", res: \"{}\", vis: \"{}\", chr: \"{}\", sec: \"{}\", btn: \"TH ภาษาไทย\", chrHref: \"{preview_base}/zh/chronicle/\", secHref: \"{preview_base}/zh/security/\" }}",
        js_escape_str(NAV_ZH.skip),
        js_escape_str(NAV_ZH.cap),
        js_escape_str(NAV_ZH.res),
        js_escape_str(NAV_ZH.vis),
        js_escape_str(NAV_ZH.chr),
        js_escape_str(NAV_ZH.sec),
    );

    let main_th = embed_hz(rewrite_preview_links(&build_home_main("th"), &preview_base));
    let main_en = embed_hz(rewrite_preview_links(&build_home_main("en"), &preview_base));
    let main_zh = embed_hz(rewrite_preview_links(&build_home_main("zh-Hans"), &preview_base));
    let main_th_js = js_string_literal(&main_th);
    let main_en_js = js_string_literal(&main_en);
    let main_zh_js = js_string_literal(&main_zh);
    let rehoboam_js = build_rehoboam_client_js();

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="th" data-theme="light">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
  <meta name="theme-color" content="#ffffff"/>
  <link rel="icon" type="image/png" sizes="64x64" href="data:image/png;base64,{fav_b64}"/>
  <title>{SITE_NAME} — We Do Not Predict the Future. We Author It. (Standalone Rust+WASM Preview)</title>
  <style>
{embedded_css}
  </style>
  <script>
window.__NHL_WASM_B64__ = "{wasm_b64}";
{THEME_AND_REVEAL_JS}
  </script>
</head>
<body>
  <a id="skip-link-el" class="skip-link" href="#main-content">{skip_th}</a>
  <header class="topbar">
    <div class="topbar-inner">
      <a class="brand" href="#main-content">
        {brand_nav_html}
        <span>{SITE_NAME}</span>
      </a>
      <nav class="nav-links" aria-label="Primary">
        <a id="nav-cap" href="#capabilities">{cap_th}</a>
        <a id="nav-res" href="#research">{res_th}</a>
        <a id="nav-vis" href="#vision">{vis_th}</a>
        <a id="nav-chr" href="{preview_base}/th/chronicle/" target="_blank" rel="noopener noreferrer">{chr_th}</a>
        <a id="nav-sec" href="{preview_base}/th/security/" target="_blank" rel="noopener noreferrer">{sec_th}</a>
      </nav>
      <div class="nav-controls">
        <button id="lang-toggle" class="pill-btn" type="button">{alt_th}</button>
        <button id="theme-toggle" class="pill-btn" type="button" aria-pressed="false" aria-label="Switch light or dark theme">◐ Theme</button>
        <a class="pill-btn" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">GitHub ↗</a>
      </div>
    </div>
  </header>

  <div id="standalone-main-host">
{main_th}
  </div>

  <footer class="site-footer">
    <div class="container">
      <div class="footer-compact">
        <div class="footer-brand">
          {brand_footer_html}
          <strong>{SITE_NAME}</strong>
          <span>{FOOTER_TAGLINE}</span>
        </div>
        <div class="footer-links">
          <a id="foot-chr" href="{preview_base}/th/chronicle/" target="_blank" rel="noopener noreferrer">{chr_th}</a>
          <a href="{preview_base}/posts/" target="_blank" rel="noopener noreferrer">Research (EN)</a>
          <a href="{preview_base}/th/posts/" target="_blank" rel="noopener noreferrer">คลังวิจัย (TH)</a>
          <a href="{preview_base}/zh/posts/" target="_blank" rel="noopener noreferrer">研究档案 (中文)</a>
          <a id="foot-sec" href="{preview_base}/th/security/" target="_blank" rel="noopener noreferrer">{sec_th}</a>
          <a href="{APEX_URL}" target="_blank" rel="noopener noreferrer">APEX ↗</a>
          <a href="mailto:{CONTACT_EMAIL}">{CONTACT_EMAIL}</a>
        </div>
      </div>
    </div>
  </footer>

  <script>
{rehoboam_js}
(function(){{
  var PAGES = {{ th: {main_th_js}, en: {main_en_js}, 'zh-Hans': {main_zh_js} }};
  var NAV = {{
    th: {nav_th_js},
    en: {nav_en_js},
    'zh-Hans': {nav_zh_js}
  }};
  var host = document.getElementById('standalone-main-host');
  var lbtn = document.getElementById('lang-toggle');
  if (lbtn && host) {{
    lbtn.addEventListener('click', function(){{
      var cur = document.documentElement.getAttribute('lang');
      var next = (cur === 'th') ? 'en' : ((cur === 'en') ? 'zh-Hans' : 'th');
      document.documentElement.setAttribute('lang', next);
      var n = NAV[next];
      lbtn.textContent = n.btn;
      document.getElementById('skip-link-el').textContent = n.skip;
      document.getElementById('nav-cap').textContent = n.cap;
      document.getElementById('nav-res').textContent = n.res;
      document.getElementById('nav-vis').textContent = n.vis;
      var chrEl = document.getElementById('nav-chr');
      chrEl.textContent = n.chr;
      chrEl.setAttribute('href', n.chrHref);
      var secEl = document.getElementById('nav-sec');
      secEl.textContent = n.sec;
      secEl.setAttribute('href', n.secHref);
      var fChr = document.getElementById('foot-chr');
      if (fChr) {{ fChr.textContent = n.chr; fChr.setAttribute('href', n.chrHref); }}
      var fSec = document.getElementById('foot-sec');
      if (fSec) {{ fSec.textContent = n.sec; fSec.setAttribute('href', n.secHref); }}
      host.innerHTML = PAGES[next];
      if (window.__NHL_BIND_REVEALS__) window.__NHL_BIND_REVEALS__();
      if (window.__NHL_INIT_TERMINAL__) window.__NHL_INIT_TERMINAL__();
      if (window.__NHL_INIT_HORIZONS__) window.__NHL_INIT_HORIZONS__();
      if (window.__NHL_INIT_INSTRUMENTS__) window.__NHL_INIT_INSTRUMENTS__();
    }});
  }}
}})();
  </script>
</body>
</html>
"##,
        skip_th = NAV_TH.skip,
        cap_th = NAV_TH.cap,
        res_th = NAV_TH.res,
        vis_th = NAV_TH.vis,
        chr_th = NAV_TH.chr,
        sec_th = NAV_TH.sec,
        alt_th = NAV_TH.alt_btn,
    );

    write_utf8(out_path, &html)?;
    Ok(html.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_preview_links_rewrites_zh_routes_and_fragments_only() {
        let input = r#"<a href="/zh/chronicle/#why-nohuman">A</a><a href="/zh/posts/slug-zh/">B</a><a href="https://example.com/zh/chronicle/">C</a>"#;
        let out = rewrite_preview_links(input, "https://nohumanlab.com");
        assert!(out.contains(r#"href="https://nohumanlab.com/zh/chronicle/#why-nohuman""#));
        assert!(out.contains(r#"href="https://nohumanlab.com/zh/posts/slug-zh/""#));
        assert!(out.contains(r#"href="https://example.com/zh/chronicle/""#));
        assert!(!out.contains(r#"href="https://nohumanlab.comhttps://"#));
    }
}
