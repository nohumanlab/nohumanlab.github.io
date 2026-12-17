// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Sovereign Pure-Std Rust site builder library (`#![forbid(unsafe_code)]`).

#![forbid(unsafe_code)]

pub mod audit_ssot;
pub mod audit_ui_js;
pub mod bifurcation_js;
pub mod citations;
pub mod collab_ssot;
pub mod error;
pub mod geo_markdown;
pub mod geo_seo;
pub mod horizons_canvas_js;
pub mod indexnow;
pub mod markdown;
pub mod pages_audit;
pub mod pages_audit_en;
pub mod pages_audit_th;
pub mod pages_audit_zh;
pub mod pages_chronicle_en;
pub mod pages_chronicle_th;
pub mod pages_chronicle_zh;
pub mod pages_home;
pub mod pages_home_en;
pub mod pages_home_th;
pub mod pages_home_zh;
pub mod pages_horizons;
pub mod pages_shell;
pub mod posts_catalog;
pub mod posts_entries;
pub mod posts_entries_thai_sea;
pub mod rehoboam_ssot;
pub mod sha256_manifest;
pub mod ssot;
pub mod standalone;
pub mod svg_assets;
pub mod svg_cs_eureka;
pub mod svg_lean4;
pub mod svg_nvfp4;
pub mod svg_rtx5090;
pub mod svg_sea_tokenizer;
pub mod svg_thai_ai;
pub mod svg_vprism;
pub mod svg_weight_forensics;
pub mod theme_js;
pub mod verify_live;
pub mod verify_wait;
pub mod wasm_client_js;

use std::fs;
use std::io;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static TMP_WRITE_SEQ: AtomicUsize = AtomicUsize::new(0);

use audit_ui_js::AUDIT_UI_JS;
use error::SiteError;
use geo_markdown::{build_llms_full_txt, build_llms_txt, build_page_markdown, LoadedPost};
use geo_seo::{build_feed_xml, build_robots_txt, build_sitemap_xml};
use markdown::markdown_to_article_html;
use pages_audit::build_audit_main;
use pages_chronicle_en::build_chronicle_en_main;
use pages_chronicle_th::build_chronicle_th_main;
use pages_chronicle_zh::build_chronicle_zh_main;
use pages_home::build_home_main;
use pages_shell::{build_404_main, build_reader_shell, build_security_main, wrap_shell, PageMeta};
use posts_catalog::{
    build_posts_index_main, POSTS, ROUTE_POSTS_EN, ROUTE_POSTS_TH, ROUTE_POSTS_ZH,
};
use sha256_manifest::emit_manifest_sha256;
use ssot::{
    preview_origin, CANONICAL_ORIGIN, CSP_HEADER_VALUE, HSTS_HEADER_VALUE, IMMUTABLE_CACHE_VALUE,
    INDEXNOW_KEY, INDEXNOW_KEY_FILE, MANIFEST_SUBDIRS, MIRROR_URL, ROUTE_AUDIT_EN,
    ROUTE_AUDIT_TH, ROUTE_AUDIT_ZH, ROUTE_CHRONICLE_EN, ROUTE_CHRONICLE_TH, ROUTE_CHRONICLE_ZH,
    ROUTE_HOME_EN, ROUTE_HOME_TH, ROUTE_HOME_ZH, ROUTE_SECURITY_EN, ROUTE_SECURITY_TH,
    ROUTE_SECURITY_ZH, SECURITY_EMAIL, SITE_ROUTES, STAGE_TOP_FILES, WWW_ORIGIN,
};
use svg_assets::{build_arch_svg, build_favicon_svg, build_inversion_svg, build_og_card_svg};
use svg_cs_eureka::{build_eureka_5gate_null_svg, build_eureka_track2_leads_svg};
use svg_lean4::{build_lean4_pipeline_svg, build_lean4_redteam_latency_svg};
use svg_nvfp4::{build_nvfp4_pareto_svg, build_nvfp4_roofline_svg};
use svg_rtx5090::{build_rtx5090_cupti_roadmap_svg, build_rtx5090_pipeline_svg};
use svg_sea_tokenizer::{
    build_sea_tokenizer_cross_script_svg, build_sea_tokenizer_reachability_svg,
};
use svg_thai_ai::{build_thai_ai_typhoon_tokenizer_svg, build_thai_asr_visai_parity_svg};
use svg_weight_forensics::{build_wf_cross_script_svg, build_wf_pm_split_svg};
use theme_js::THEME_AND_REVEAL_JS;
use wasm_client_js::build_rehoboam_client_js;

