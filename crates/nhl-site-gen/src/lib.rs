// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Sovereign Pure-Std Rust site builder library (`#![forbid(unsafe_code)]`).

#![forbid(unsafe_code)]

pub mod bifurcation_js;
pub mod error;
pub mod horizons_canvas_js;
pub mod markdown;
pub mod pages_chronicle_en;
pub mod pages_chronicle_th;
pub mod pages_home;
pub mod pages_home_en;
pub mod pages_home_th;
pub mod pages_horizons;
pub mod pages_shell;
pub mod sha256_manifest;
pub mod ssot;
pub mod standalone;
pub mod svg_assets;
pub mod theme_js;
pub mod verify_live;
pub mod wasm_client_js;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use error::SiteError;
use markdown::markdown_to_article_html;
use pages_chronicle_en::build_chronicle_en_main;
use pages_chronicle_th::build_chronicle_th_main;
use pages_home::build_home_main;
use pages_shell::{build_404_main, build_reader_shell, build_security_main, wrap_shell, PageMeta};
use sha256_manifest::emit_manifest_sha256;
use ssot::{
    preview_origin, CANONICAL_ORIGIN, CSP_HEADER_VALUE, HSTS_HEADER_VALUE, IMMUTABLE_CACHE_VALUE,
    MIRROR_URL, POST_PUBLISHED_DATE, SECURITY_EMAIL, SITE_LASTMOD_DATE, SITE_NAME, WWW_ORIGIN,
};
use svg_assets::{build_arch_svg, build_favicon_svg, build_inversion_svg, build_og_card_svg};
use theme_js::THEME_AND_REVEAL_JS;
use wasm_client_js::build_rehoboam_client_js;

pub fn write_utf8(path: &Path, content: &str) -> Result<(), SiteError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| SiteError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, content).map_err(|source| SiteError::Io {
        path: path.to_path_buf(),
        source,
    })
}

pub fn read_utf8(path: &Path) -> Result<String, SiteError> {
    fs::read_to_string(path).map_err(|source| SiteError::Io {
        path: path.to_path_buf(),
        source,
    })
}

pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn emit_og_card_png(root: &Path, assets: &Path) -> Result<(), SiteError> {
    let master = root.join("content").join("og-card-master.png");
    let dest = assets.join("og-card.png");
    let raw = fs::read(&master).map_err(|source| SiteError::Io {
        path: master.clone(),
        source,
    })?;
    let valid_png = raw.len() >= 24
        && raw.starts_with(b"\x89PNG\r\n\x1a\n")
        && &raw[12..16] == b"IHDR"
        && u32::from_be_bytes([raw[16], raw[17], raw[18], raw[19]]) == 1200
        && u32::from_be_bytes([raw[20], raw[21], raw[22], raw[23]]) == 630;
    if !valid_png {
        return Err(SiteError::Io {
            path: master,
            source: io::Error::new(
                io::ErrorKind::InvalidData,
                "content/og-card-master.png must be a valid 1200x630 PNG",
            ),
        });
    }
    fs::write(&dest, &raw).map_err(|source| SiteError::Io { path: dest, source })
}

pub fn build_all(root: &Path) -> Result<(), SiteError> {
    let wasm_dest = root.join("assets").join("wasm").join("rehoboam_ring.wasm");
    if let Some(p) = wasm_dest.parent() {
        fs::create_dir_all(p).map_err(|source| SiteError::Io {
            path: p.to_path_buf(),
            source,
        })?;
    }
    let wasm_bytes = rehoboam_wasm::compile_rehoboam_wasm();
    fs::write(&wasm_dest, wasm_bytes).map_err(|source| SiteError::Io {
        path: wasm_dest,
        source,
    })?;

    write_utf8(&root.join(".nojekyll"), "")?;
    write_utf8(&root.join("CNAME"), "nohumanlab.com\n")?;

    let assets = root.join("assets");
    let fav_png_path = assets.join("brand").join("favicon-64.png");
    let fav_png_raw = fs::read(&fav_png_path).map_err(|source| SiteError::Io {
        path: fav_png_path,
        source,
    })?;
    let fav_png_b64 = base64_encode(&fav_png_raw);

    write_utf8(&root.join("favicon.svg"), &format!("{}\n", build_favicon_svg(&fav_png_b64)))?;
    write_utf8(&assets.join("js").join("theme.js"), THEME_AND_REVEAL_JS)?;
    write_utf8(&assets.join("js").join("rehoboam.js"), &build_rehoboam_client_js())?;
    write_utf8(&assets.join("og-card.svg"), &build_og_card_svg(&fav_png_b64))?;
    emit_og_card_png(root, &assets)?;
    write_utf8(&assets.join("rsi-4pillar-architecture.svg"), &build_arch_svg(false))?;
    write_utf8(&assets.join("rsi-4pillar-architecture-dark.svg"), &build_arch_svg(true))?;
    write_utf8(&assets.join("h100-vs-h200-inversion.svg"), &build_inversion_svg(false))?;
    write_utf8(&assets.join("h100-vs-h200-inversion-dark.svg"), &build_inversion_svg(true))?;

    write_utf8(
        &root.join(".well-known").join("security.txt"),
        &format!(
            "Contact: mailto:{SECURITY_EMAIL}\n\
             Expires: 2027-12-31T23:59:59.000Z\n\
             Preferred-Languages: en, th\n\
             Canonical: {CANONICAL_ORIGIN}/.well-known/security.txt\n"
        ),
    )?;

    write_utf8(
        &root.join("_headers"),
        &format!(
            "/*\n\
             \x20 Strict-Transport-Security: {HSTS_HEADER_VALUE}\n\
             \x20 X-Content-Type-Options: nosniff\n\
             \x20 X-Frame-Options: DENY\n\
             \x20 Referrer-Policy: strict-origin-when-cross-origin\n\
             \x20 Permissions-Policy: camera=(), microphone=(), geolocation=(), interest-cohort=()\n\
             \x20 Content-Security-Policy: {CSP_HEADER_VALUE}\n\
             \n\
             /assets/fonts/*\n\
             \x20 Cache-Control: {IMMUTABLE_CACHE_VALUE}\n\
             \n\
             /assets/brand/*\n\
             \x20 Cache-Control: {IMMUTABLE_CACHE_VALUE}\n\
             \n\
             /assets/horizons/*\n\
             \x20 Cache-Control: {IMMUTABLE_CACHE_VALUE}\n"
        ),
    )?;

    let www_http = WWW_ORIGIN.replacen("https://", "http://", 1);
    write_utf8(
        &root.join("_redirects"),
        &format!(
            "{WWW_ORIGIN}/* {CANONICAL_ORIGIN}/:splat 301\n\
             {www_http}/* {CANONICAL_ORIGIN}/:splat 301\n\
             /mirror {MIRROR_URL}/ 301\n\
             /mirror/* {MIRROR_URL}/:splat 301\n\
             /nhm-mirror {MIRROR_URL}/ 301\n\
             /nhm-mirror/* {MIRROR_URL}/:splat 301\n\
             /th/mirror {MIRROR_URL}/ 301\n\
             /th/nhm-mirror {MIRROR_URL}/ 301\n"
        ),
    )?;

    write_utf8(
        &root.join("robots.txt"),
        &format!("User-agent: *\nAllow: /\nSitemap: {CANONICAL_ORIGIN}/sitemap.xml\n"),
    )?;

    write_utf8(
        &root.join("sitemap.xml"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/</loc><lastmod>{SITE_LASTMOD_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/th/</loc><lastmod>{SITE_LASTMOD_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/chronicle/</loc><lastmod>{SITE_LASTMOD_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/th/chronicle/</loc><lastmod>{SITE_LASTMOD_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/security/</loc><lastmod>{SITE_LASTMOD_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/th/security/</loc><lastmod>{SITE_LASTMOD_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/</loc><lastmod>{POST_PUBLISHED_DATE}</lastmod></url>\n\
             \x20 <url><loc>{CANONICAL_ORIGIN}/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/</loc><lastmod>{POST_PUBLISHED_DATE}</lastmod></url>\n\
             </urlset>\n"
        ),
    )?;

    write_utf8(
        &root.join("feed.xml"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
             <feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
             \x20 <title>{SITE_NAME} Research</title>\n\
             \x20 <subtitle>Bounded recursive self-improvement verified by bare-metal silicon and Lean 4 proofs.</subtitle>\n\
             \x20 <link href=\"{CANONICAL_ORIGIN}/feed.xml\" rel=\"self\"/>\n\
             \x20 <link href=\"{CANONICAL_ORIGIN}/\"/>\n\
             \x20 <updated>{SITE_LASTMOD_DATE}T00:00:00Z</updated>\n\
             \x20 <id>{CANONICAL_ORIGIN}/</id>\n\
             \x20 <author><name>{SITE_NAME}</name><uri>{CANONICAL_ORIGIN}/</uri></author>\n\
             \x20 <entry>\n\
             \x20   <title>From the Third Hemisphere to an Interstellar Covenant — Origin &amp; Architectural Chronicle</title>\n\
             \x20   <link href=\"{CANONICAL_ORIGIN}/chronicle/\"/>\n\
             \x20   <id>{CANONICAL_ORIGIN}/chronicle/</id>\n\
             \x20   <updated>{SITE_LASTMOD_DATE}T00:00:00Z</updated>\n\
             \x20   <summary>Verified origin monograph with 3-tier epistemic status tags across SHA-256 memory, 360-article guardrails, simulated worlds, and 1.01 PF/s silicon.</summary>\n\
             \x20 </entry>\n\
             \x20 <entry>\n\
             \x20   <title>How Our Bounded Self-Improving Kernel Lab Caught a +28% H100 -> -12.5% H200 Trap for $0.14</title>\n\
             \x20   <link href=\"{CANONICAL_ORIGIN}/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/\"/>\n\
             \x20   <id>{CANONICAL_ORIGIN}/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/</id>\n\
             \x20   <updated>{POST_PUBLISHED_DATE}T00:00:00Z</updated>\n\
             \x20   <summary>Empirical postmortem of outcome-enforcing RSI across Hopper SM90 CUDA Graphs and Pure-Rust Lean 4.36.</summary>\n\
             \x20 </entry>\n\
             </feed>\n"
        ),
    )?;

    let en_md = read_utf8(&root.join("content").join("2026-11-24-bounded-rsi-h100-to-h200-trap.md"))?;
    let th_md = read_utf8(&root.join("content").join("2026-11-24-bounded-rsi-h100-to-h200-trap-th.md"))?;
    let (en_body, en_toc) = markdown_to_article_html(&en_md, "en");
    let (th_body, th_toc) = markdown_to_article_html(&th_md, "th");

    write_utf8(
        &root.join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "NoHuman Lab — We Do Not Predict the Future. We Author It.",
                description: "We do not predict the future. We author it. Bounded recursive self-improvement verified by bare-metal silicon and Lean 4 (--trust=0) proofs.",
                lang: "en",
                canonical_path: "/",
                en_path: "/",
                th_path: "/th/",
                alt_lang_href: "/th/",
                alt_lang_label: "TH ภาษาไทย",
                include_rehoboam_js: true,
                preload_serif: true,
                is_error_page: false,
                published_date: None,
            },
            &build_home_main("en"),
        ),
    )?;

    write_utf8(
        &root.join("th").join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "NoHuman Lab — เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียนมันขึ้นมา",
                description: "We do not predict the future. We author it. — สถาปัตยกรรม Bounded Recursive Self-Improvement ที่ล็อกผลลัพธ์ด้วยคณิตศาสตร์และซิลิคอนจริง",
                lang: "th",
                canonical_path: "/th/",
                en_path: "/",
                th_path: "/th/",
                alt_lang_href: "/",
                alt_lang_label: "EN English",
                include_rehoboam_js: true,
                preload_serif: false,
                is_error_page: false,
                published_date: None,
            },
            &build_home_main("th"),
        ),
    )?;

    write_utf8(
        &root.join("chronicle").join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "Origin & Architectural Chronicle — From the Third Hemisphere to an Interstellar Covenant | NoHuman Lab",
                description: "Verified origin monograph of NoHuman Lab: SHA-256 exocortex memory, 360-article constitutional guardrails, simulated pre-flight worlds, 1.01 PF/s silicon, and explicit epistemic status tags.",
                lang: "en",
                canonical_path: "/chronicle/",
                en_path: "/chronicle/",
                th_path: "/th/chronicle/",
                alt_lang_href: "/th/chronicle/",
                alt_lang_label: "TH ภาษาไทย",
                include_rehoboam_js: false,
                preload_serif: true,
                is_error_page: false,
                published_date: Some("2026-11-25"),
            },
            build_chronicle_en_main(),
        ),
    )?;

    write_utf8(
        &root.join("th").join("chronicle").join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "จุดกำเนิดและสถาปัตยกรรม — จากสมองซีกที่สาม สู่พันธสัญญาข้ามดวงดาว | NoHuman Lab",
                description: "บันทึกจุดกำเนิดจริงของ NoHuman Lab พร้อมป้ายแยกสถานะความจริง 3 ระดับ: สมองซีกที่สาม รัฐธรรมนูญ 360 มาตรา โลกจำลองก่อนลงมือจริง และเคอร์เนล 1.01 PF/s",
                lang: "th",
                canonical_path: "/th/chronicle/",
                en_path: "/chronicle/",
                th_path: "/th/chronicle/",
                alt_lang_href: "/chronicle/",
                alt_lang_label: "EN English",
                include_rehoboam_js: false,
                preload_serif: false,
                is_error_page: false,
                published_date: Some("2026-11-25"),
            },
            build_chronicle_th_main(),
        ),
    )?;

    write_utf8(
        &root.join("security").join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "Security & Verification Standards | NoHuman Lab",
                description: "Cryptographic reproducibility, strict zero-inline CSP policy, and RFC 9116 disclosure.",
                lang: "en",
                canonical_path: "/security/",
                en_path: "/security/",
                th_path: "/th/security/",
                alt_lang_href: "/th/security/",
                alt_lang_label: "TH ภาษาไทย",
                include_rehoboam_js: false,
                preload_serif: true,
                is_error_page: false,
                published_date: None,
            },
            &build_security_main("en"),
        ),
    )?;

    write_utf8(
        &root.join("th").join("security").join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "มาตรฐานความปลอดภัยและการพิสูจน์ผล | NoHuman Lab",
                description: "การตรวจสอบซ้ำระดับ SHA-256 นโยบาย Strict Zero-Inline CSP และช่องทางเปิดเผยช่องโหว่ตามมาตรฐาน RFC 9116",
                lang: "th",
                canonical_path: "/th/security/",
                en_path: "/security/",
                th_path: "/th/security/",
                alt_lang_href: "/security/",
                alt_lang_label: "EN English",
                include_rehoboam_js: false,
                preload_serif: false,
                is_error_page: false,
                published_date: None,
            },
            &build_security_main("th"),
        ),
    )?;

    write_utf8(
        &root.join("404.html"),
        &wrap_shell(
            &PageMeta {
                title: "404 — Route Outside Verified Bounds | NoHuman Lab",
                description: "Fail-closed navigation guard for unverified routes on nohumanlab.com.",
                lang: "en",
                canonical_path: "/404.html",
                en_path: "/",
                th_path: "/th/",
                alt_lang_href: "/th/",
                alt_lang_label: "TH ภาษาไทย",
                include_rehoboam_js: false,
                preload_serif: true,
                is_error_page: true,
                published_date: None,
            },
            build_404_main(),
        ),
    )?;

    let post_en = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/";
    let post_th = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/";

    write_utf8(
        &root
            .join("posts")
            .join("2026-11-24-bounded-rsi-h100-to-h200-trap")
            .join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "How Our Bounded Self-Improving Kernel Lab Caught a +28% H100 -> -12.5% H200 Trap for $0.14 | NoHuman Lab",
                description: "Empirical postmortem of outcome-enforcing RSI across Hopper SM90 CUDA Graphs and Pure-Rust Lean 4.36.",
                lang: "en",
                canonical_path: post_en,
                en_path: post_en,
                th_path: post_th,
                alt_lang_href: post_th,
                alt_lang_label: "TH ภาษาไทย",
                include_rehoboam_js: false,
                preload_serif: true,
                is_error_page: false,
                published_date: Some("2026-11-24"),
            },
            &build_reader_shell(&en_body, &en_toc, "en", post_th),
        ),
    )?;

    write_utf8(
        &root
            .join("posts")
            .join("2026-11-24-bounded-rsi-h100-to-h200-trap-th")
            .join("index.html"),
        &wrap_shell(
            &PageMeta {
                title: "ทำไมตัวตรวจของ NoHuman Lab ถึงสั่งโยนทิ้งแพตช์ GPU +28% บน H100 หลังจับโป๊ะ -12.5% บน H200 ในงบ $0.14 | NoHuman Lab",
                description: "บันทึกวิศวกรรมเบื้องหลังสถาปัตยกรรมบังคับผลลัพธ์บน H100/H200 และ Lean 4.36",
                lang: "th",
                canonical_path: post_th,
                en_path: post_en,
                th_path: post_th,
                alt_lang_href: post_en,
                alt_lang_label: "EN English",
                include_rehoboam_js: false,
                preload_serif: false,
                is_error_page: false,
                published_date: Some("2026-11-24"),
            },
            &build_reader_shell(&th_body, &th_toc, "th", post_en),
        ),
    )?;

    emit_manifest_sha256(root)?;

    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), SiteError> {
    fs::create_dir_all(dst).map_err(|source| SiteError::Io {
        path: dst.to_path_buf(),
        source,
    })?;
    for entry_res in fs::read_dir(src).map_err(|source| SiteError::Io {
        path: src.to_path_buf(),
        source,
    })? {
        let entry = entry_res.map_err(|source| SiteError::Io {
            path: src.to_path_buf(),
            source,
        })?;
        let s_path = entry.path();
        let d_path = dst.join(entry.file_name());
        if s_path.is_dir() {
            copy_dir_recursive(&s_path, &d_path)?;
        } else {
            fs::copy(&s_path, &d_path).map_err(|source| SiteError::Io {
                path: d_path,
                source,
            })?;
        }
    }
    Ok(())
}