/// SSOT filename prefix for same-directory atomic temp files emitted by `write_utf8`.
pub const ATOMIC_TEMP_PREFIX: char = '.';
/// SSOT filename marker for same-directory atomic temp files emitted by `write_utf8`.
pub const ATOMIC_TEMP_MARKER: &str = ".tmp.";
/// SSOT separator between process ID and monotonic sequence number in atomic temp filenames.
pub const ATOMIC_TEMP_SEQ_SEP: char = '.';

fn is_valid_atomic_temp_base(base: &str) -> bool {
    let marker_stem = ATOMIC_TEMP_MARKER
        .strip_suffix(ATOMIC_TEMP_SEQ_SEP)
        .unwrap_or(ATOMIC_TEMP_MARKER);
    !base.is_empty()
        && base != "."
        && base != ".."
        && !base.contains('/')
        && !base.contains('\\')
        && !base.contains('\0')
        && !base.contains(ATOMIC_TEMP_MARKER)
        && !base.ends_with(marker_stem)
}

/// Builds the canonical same-directory atomic temp filename used by `write_utf8`.
/// Returns `None` fail-closed if `base` is empty, `.`/`..`, contains path separators/NUL,
/// or contains/ends with the temp marker so every `Some` output strictly round-trips through `parse_atomic_temp_name`.
pub fn atomic_temp_file_name(base: &str, pid: NonZeroU32, seq: usize) -> Option<String> {
    if !is_valid_atomic_temp_base(base) {
        return None;
    }
    Some(format!(
        "{ATOMIC_TEMP_PREFIX}{base}{ATOMIC_TEMP_MARKER}{pid}{ATOMIC_TEMP_SEQ_SEP}{seq}"
    ))
}

/// Parses a canonical `write_utf8` atomic temp filename into `(base, pid, seq)` iff it strictly
/// matches `atomic_temp_file_name(base, pid, seq)` with a valid base and non-zero `u32` pid.
pub fn parse_atomic_temp_name(name: &str) -> Option<(&str, NonZeroU32, usize)> {
    let rest = name.strip_prefix(ATOMIC_TEMP_PREFIX)?;
    let (base, suffix) = rest.split_once(ATOMIC_TEMP_MARKER)?;
    if !is_valid_atomic_temp_base(base) {
        return None;
    }
    let (pid_str, seq_str) = suffix.split_once(ATOMIC_TEMP_SEQ_SEP)?;
    let pid = pid_str.parse::<NonZeroU32>().ok()?;
    let seq = seq_str.parse::<usize>().ok()?;
    (atomic_temp_file_name(base, pid, seq).as_deref() == Some(name)).then_some((base, pid, seq))
}

/// Returns `true` iff `name` strictly matches `write_utf8`'s canonical atomic temp filename format.
pub fn is_atomic_temp_name(name: &str) -> bool {
    parse_atomic_temp_name(name).is_some()
}

/// Atomically writes `content` to `path` via a same-directory temp file and rename.
pub fn write_utf8(path: &Path, content: &str) -> Result<(), SiteError> {
    let pid = NonZeroU32::new(std::process::id()).ok_or_else(|| SiteError::Io {
        path: path.to_path_buf(),
        source: io::Error::new(io::ErrorKind::InvalidInput, "process id must be non-zero"),
    })?;
    let base = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| SiteError::Io {
            path: path.to_path_buf(),
            source: io::Error::new(
                io::ErrorKind::InvalidInput,
                "target path must have a valid UTF-8 file name",
            ),
        })?;
    let seq = TMP_WRITE_SEQ.fetch_add(1, Ordering::AcqRel);
    let tmp_name = atomic_temp_file_name(base, pid, seq).ok_or_else(|| SiteError::Io {
        path: path.to_path_buf(),
        source: io::Error::new(
            io::ErrorKind::InvalidInput,
            "target file name contains forbidden atomic temp marker or path delimiter",
        ),
    })?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| SiteError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    let parent_dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let tmp_path = parent_dir.join(tmp_name);
    let write_res = (|| -> io::Result<()> {
        use io::Write as _;
        let mut f = fs::File::create(&tmp_path)?;
        f.write_all(content.as_bytes())?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(source) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(SiteError::Io {
            path: tmp_path,
            source,
        });
    }
    if let Err(source) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(SiteError::Io {
            path: path.to_path_buf(),
            source,
        });
    }
    #[cfg(unix)]
    {
        let dir = fs::File::open(parent_dir).map_err(|source| SiteError::Io {
            path: parent_dir.to_path_buf(),
            source,
        })?;
        dir.sync_all().map_err(|source| SiteError::Io {
            path: parent_dir.to_path_buf(),
            source,
        })?;
    }
    Ok(())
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

    write_utf8(&root.join("favicon.svg"), &format!("{}\n", build_favicon_svg()))?;
    write_utf8(&assets.join("js").join("theme.js"), THEME_AND_REVEAL_JS)?;
    write_utf8(&assets.join("js").join("audit-ui.js"), AUDIT_UI_JS)?;
    write_utf8(&assets.join("js").join("rehoboam.js"), &build_rehoboam_client_js())?;
    write_utf8(&assets.join("og-card.svg"), build_og_card_svg())?;
    emit_og_card_png(root, &assets)?;
    write_utf8(&assets.join("rsi-4pillar-architecture.svg"), &build_arch_svg(false))?;
    write_utf8(&assets.join("rsi-4pillar-architecture-dark.svg"), &build_arch_svg(true))?;
    write_utf8(&assets.join("h100-vs-h200-inversion.svg"), &build_inversion_svg(false))?;
    write_utf8(&assets.join("h100-vs-h200-inversion-dark.svg"), &build_inversion_svg(true))?;
    write_utf8(&assets.join("nvfp4-sm90-pareto.svg"), &build_nvfp4_pareto_svg(false))?;
    write_utf8(&assets.join("nvfp4-sm90-pareto-dark.svg"), &build_nvfp4_pareto_svg(true))?;
    write_utf8(&assets.join("nvfp4-sm90-roofline.svg"), &build_nvfp4_roofline_svg(false))?;
    write_utf8(&assets.join("nvfp4-sm90-roofline-dark.svg"), &build_nvfp4_roofline_svg(true))?;
    write_utf8(&assets.join("lean4-7stage-pipeline.svg"), &build_lean4_pipeline_svg(false))?;
    write_utf8(&assets.join("lean4-7stage-pipeline-dark.svg"), &build_lean4_pipeline_svg(true))?;
    write_utf8(&assets.join("lean4-redteam-latency.svg"), &build_lean4_redteam_latency_svg(false))?;
    write_utf8(&assets.join("lean4-redteam-latency-dark.svg"), &build_lean4_redteam_latency_svg(true))?;
    write_utf8(&assets.join("rtx5090-sm120-sub7ms-pipeline.svg"), &build_rtx5090_pipeline_svg(false))?;
    write_utf8(&assets.join("rtx5090-sm120-sub7ms-pipeline-dark.svg"), &build_rtx5090_pipeline_svg(true))?;
    write_utf8(&assets.join("rtx5090-sm120-cupti-roadmap.svg"), &build_rtx5090_cupti_roadmap_svg(false))?;
    write_utf8(&assets.join("rtx5090-sm120-cupti-roadmap-dark.svg"), &build_rtx5090_cupti_roadmap_svg(true))?;
    write_utf8(&assets.join("wf-pm-split-mechanism.svg"), &build_wf_pm_split_svg(false))?;
    write_utf8(&assets.join("wf-pm-split-mechanism-dark.svg"), &build_wf_pm_split_svg(true))?;
    write_utf8(&assets.join("wf-cross-script-audit.svg"), &build_wf_cross_script_svg(false))?;
    write_utf8(&assets.join("wf-cross-script-audit-dark.svg"), &build_wf_cross_script_svg(true))?;
    write_utf8(&assets.join("eureka-5gate-null-contraction.svg"), &build_eureka_5gate_null_svg(false))?;
    write_utf8(&assets.join("eureka-5gate-null-contraction-dark.svg"), &build_eureka_5gate_null_svg(true))?;
    write_utf8(&assets.join("eureka-track2-calibration-leads.svg"), &build_eureka_track2_leads_svg(false))?;
    write_utf8(&assets.join("eureka-track2-calibration-leads-dark.svg"), &build_eureka_track2_leads_svg(true))?;
    write_utf8(&assets.join("thai-ai-typhoon-tokenizer-contrast.svg"), &build_thai_ai_typhoon_tokenizer_svg(false))?;
    write_utf8(&assets.join("thai-ai-typhoon-tokenizer-contrast-dark.svg"), &build_thai_ai_typhoon_tokenizer_svg(true))?;
    write_utf8(&assets.join("thai-asr-visai-parity-eval.svg"), &build_thai_asr_visai_parity_svg(false))?;
    write_utf8(&assets.join("thai-asr-visai-parity-eval-dark.svg"), &build_thai_asr_visai_parity_svg(true))?;
    write_utf8(&assets.join("sea-tokenizer-thai-reachability-index.svg"), &build_sea_tokenizer_reachability_svg(false))?;
    write_utf8(&assets.join("sea-tokenizer-thai-reachability-index-dark.svg"), &build_sea_tokenizer_reachability_svg(true))?;
    write_utf8(&assets.join("sea-tokenizer-cross-script-audit.svg"), &build_sea_tokenizer_cross_script_svg(false))?;
    write_utf8(&assets.join("sea-tokenizer-cross-script-audit-dark.svg"), &build_sea_tokenizer_cross_script_svg(true))?;

    write_utf8(
        &root.join(".well-known").join("security.txt"),
        &format!(
            "Contact: mailto:{SECURITY_EMAIL}\n\
             Expires: 2027-12-31T23:59:59.000Z\n\
             Preferred-Languages: en, th, zh\n\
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
             /llms.txt\n\
             \x20 Content-Type: text/plain; charset=utf-8\n\
             \n\
             /llms-full.txt\n\
             \x20 Content-Type: text/plain; charset=utf-8\n\
             \n\
             /{INDEXNOW_KEY_FILE}\n\
             \x20 Content-Type: text/plain; charset=utf-8\n\
             \n\
             /*.md\n\
             \x20 Content-Type: text/markdown; charset=utf-8\n\
             \n\
             /assets/fonts/*\n\
             \x20 Cache-Control: {IMMUTABLE_CACHE_VALUE}\n\
             \n\
             /assets/brand/*\n\
             \x20 Cache-Control: {IMMUTABLE_CACHE_VALUE}\n\
             \n\
             /assets/horizons/*\n\
             \x20 Cache-Control: {IMMUTABLE_CACHE_VALUE}\n\
             \n\
             /downloads/audit/*.pdf\n\
             \x20 Cache-Control: public, max-age=86400\n"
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
             /th/nhm-mirror {MIRROR_URL}/ 301\n\
             /zh/mirror {MIRROR_URL}/ 301\n\
             /zh/nhm-mirror {MIRROR_URL}/ 301\n"
        ),
    )?;

    write_utf8(&root.join("robots.txt"), &build_robots_txt())?;
    write_utf8(&root.join("sitemap.xml"), &build_sitemap_xml())?;
    write_utf8(&root.join("feed.xml"), &build_feed_xml())?;
    indexnow::validate_indexnow_key(INDEXNOW_KEY)?;
    write_utf8(&root.join(INDEXNOW_KEY_FILE), INDEXNOW_KEY)?;

    let mut loaded_posts: Vec<LoadedPost<'_>> = Vec::with_capacity(POSTS.len());
    for entry in &POSTS {
        let en_md = read_utf8(&root.join("content").join(entry.content_en_file))?;
        let th_md = read_utf8(&root.join("content").join(entry.content_th_file))?;
        let zh_md = read_utf8(&root.join("content").join(entry.content_zh_file))?;
        loaded_posts.push(LoadedPost {
            entry,
            en_md,
            th_md,
            zh_md,
        });
    }
    write_utf8(&root.join("llms.txt"), &build_llms_txt())?;
    write_utf8(&root.join("llms-full.txt"), &build_llms_full_txt(&loaded_posts))?;
    for route in &SITE_ROUTES {
        let rel_md = route.md_path.trim_start_matches('/');
        write_utf8(&root.join(rel_md), &build_page_markdown(route, &loaded_posts))?;
    }

    write_utf8(
        &root.join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_HOME_EN), &build_home_main("en")),
    )?;

    write_utf8(
        &root.join("th").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_HOME_TH), &build_home_main("th")),
    )?;

    write_utf8(
        &root.join("zh").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_HOME_ZH), &build_home_main("zh-Hans")),
    )?;

    write_utf8(
        &root.join("posts").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_POSTS_EN), &build_posts_index_main("en")),
    )?;

    write_utf8(
        &root.join("th").join("posts").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_POSTS_TH), &build_posts_index_main("th")),
    )?;

    write_utf8(
        &root.join("zh").join("posts").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_POSTS_ZH), &build_posts_index_main("zh-Hans")),
    )?;

    write_utf8(
        &root.join("chronicle").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_CHRONICLE_EN), &build_chronicle_en_main()),
    )?;

    write_utf8(
        &root.join("th").join("chronicle").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_CHRONICLE_TH), &build_chronicle_th_main()),
    )?;

    write_utf8(
        &root.join("zh").join("chronicle").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_CHRONICLE_ZH), &build_chronicle_zh_main()),
    )?;

    write_utf8(
        &root.join("security").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_SECURITY_EN), &build_security_main("en")),
    )?;

    write_utf8(
        &root.join("th").join("security").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_SECURITY_TH), &build_security_main("th")),
    )?;

    write_utf8(
        &root.join("zh").join("security").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_SECURITY_ZH), &build_security_main("zh-Hans")),
    )?;

    write_utf8(
        &root.join("audit").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_AUDIT_EN), &build_audit_main("en")),
    )?;

    write_utf8(
        &root.join("th").join("audit").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_AUDIT_TH), &build_audit_main("th")),
    )?;

    write_utf8(
        &root.join("zh").join("audit").join("index.html"),
        &wrap_shell(&PageMeta::from_route(&ROUTE_AUDIT_ZH), &build_audit_main("zh-Hans")),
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
                zh_path: "/zh/",
                md_path: None,
                breadcrumb_label: "404",
                include_rehoboam_js: false,
                include_audit_js: false,
                preload_serif: true,
                is_error_page: true,
                published_date: None,
            },
            build_404_main(),
        ),
    )?;

    for lp in &loaded_posts {
        let (en_body, en_toc) = markdown_to_article_html(&lp.en_md, "en", lp.entry.figures);
        let (th_body, th_toc) = markdown_to_article_html(&lp.th_md, "th", lp.entry.figures);
        let (zh_body, zh_toc) = markdown_to_article_html(&lp.zh_md, "zh-Hans", lp.entry.figures);

        write_utf8(
            &root.join("posts").join(lp.entry.en_slug).join("index.html"),
            &wrap_shell(
                &PageMeta::from_route(&lp.entry.route_en),
                &build_reader_shell(lp.entry, &en_body, &en_toc, "en"),
            ),
        )?;

        write_utf8(
            &root.join("posts").join(lp.entry.th_slug).join("index.html"),
            &wrap_shell(
                &PageMeta::from_route(&lp.entry.route_th),
                &build_reader_shell(lp.entry, &th_body, &th_toc, "th"),
            ),
        )?;

        write_utf8(
            &root.join("posts").join(lp.entry.zh_slug).join("index.html"),
            &wrap_shell(
                &PageMeta::from_route(&lp.entry.route_zh),
                &build_reader_shell(lp.entry, &zh_body, &zh_toc, "zh-Hans"),
            ),
        )?;
    }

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

    for item in STAGE_TOP_FILES.iter().chain(MANIFEST_SUBDIRS.iter()) {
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

#[cfg(test)]
mod tests {
    use super::{
        atomic_temp_file_name, is_atomic_temp_name, parse_atomic_temp_name, read_utf8, write_utf8,
    };
    use std::fs;
    use std::num::NonZeroU32;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn atomic_temp_name_roundtrip_and_strict_parser_rejects_malformed() {
        let pid_a = NonZeroU32::new(12345).expect("non-zero pid");
        let pid_max = NonZeroU32::MAX;
        for (base, pid, seq) in [
            ("index.html", pid_a, 0usize),
            ("index.html", pid_a, 7usize),
            (".nojekyll", pid_a, 1usize),
            ("MANIFEST.sha256", pid_max, usize::MAX),
        ] {
            let generated =
                atomic_temp_file_name(base, pid, seq).expect("valid base should build temp name");
            assert_eq!(
                parse_atomic_temp_name(&generated),
                Some((base, pid, seq)),
                "failed to roundtrip {generated}"
            );
            assert!(is_atomic_temp_name(&generated), "failed to match {generated}");
        }
        // Invalid basenames fail closed with None (zero silent fallback).
        for bad_base in ["", ".", "..", "a/b", "a\\b", "a\0b", "foo.tmp", "foo.tmp.bar", ".tmp.1"] {
            assert_eq!(
                atomic_temp_file_name(bad_base, pid_a, 3),
                None,
                "expected fail-closed None for {bad_base:?}"
            );
        }
        for bad in [
            "index.html",
            ".nojekyll",
            "..tmp.1.2",
            "...tmp.1.2",
            "....tmp.1.2",
            ".tmp.1.2",
            "a.tmp.1.2",
            ".a.tmp.abc.1",
            ".a.tmp.1",
            ".a.tmp.0.1",
            ".a.tmp.01.1",
            ".a.tmp.1.01",
            ".a.tmp.1.00",
            ".a.tmp.+1.0",
            ".a.tmp.1.+0",
            ".a/b.tmp.1.0",
            ".a\\b.tmp.1.0",
            ".a\0b.tmp.1.0",
            ".a.tmp.1.2.tmp.3.4",
            ".a.tmp.bar.tmp.3.4",
            ".foo.tmp.tmp.1.0",
            "..tmp.foo.tmp.1.0",
            ".a.tmp.4294967296.0",
            ".a.tmp.1.99999999999999999999999999999",
        ] {
            assert!(!is_atomic_temp_name(bad), "unexpected match for {bad}");
        }
    }

    #[test]
    fn write_utf8_overwrites_atomically_with_zero_leftover_temps() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "nhl_atomic_write_test_{}_{nanos}",
            std::process::id()
        ));
        let target = dir.join("nested").join("artifact.txt");

        write_utf8(&target, "v1").expect("initial atomic write");
        write_utf8(&target, "v2-updated").expect("atomic overwrite");
        assert_eq!(read_utf8(&target).expect("read back"), "v2-updated");

        // Forbidden temp-marker filenames fail closed before creating directories or files.
        let rejected = dir.join("never_created").join("bad.tmp.name");
        let err = write_utf8(&rejected, "nope").expect_err("forbidden temp marker must fail closed");
        assert!(matches!(
            err,
            super::error::SiteError::Io { ref source, .. }
                if source.kind() == std::io::ErrorKind::InvalidInput
        ));
        assert!(!dir.join("never_created").exists());

        let entries: Vec<String> = fs::read_dir(target.parent().expect("parent"))
            .expect("read_dir")
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        assert_eq!(entries, vec!["artifact.txt".to_string()]);

        let _ = fs::remove_dir_all(&dir);
    }
}