fn rewrite_html_root_attrs(html: &str, prefix: &str) -> String {
    let mut out = String::with_capacity(html.len() + 512);
    let mut rest = html;
    let keys = ["href=\"/", "src=\"/", "data-wasm-src=\"/"];
    while !rest.is_empty() {
        let mut earliest: Option<(usize, &str)> = None;
        for &k in &keys {
            if let Some(pos) = rest.find(k) {
                if earliest.is_none_or(|(ep, _)| pos < ep) {
                    earliest = Some((pos, k));
                }
            }
        }
        if let Some((pos, k)) = earliest {
            out.push_str(&rest[..pos]);
            let after_slash = &rest[pos + k.len()..];
            if after_slash.starts_with('/') {
                out.push_str(k);
            } else {
                out.push_str(&k[..k.len() - 1]);
                out.push_str(prefix);
                out.push('/');
            }
            rest = after_slash;
        } else {
            out.push_str(rest);
            break;
        }
    }
    out
}

pub fn stage_mockup(root: &Path, stage_dir: &Path, prefix: &str) -> Result<usize, SiteError> {
    if stage_dir.exists() {
        fs::remove_dir_all(stage_dir).map_err(|source| SiteError::Io {
            path: stage_dir.to_path_buf(),
            source,
        })?;
    }
    fs::create_dir_all(stage_dir).map_err(|source| SiteError::Io {
        path: stage_dir.to_path_buf(),
        source,
    })?;

    for item in [
        "404.html",
        "index.html",
        "style.css",
        "favicon.svg",
        "feed.xml",
        "robots.txt",
        "sitemap.xml",
        "assets",
        "th",
        "chronicle",
        "security",
        "posts",
        ".well-known",
    ] {
        let s = root.join(item);
        let d = stage_dir.join(item);
        if s.is_dir() {
            copy_dir_recursive(&s, &d)?;
        } else {
            fs::copy(&s, &d).map_err(|source| SiteError::Io { path: d, source })?;
        }
    }

    let css_path = stage_dir.join("style.css");
    let css = read_utf8(&css_path)?;
    write_utf8(
        &css_path,
        &css.replace("url(\"/assets/", &format!("url(\"{prefix}/assets/")),
    )?;

    let preview_orig = preview_origin();
    let mut html_files = Vec::new();
    collect_files_by_ext(stage_dir, "html", &mut html_files)?;
    for f in &html_files {
        let raw = read_utf8(f)?;
        let rewritten = rewrite_html_root_attrs(&raw, prefix).replace(
            &format!("{CANONICAL_ORIGIN}/assets/og-card.png"),
            &format!("{preview_orig}{prefix}/assets/og-card.png"),
        );
        write_utf8(f, &rewritten)?;
    }
    emit_manifest_sha256(stage_dir)?;
    Ok(html_files.len())
}

pub fn collect_files_by_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) -> Result<(), SiteError> {
    for entry_res in fs::read_dir(dir).map_err(|source| SiteError::Io {
        path: dir.to_path_buf(),
        source,
    })? {
        let entry = entry_res.map_err(|source| SiteError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let p = entry.path();
        if p.is_dir() {
            collect_files_by_ext(&p, ext, out)?;
        } else if p.extension().and_then(|s| s.to_str()) == Some(ext) {
            out.push(p);
        }
    }
    Ok(())
}
