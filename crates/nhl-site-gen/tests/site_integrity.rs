// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Enterprise site integrity, Strict CSP, A11y, WASM header, WOFF2/PNG binary, OPSEC, and JS syntax tests.

#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::io;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use nhl_site_gen::{
    atomic_temp_file_name, build_all, collect_files_by_ext, is_atomic_temp_name, read_utf8,
    repo_root, write_utf8,
};

type TestResult = Result<(), Box<dyn Error>>;

static BUILD_ONCE: OnceLock<Result<(), String>> = OnceLock::new();

fn ensure_built() -> Result<PathBuf, Box<dyn Error>> {
    let root = repo_root();
    let res = BUILD_ONCE.get_or_init(|| build_all(&root).map_err(|e| e.to_string()));
    if let Err(msg) = res {
        return Err(msg.clone().into());
    }
    Ok(root)
}

#[test]
fn test_01_enterprise_pages_wasm_woff2_png_and_strict_csp() -> TestResult {
    let root = ensure_built()?;

    let required = [
        ".nojekyll", "404.html", "CNAME", "MANIFEST.sha256", "_headers", "_redirects",
        "robots.txt", "sitemap.xml", "feed.xml", "llms.txt", "llms-full.txt",
        nhl_site_gen::ssot::INDEXNOW_KEY_FILE,
        "index.md", "th/index.md", "zh/index.md", "posts/index.md", "th/posts/index.md", "zh/posts/index.md",
        "chronicle/index.md", "th/chronicle/index.md", "zh/chronicle/index.md",
        "audit/index.md", "th/audit/index.md", "zh/audit/index.md",
        "security/index.md", "th/security/index.md", "zh/security/index.md",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/index.md",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/index.md",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/index.md",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/index.md",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/index.md",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/index.md",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/index.md",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/index.md",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/index.md",
        "posts/2026-12-16-pm-blind-spot-weight-forensics/index.md",
        "posts/2026-12-16-pm-blind-spot-weight-forensics-th/index.md",
        "posts/2026-12-16-pm-blind-spot-weight-forensics-zh/index.md",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.md",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/index.md",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/index.md",
        "posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md",
        "posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.md",
        "posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/index.md",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.md",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/index.md",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.md",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/index.md",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/index.md",
        "favicon.svg", "style.css", "index.html", "th/index.html", "zh/index.html",
        "posts/index.html", "th/posts/index.html", "zh/posts/index.html", "chronicle/index.html", "th/chronicle/index.html", "zh/chronicle/index.html",
        "audit/index.html", "th/audit/index.html", "zh/audit/index.html",
        "security/index.html", "th/security/index.html", "zh/security/index.html", ".well-known/security.txt",
        "downloads/audit/01_NoHumanLab_Audit_Overview_EN.pdf",
        "downloads/audit/02_NoHumanLab_Audit_Overview_TH.pdf",
        "downloads/audit/NoHumanLab_Showcase_Baseline_Vulnerable_2026.pdf",
        "downloads/audit/NoHumanLab_Showcase_PostRemediation_Hardened_2026.pdf",
        "assets/og-card.svg", "assets/og-card.png",
        "assets/brand/logo-light.webp", "assets/brand/logo-dark.webp",
        "assets/brand/logo-mark-512.png", "assets/brand/favicon-64.png", "assets/brand/apple-touch-icon.png",
        "assets/brand/nohumanlab-mark-currentColor.svg", "assets/brand/nohumanlab-mark-obsidian.svg",
        "assets/brand/nohumanlab-mark-light.svg", "assets/brand/nohumanlab-favicon-16.svg",
        "assets/js/theme.js", "assets/js/audit-ui.js", "assets/js/rehoboam.js", "assets/wasm/rehoboam_ring.wasm",
        "assets/horizons/horizon-01-horse.webp", "assets/horizons/horizon-02-bison.webp",
        "assets/horizons/horizon-03-eagle.webp", "assets/horizons/horizon-04-fly.webp",
        "assets/rsi-4pillar-architecture.svg", "assets/rsi-4pillar-architecture-dark.svg",
        "assets/h100-vs-h200-inversion.svg", "assets/h100-vs-h200-inversion-dark.svg",
        "assets/nvfp4-sm90-pareto.svg", "assets/nvfp4-sm90-pareto-dark.svg",
        "assets/nvfp4-sm90-roofline.svg", "assets/nvfp4-sm90-roofline-dark.svg",
        "assets/lean4-7stage-pipeline.svg", "assets/lean4-7stage-pipeline-dark.svg",
        "assets/lean4-redteam-latency.svg", "assets/lean4-redteam-latency-dark.svg",
        "assets/rtx5090-sm120-sub7ms-pipeline.svg", "assets/rtx5090-sm120-sub7ms-pipeline-dark.svg",
        "assets/rtx5090-sm120-cupti-roadmap.svg", "assets/rtx5090-sm120-cupti-roadmap-dark.svg",
        "assets/wf-pm-split-mechanism.svg", "assets/wf-pm-split-mechanism-dark.svg",
        "assets/wf-cross-script-audit.svg", "assets/wf-cross-script-audit-dark.svg",
        "assets/eureka-5gate-null-contraction.svg", "assets/eureka-5gate-null-contraction-dark.svg",
        "assets/eureka-track2-calibration-leads.svg", "assets/eureka-track2-calibration-leads-dark.svg",
        "assets/thai-ai-typhoon-tokenizer-contrast.svg", "assets/thai-ai-typhoon-tokenizer-contrast-dark.svg",
        "assets/thai-asr-visai-parity-eval.svg", "assets/thai-asr-visai-parity-eval-dark.svg",
        "assets/sea-tokenizer-thai-reachability-index.svg", "assets/sea-tokenizer-thai-reachability-index-dark.svg",
        "assets/sea-tokenizer-cross-script-audit.svg", "assets/sea-tokenizer-cross-script-audit-dark.svg",
        "assets/fonts/OFL-ATTRIBUTION.txt",
        "assets/fonts/instrument-serif-latin-400.woff2",
        "assets/fonts/instrument-serif-latin-400-italic.woff2",
        "assets/fonts/geist-latin.woff2", "assets/fonts/geist-mono-latin.woff2",
        "assets/fonts/noto-sans-thai-looped.woff2",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/index.html",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/index.html",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/index.html",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/index.html",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/index.html",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/index.html",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/index.html",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/index.html",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/index.html",
        "posts/2026-12-16-pm-blind-spot-weight-forensics/index.html",
        "posts/2026-12-16-pm-blind-spot-weight-forensics-th/index.html",
        "posts/2026-12-16-pm-blind-spot-weight-forensics-zh/index.html",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.html",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/index.html",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/index.html",
        "posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.html",
        "posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.html",
        "posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/index.html",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.html",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.html",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/index.html",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.html",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/index.html",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/index.html",
    ];
    for rel in required {
        assert!(root.join(rel).is_file(), "Missing artifact: {rel}");
    }
    let manifest = read_utf8(&root.join("MANIFEST.sha256"))?;
    let manifest_lines: Vec<&str> = manifest.lines().collect();
    assert_eq!(manifest_lines.len(), 152, "MANIFEST.sha256 must seal exactly 152 artifacts");
    for line in &manifest_lines {
        let (digest, rel_path) = line.split_once("  ").ok_or("Malformed MANIFEST.sha256 line")?;
        assert!(digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()), "Bad digest in MANIFEST: {line}");
        assert!(root.join(rel_path).is_file(), "MANIFEST.sha256 references missing file: {rel_path}");
    }
    let readme = read_utf8(&root.join("README.md"))?;
    assert!(
        readme.contains(&format!("sealing all {} served artifacts", manifest_lines.len())),
        "README.md artifact count must match MANIFEST.sha256"
    );

    let wasm_raw = fs::read(root.join("assets/wasm/rehoboam_ring.wasm"))?;
    assert_eq!(&wasm_raw[..8], b"\0asm\x01\x00\x00\x00", "Invalid WASM header");
    assert!(wasm_raw.len() < 24_000, "WASM kernel unexpectedly large: {}B", wasm_raw.len());

    let png_raw = fs::read(root.join("assets/og-card.png"))?;
    assert!(png_raw.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(&png_raw[12..16], b"IHDR");
    let w = u32::from_be_bytes([png_raw[16], png_raw[17], png_raw[18], png_raw[19]]);
    let h = u32::from_be_bytes([png_raw[20], png_raw[21], png_raw[22], png_raw[23]]);
    assert_eq!((w, h), (1200, 630));

    for rel_webp in [
        "assets/brand/logo-light.webp",
        "assets/brand/logo-dark.webp",
        "assets/horizons/horizon-01-horse.webp",
        "assets/horizons/horizon-02-bison.webp",
        "assets/horizons/horizon-03-eagle.webp",
        "assets/horizons/horizon-04-fly.webp",
    ] {
        let wraw = fs::read(root.join(rel_webp))?;
        assert!(wraw.len() > 4096 && &wraw[..4] == b"RIFF" && &wraw[8..12] == b"WEBP", "Invalid WebP: {rel_webp}");
    }

    for (rel_png, exp_w, exp_h) in [
        ("assets/brand/favicon-64.png", 64u32, 64u32),
        ("assets/brand/apple-touch-icon.png", 180u32, 180u32),
        ("assets/brand/logo-mark-512.png", 512u32, 512u32),
    ] {
        let braw = fs::read(root.join(rel_png))?;
        assert!(braw.starts_with(b"\x89PNG\r\n\x1a\n") && &braw[12..16] == b"IHDR", "Invalid PNG: {rel_png}");
        let bw = u32::from_be_bytes([braw[16], braw[17], braw[18], braw[19]]);
        let bh = u32::from_be_bytes([braw[20], braw[21], braw[22], braw[23]]);
        assert_eq!((bw, bh), (exp_w, exp_h), "Unexpected PNG size in {rel_png}");
    }

    for entry_res in fs::read_dir(root.join("assets/fonts"))? {
        let p = entry_res?.path();
        if p.extension().and_then(|s| s.to_str()) == Some("woff2") {
            let raw = fs::read(&p)?;
            assert_eq!(&raw[..4], b"wOF2", "Invalid woff2 magic in {}", p.display());
        }
    }

    let headers = read_utf8(&root.join("_headers"))?;
    assert!(headers.contains("'wasm-unsafe-eval'"));
    assert!(!headers.contains("'unsafe-inline'"), "Strict CSP must forbid 'unsafe-inline'");
    assert!(headers.contains("X-Frame-Options: DENY"));
    assert!(headers.contains("Strict-Transport-Security: max-age=63072000; includeSubDomains; preload"));
    assert!(headers.contains("Cache-Control: public, max-age=31536000, immutable"));
    assert!(headers.contains("/assets/brand/*"));
    assert!(headers.contains("/llms.txt"));
    assert!(headers.contains("/llms-full.txt"));
    assert!(headers.contains("/downloads/audit/*.pdf"));
    assert!(headers.contains("Cache-Control: public, max-age=86400"));
    assert!(headers.contains("/*.md"));
    assert!(headers.contains("Content-Type: text/markdown; charset=utf-8"));

    let redirects = read_utf8(&root.join("_redirects"))?;
    assert!(redirects.contains("https://www.nohumanlab.com/* https://nohumanlab.com/:splat 301"));
    assert!(redirects.contains("/mirror https://mirror.nohumanlab.com/ 301"));
    assert!(redirects.contains("/nhm-mirror https://mirror.nohumanlab.com/ 301"));

    let css = read_utf8(&root.join("style.css"))?;
    assert!(css.contains("font-family: \"Instrument Serif\""));
    assert!(css.contains("font-family: \"Noto Sans Thai Looped\""));
    assert!(css.contains(":focus-visible"));
    assert!(css.contains(".inversion-twin-grid"));
    assert!(css.contains("@media print"));
    assert!(css.contains("mix-blend-mode: multiply !important"));
    assert!(css.contains("scroll-margin-top: 5rem"));
    assert!(
        css.contains("article.prose figure.diagram:not(.chronicle-plate) img")
            && !css.contains("article.prose figure.diagram img {"),
        "Chronicle lazy-loaded .hz-plate-frame images must not be overridden with height: auto"
    );

    let feed = read_utf8(&root.join("feed.xml"))?;
    assert!(feed.contains("https://nohumanlab.com/chronicle/"));
    assert!(feed.contains("<author><name>NoHuman Lab</name>"));

    let manifest = read_utf8(&root.join("MANIFEST.sha256"))?;
    assert!(!manifest.contains("og-card-master.png"));
    let mut manifest_count = 0usize;
    for line in manifest.lines() {
        let (hex_digest, rel_path) = line
            .split_once("  ")
            .ok_or("Invalid MANIFEST.sha256 line format")?;
        assert_eq!(hex_digest.len(), 64);
        let raw_bytes = fs::read(root.join(rel_path))?;
        let actual = nhl_site_gen::sha256_manifest::sha256_hex(&raw_bytes);
        assert_eq!(hex_digest, actual, "SHA-256 mismatch for {rel_path}");
        manifest_count += 1;
    }
    assert!(manifest_count >= 25, "Unexpectedly few entries in MANIFEST.sha256: {manifest_count}");
    assert!(!css.contains("backdrop-filter:"));
    for line in css.lines() {
        if let Some(rest) = line.trim().strip_prefix("font-size:") {
            let val = rest.trim().trim_end_matches(';').trim();
            if let Some(num_s) = val.strip_suffix("rem") {
                if let Ok(rem) = num_s.trim().parse::<f64>() {
                    assert!(rem >= 0.8125, "Font size {rem}rem (<13px) in style.css");
                }
            }
        }
    }

    // Verify every emitted SVG is strictly well-formed XML (zero raw '<' inside text nodes,
    // zero illegal '--' inside XML comments per XML 1.0 §2.5).
    let mut svg_files = vec![root.join("favicon.svg")];
    collect_files_by_ext(&root.join("assets"), "svg", &mut svg_files)?;
    assert!(svg_files.len() >= 14, "Expected >=14 SVG assets, got {}", svg_files.len());
    for sf in &svg_files {
        let raw = read_utf8(sf)?;
        assert!(raw.contains("<svg ") && raw.trim_end().ends_with("</svg>"), "Malformed SVG envelope: {}", sf.display());
        let mut c_rest = raw.as_str();
        while let Some(cpos) = c_rest.find("<!--") {
            let after_open = &c_rest[cpos + 4..];
            let cend = after_open.find("-->").ok_or("Unclosed XML comment in SVG")?;
            let comment_body = &after_open[..cend];
            assert!(
                !comment_body.contains("--"),
                "Illegal '--' inside XML comment breaks browser SVG parser in {}: {comment_body}",
                sf.display()
            );
            c_rest = &after_open[cend + 3..];
        }
        let mut rest = raw.as_str();
        while let Some(pos) = rest.find("<text ") {
            let after_tag = &rest[pos..];
            let gt = after_tag.find('>').ok_or("Unclosed <text> tag in SVG")?;
            let body_start = &after_tag[gt + 1..];
            let close = body_start.find("</text>").ok_or("Missing </text> in SVG")?;
            let text_body = &body_start[..close];
            assert!(
                !text_body.contains('<'),
                "Unescaped '<' inside SVG <text> breaks browser XML parser in {}: {text_body}",
                sf.display()
            );
            rest = &body_start[close + 7..];
        }
    }
    Ok(())
}

#[test]
fn test_02_internal_links_hreflang_zero_inline_and_toc() -> TestResult {
    let root = ensure_built()?;
    let mut html_files = Vec::new();
    collect_files_by_ext(&root, "html", &mut html_files)?;
    assert_eq!(html_files.len(), nhl_site_gen::ssot::SITE_ROUTES.len() + 1);

    for f in &html_files {
        let txt = read_utf8(f)?;
        let is_404 = f.file_name().and_then(|s| s.to_str()) == Some("404.html");
        assert!(txt.contains("https://nohumanlab.com/assets/og-card.png"));
        assert!(txt.contains("property=\"og:image:alt\""));
        assert!(txt.contains("name=\"theme-color\" content=\"#ffffff\""));
        assert!(txt.contains("property=\"og:locale\""));
        assert!(txt.contains("data-theme=\"light\""));
        assert!(txt.contains("id=\"theme-toggle\" class=\"pill-btn\" type=\"button\" aria-pressed=\"false\""));
        assert!(txt.contains("class=\"brand-logo-svg\""), "Missing V-Prism SVG mark in {}", f.display());
        assert!(txt.contains("viewBox=\"0 0 200 200\""), "Missing V-Prism viewBox in {}", f.display());
        assert!(txt.contains("/assets/brand/apple-touch-icon.png"), "Missing apple-touch-icon in {}", f.display());
        if is_404 {
            assert!(
                txt.contains("<meta name=\"robots\" content=\"noindex, follow\"/>"),
                "404.html must include robots noindex"
            );
            assert!(txt.contains("ไม่พบหน้าเว็บ"), "404.html must include Thai notice");
            assert!(txt.contains("返回中文首页"), "404.html must include Simplified Chinese notice");
            assert!(!txt.contains("rel=\"canonical\""), "404.html must not emit canonical");
            assert!(!txt.contains("hreflang="), "404.html must not emit non-reciprocal hreflang");
            assert!(!txt.contains("application/ld+json"), "404.html must not emit JSON-LD");
        } else {
            assert!(txt.contains("rel=\"canonical\""), "Missing canonical in {}", f.display());
            assert!(txt.contains("hreflang=\"en\""), "Missing hreflang=en in {}", f.display());
            assert!(txt.contains("hreflang=\"th\""), "Missing hreflang=th in {}", f.display());
            assert!(txt.contains("hreflang=\"zh-Hans\""), "Missing hreflang=zh-Hans in {}", f.display());
            assert!(txt.contains("hreflang=\"x-default\""), "Missing hreflang=x-default in {}", f.display());
            assert!(
                txt.contains("<script type=\"application/ld+json\">"),
                "Missing JSON-LD structured data in {}",
                f.display()
            );
        }
        assert!(txt.contains("class=\"skip-link\""), "Missing skip-link in {}", f.display());
        assert!(!txt.contains("<script>"), "Inline <script> violates Strict CSP in {}", f.display());
        assert!(!txt.contains(" style=\""), "Inline style= violates Strict CSP in {}", f.display());
        let mut img_rest = txt.as_str();
        while let Some(pos) = img_rest.find("<img ") {
            let after = &img_rest[pos..];
            if let Some(end) = after.find('>') {
                let tag = &after[..=end];
                assert!(
                    tag.contains("width=\"") && tag.contains("height=\""),
                    "Zero-CLS violation: <img> missing explicit width/height in {}: {tag}",
                    f.display()
                );
                img_rest = &after[end + 1..];
            } else {
                break;
            }
        }
        assert!(!txt.contains("Trust Math, Not Humans"), "Retired tagline in {}", f.display());
        let rel_posix = f
            .strip_prefix(&root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        let is_posts_index = rel_posix == "posts/index.html"
            || rel_posix == "th/posts/index.html"
            || rel_posix == "zh/posts/index.html";
        let is_post_detail = rel_posix.starts_with("posts/") && !is_posts_index;
        let is_article = is_post_detail || f.components().any(|c| c.as_os_str() == "chronicle");
        if is_posts_index {
            assert!(
                txt.contains("\"@type\":\"CollectionPage\""),
                "Missing CollectionPage JSON-LD in {rel_posix}"
            );
            assert!(
                txt.contains("\"@type\":\"ItemList\""),
                "Missing ItemList JSON-LD in {rel_posix}"
            );
            assert!(
                txt.contains("class=\"dossier-catalog-grid\""),
                "Missing dossier catalog grid in {rel_posix}"
            );
        }
        if is_article {
            assert!(
                txt.contains("property=\"og:type\" content=\"article\""),
                "Missing og:type=article in {}",
                f.display()
            );
            assert!(txt.contains("\"@type\":\"TechArticle\""), "Missing TechArticle JSON-LD in {}", f.display());
        }
        if is_post_detail {
            assert!(txt.contains("class=\"toc-rail\""));
            assert!(txt.contains("class=\"table-scroll-hint\""));
            assert!(txt.contains("class=\"chronicle-actions\""));
            if rel_posix.contains("bounded-rsi-h100-to-h200-trap") {
                assert!(txt.contains("rsi-4pillar-architecture.svg\" width=\"820\" height=\"284\""));
                assert!(txt.contains("h100-vs-h200-inversion.svg\" width=\"820\" height=\"292\""));
            } else if rel_posix.contains("hopper-sm90-nvfp4-moe-1pfs") {
                assert!(txt.contains("nvfp4-sm90-pareto.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("nvfp4-sm90-roofline.svg\" width=\"820\" height=\"330\""));
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            } else if rel_posix.contains("lean4-trust-zero-7-stage-verifier") {
                assert!(txt.contains("lean4-7stage-pipeline.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("lean4-redteam-latency.svg\" width=\"820\" height=\"330\""));
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            } else if rel_posix.contains("rtx5090-sm120-sub7ms-qwen4-35b") {
                assert!(txt.contains("rtx5090-sm120-sub7ms-pipeline.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("rtx5090-sm120-cupti-roadmap.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            } else if rel_posix.contains("pm-blind-spot-weight-forensics") {
                assert!(txt.contains("wf-pm-split-mechanism.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("wf-cross-script-audit.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            } else if rel_posix.contains("cs-eureka-anti-false-discovery-repurposing") {
                assert!(txt.contains("eureka-5gate-null-contraction.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("eureka-track2-calibration-leads.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            } else if rel_posix.contains("typhoon21-thai-ai-verification-and-asr") {
                assert!(txt.contains("thai-ai-typhoon-tokenizer-contrast.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("thai-asr-visai-parity-eval.svg\" width=\"820\" height=\"340\""));
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            } else if rel_posix.contains("sea-thai-llm-tokenizer-index-2026") {
                for svg_ref in [
                    "class=\"svg-light\" src=\"/assets/sea-tokenizer-thai-reachability-index.svg\" width=\"820\" height=\"360\"",
                    "class=\"svg-dark\" src=\"/assets/sea-tokenizer-thai-reachability-index-dark.svg\" width=\"820\" height=\"360\"",
                    "class=\"svg-light\" src=\"/assets/sea-tokenizer-cross-script-audit.svg\" width=\"820\" height=\"360\"",
                    "class=\"svg-dark\" src=\"/assets/sea-tokenizer-cross-script-audit-dark.svg\" width=\"820\" height=\"360\"",
                ] {
                    assert!(txt.contains(svg_ref), "Missing SVG parity ref {svg_ref} in {rel_posix}");
                }
                assert!(txt.contains("<blockquote class=\"chronicle-quote\">"));
            }
        }
        for key in ["href=\"/", "src=\"/", "data-wasm-src=\"/"] {
            let mut rest = txt.as_str();
            while let Some(pos) = rest.find(key) {
                let after = &rest[pos + key.len() - 1..];
                if let Some(end_q) = after.find('"') {
                    let ref_val = &after[..end_q];
                    if !ref_val.starts_with("//") {
                        let base_ref = ref_val.split('#').next().unwrap_or("");
                        let rel = base_ref.trim_start_matches('/');
                        let mut target = root.join(rel);
                        if base_ref.ends_with('/') || rel.is_empty() {
                            target = target.join("index.html");
                        }
                        assert!(target.is_file(), "Broken internal ref {ref_val} in {}", f.display());
                    }
                    rest = &after[end_q + 1..];
                } else {
                    break;
                }
            }
        }
    }
    Ok(())
}

const FORBIDDEN_INTERNAL_DIGESTS: [&str; 4] = [
    "487d323cfaa79df6d3b3995de89cedc35d1144b6ff65556fd33d4dc99c7c65d0",
    "30e1128c56c7099e01f96594f5ec9c61a9968366dd19fddb5292cb3c96982511",
    "dd6d3e1f2adb0ea21705a036f6abcf9f70549256a83a1e6a6d6dfe983c133c84",
    "03a8f0dd8edb33781a836ac497800b5f9c5c47c2ddbfd0f89581140589725a85",
];

/// Detects RFC 6598 CGNAT / Tailscale IPv4 ranges (first octet 100, second octet 64..=127)
/// without embedding any concrete private subnet literals in public test source.
fn contains_cgnat_ipv4(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut start = 0usize;
    while let Some(rel) = s[start..].find("100.") {
        let idx = start + rel;
        let boundary_ok = idx == 0 || !bytes[idx - 1].is_ascii_digit();
        if boundary_ok {
            let after_first = &s[idx + 4..];
            if let Some(dot2) = after_first.find('.') {
                let oct2 = &after_first[..dot2];
                if (2..=3).contains(&oct2.len()) && oct2.bytes().all(|b| b.is_ascii_digit()) {
                    if let Ok(v2) = oct2.parse::<u8>() {
                        if (64..=127).contains(&v2) {
                            let after_second = &after_first[dot2 + 1..];
                            if let Some(dot3) = after_second.find('.') {
                                let oct3 = &after_second[..dot3];
                                if (1..=3).contains(&oct3.len())
                                    && oct3.bytes().all(|b| b.is_ascii_digit())
                                    && oct3.parse::<u8>().is_ok()
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
        start = idx + 4;
    }
    false
}

/// Checks lowercased ASCII identifier tokens against irreversible SHA-256 digests so public tests
/// fail closed on internal markers without storing plaintext codenames in source control.
fn contains_forbidden_digest(text: &str, digests: &[&str]) -> bool {
    let mut tok = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            tok.push(ch.to_ascii_lowercase());
        } else if !tok.is_empty() {
            let h = nhl_site_gen::sha256_manifest::sha256_hex(tok.as_bytes());
            if digests.iter().any(|d| *d == h) {
                return true;
            }
            tok.clear();
        }
    }
    if !tok.is_empty() {
        let h = nhl_site_gen::sha256_manifest::sha256_hex(tok.as_bytes());
        if digests.iter().any(|d| *d == h) {
            return true;
        }
    }
    false
}

const MAX_OPSEC_WALK_DEPTH: usize = 16;
const MAX_OPSEC_WALK_FILES: usize = 4096;

/// Bounded fail-closed OPSEC tree scanner for forbidden legacy domains, private CGNAT IPs, and BiDi chars.
fn scan_opsec_tree(root: &Path, max_depth: usize, max_files: usize) -> Result<usize, Box<dyn Error>> {
    let legacy_domain = ["nohumanlab", "github", "io"].join(".");
    let bidi = [
        '\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}', '\u{202E}', '\u{2066}', '\u{2067}',
        '\u{2068}', '\u{2069}', '\u{200B}', '\u{200C}', '\u{200D}', '\u{200E}', '\u{200F}',
        '\u{FEFF}',
    ];
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    let mut scanned_files = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        if depth > max_depth {
            return Err(format!("OPSEC walk exceeded max depth {max_depth} at {}", dir.display()).into());
        }
        for entry_res in fs::read_dir(&dir)? {
            let entry = entry_res?;
            let p = entry.path();
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "__pycache__") {
                continue;
            }
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(e) if e.kind() == io::ErrorKind::NotFound && is_atomic_temp_name(name) => continue,
                Err(e) => return Err(e.into()),
            };
            if ft.is_symlink() {
                return Err(format!("Unexpected symlink during OPSEC walk: {}", p.display()).into());
            }
            if ft.is_dir() {
                if depth + 1 > max_depth {
                    return Err(format!("OPSEC walk exceeded max depth {max_depth} at {}", p.display()).into());
                }
                stack.push((p, depth + 1));
                continue;
            }
            let raw = match fs::read(&p) {
                Ok(bytes) => bytes,
                Err(e) if e.kind() == io::ErrorKind::NotFound && is_atomic_temp_name(name) => continue,
                Err(e) => return Err(e.into()),
            };
            scanned_files += 1;
            if scanned_files > max_files {
                return Err(format!("OPSEC walk exceeded max files {max_files}").into());
            }
            let lower_ascii = String::from_utf8_lossy(&raw).to_ascii_lowercase();
            if name != "README.md" && lower_ascii.contains(&legacy_domain) {
                return Err(format!("Forbidden legacy domain in {}", p.display()).into());
            }
            if contains_cgnat_ipv4(&lower_ascii) {
                return Err(format!("Private RFC 6598 CGNAT IP in {}", p.display()).into());
            }
            if let Ok(txt) = std::str::from_utf8(&raw) {
                for ch in bidi {
                    if txt.contains(ch) {
                        return Err(format!("BiDi Trojan char in {}", p.display()).into());
                    }
                }
            }
        }
    }
    Ok(scanned_files)
}

#[test]
fn test_03_zero_private_ip_zero_legacy_tokens_zero_bidi() -> TestResult {
    // Synchronize on BUILD_ONCE so parallel tests running `build_all` cannot
    // create/rename atomic `.tmp.<pid>.<seq>` files while we walk `root`.
    let root = ensure_built()?;
    assert!(BUILD_ONCE.get().is_some(), "BUILD_ONCE must be initialized before OPSEC tree walk");
    let scanned = scan_opsec_tree(&root, MAX_OPSEC_WALK_DEPTH, MAX_OPSEC_WALK_FILES)?;
    assert!(scanned >= 152, "Expected >=152 scanned repo files, got {scanned}");
    let synthetic_cgnat_low = format!("http://{}.{}.0.1:8080", 100, 64);
    let synthetic_cgnat_high = format!("{}.{}.255.9", 100, 127);
    let synthetic_outside = format!("{}.{}.1.1", 100, 63);
    assert!(contains_cgnat_ipv4(&synthetic_cgnat_low));
    assert!(contains_cgnat_ipv4(&synthetic_cgnat_high));
    assert!(!contains_cgnat_ipv4(&synthetic_outside));
    assert!(!contains_cgnat_ipv4("100.0% · 1,009.9 TFLOP/s · 2100.64.0.1"));
    Ok(())
}

#[test]
fn test_04_wasm_sleep_engine_a11y_and_node_js_syntax() -> TestResult {
    let root = ensure_built()?;
    let en = read_utf8(&root.join("index.html"))?;
    let th = read_utf8(&root.join("th/index.html"))?;
    let zh = read_utf8(&root.join("zh/index.html"))?;
    for page in [&en, &th, &zh] {
        assert!(page.contains("class=\"hero-grid\""));
        assert!(page.contains("data-wasm-src=\"/assets/wasm/rehoboam_ring.wasm\""));
        assert!(page.contains("src=\"/assets/js/theme.js\""));
        assert!(page.contains("src=\"/assets/js/rehoboam.js\""));
        assert!(page.contains("class=\"inversion-twin-grid\""));
        assert!(page.contains("aria-pressed=\"true\""));
        assert!(page.contains("We do not predict the future. <strong>We author it.</strong>"));
        assert!(page.contains("data-horizons-console"));
        assert!(page.contains("id=\"hz-story-bar\""));
        assert!(page.contains("id=\"hz-hud-canvas\""));
        assert!(page.contains("data-hz-autoplay"));
        assert!(page.contains("data-hz-tab=\"4\""));
        assert!(page.contains("viewport-fit=cover"));
        assert!(page.contains("aria-live=\"off\""));
        assert!(page.contains("class=\"hz-unwritten-dot\""));
        assert!(page.contains(nhl_site_gen::ssot::BENCH_REPO_URL));
        assert!(page.contains("&lt;=1.25%"));
        assert!(!page.contains("&lt;=1.0%"));
        assert!(page.contains("class=\"audit-receipt\""));
        assert!(page.contains("cuobjdump --dump-resource-usage"));
        assert!(page.contains("class=\"epigraph-next "));
        assert!(page.contains("PLATE V // UNBUILT"));
        assert!(!contains_forbidden_digest(page, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!page.contains("Trust Math, Not Humans"));
        assert!(!page.contains("99% of the business world"));
    }

    let chr_en = read_utf8(&root.join("chronicle/index.html"))?;
    let chr_th = read_utf8(&root.join("th/chronicle/index.html"))?;
    let chr_zh = read_utf8(&root.join("zh/chronicle/index.html"))?;
    let sec_en = read_utf8(&root.join("security/index.html"))?;
    let sec_th = read_utf8(&root.join("th/security/index.html"))?;
    let sec_zh = read_utf8(&root.join("zh/security/index.html"))?;
    assert!(sec_en.contains("Inspect SHA-256 Manifest"));
    assert!(sec_th.contains("เปิดตรวจไฟล์ MANIFEST.sha256"));
    assert!(sec_zh.contains("检查 MANIFEST.sha256 校验清单"));
    assert!(chr_en.contains("instrument-serif-latin-400.woff2"));
    assert!(!chr_th.contains("instrument-serif-latin-400.woff2"));
    assert!(!chr_zh.contains("instrument-serif-latin-400.woff2"));
    assert!(!sec_th.contains("instrument-serif-latin-400.woff2"));
    assert!(!sec_zh.contains("instrument-serif-latin-400.woff2"));
    for cpage in [&chr_en, &chr_th, &chr_zh] {
        assert!(cpage.contains("VERIFIED TODAY"));
        assert!(cpage.contains("ACTIVE LAB R&amp;D"));
        assert!(cpage.contains("NORMATIVE COVENANT"));
        assert!(cpage.contains("class=\"diagram vprism-topology-card\""));
        assert!(!cpage.contains("data:image/png;base64"));
        assert!(!cpage.contains("<mask"));
        assert!(!contains_forbidden_digest(cpage, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!cpage.contains(".db"));
        assert!(!cpage.contains(".sqlite"));
    }
    assert!(!sec_en.contains("vprism-topology-card"));
    assert!(!sec_th.contains("vprism-topology-card"));
    assert!(!sec_zh.contains("vprism-topology-card"));
    let synthetic_digest = nhl_site_gen::sha256_manifest::sha256_hex(b"synthetic_probe_token");
    assert!(contains_forbidden_digest("prefix synthetic_probe_token suffix", &[synthetic_digest.as_str()]));
    assert!(!contains_forbidden_digest("clean public narrative text", &[synthetic_digest.as_str()]));

    let theme_js = read_utf8(&root.join("assets/js/theme.js"))?;
    assert!(theme_js.contains("prefers-color-scheme: dark"));
    assert!(theme_js.contains("syncThemeAria"));
    assert!(theme_js.contains("Math.max(0, Math.min(1,"));

    let rehoboam_js = read_utf8(&root.join("assets/js/rehoboam.js"))?;
    assert!(rehoboam_js.contains("bakeSmokeAtlas"));
    assert!(rehoboam_js.contains("drawVernierArc"));
    assert!(!rehoboam_js.contains("drawWarpedTri"));
    assert!(!rehoboam_js.contains("sctx.filter"));

    let mut node_paths = vec![
        PathBuf::from("/usr/bin/node"),
        PathBuf::from("/usr/local/bin/node"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        node_paths.push(Path::new(&home).join(".local").join("bin").join("node"));
    }
    let node_bin = node_paths
        .into_iter()
        .find(|p| p.is_file())
        .or_else(|| {
            Command::new("node")
                .arg("--version")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|_| PathBuf::from("node"))
        });
    if let Some(node) = node_bin {
        for rel_js in ["assets/js/theme.js", "assets/js/audit-ui.js", "assets/js/rehoboam.js"] {
            let js_path = root.join(rel_js);
            let out = Command::new(&node).arg("--check").arg(&js_path).output()?;
            assert!(
                out.status.success(),
                "JS syntax error in {rel_js}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let mut html_files = Vec::new();
        collect_files_by_ext(&root, "html", &mut html_files)?;
        for hf in html_files {
            if hf.file_name().and_then(|s| s.to_str()) == Some("404.html") {
                continue;
            }
            let htxt = read_utf8(&hf)?;
            let marker = "<script type=\"application/ld+json\">";
            let start = htxt.find(marker).ok_or("Missing JSON-LD start")? + marker.len();
            let end = htxt[start..].find("</script>").ok_or("Missing JSON-LD end")? + start;
            let raw_json = &htxt[start..end];
            let jout = Command::new(&node)
                .arg("-e")
                .arg("JSON.parse(process.argv[1]);")
                .arg(raw_json)
                .output()?;
            assert!(
                jout.status.success(),
                "Invalid JSON-LD in {}: {}",
                hf.display(),
                String::from_utf8_lossy(&jout.stderr)
            );
        }
    }
    Ok(())
}

#[test]
fn test_05_opsec_walk_syncs_with_ensure_built_and_enforces_bounds_and_temp_race() -> TestResult {
    struct TempDirGuard(PathBuf);
    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // (a) Parallel `ensure_built()` synchronization proof across threads.
    let expected_root = repo_root();
    std::thread::scope(|s| -> TestResult {
        let handles: Vec<_> = (0..4)
            .map(|_| s.spawn(|| ensure_built().map_err(|e| e.to_string())))
            .collect();
        for h in handles {
            let got = h.join().map_err(|_| "ensure_built thread panicked")??;
            assert_eq!(got, expected_root);
        }
        Ok(())
    })?;
    assert!(BUILD_ONCE.get().is_some());

    // Isolated temp directory for concurrent write/scan race & bound checks.
    let tmp_dir = std::env::temp_dir().join(format!("nhl_site_opsec_race_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir)?;
    let _guard = TempDirGuard(tmp_dir.clone());

    // (b) Concurrent `write_utf8` + `scan_opsec_tree` stress without ENOENT failures.
    write_utf8(&tmp_dir.join("index.html"), "<html>clean</html>")?;
    std::thread::scope(|s| -> TestResult {
        let writer = s.spawn(|| -> Result<(), String> {
            for i in 0..80 {
                write_utf8(&tmp_dir.join("index.html"), &format!("<html>clean-{i}</html>"))
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        });
        let reader = s.spawn(|| -> Result<(), String> {
            for _ in 0..25 {
                let n = scan_opsec_tree(&tmp_dir, MAX_OPSEC_WALK_DEPTH, MAX_OPSEC_WALK_FILES)
                    .map_err(|e| e.to_string())?;
                if n < 1 {
                    return Err("Expected >=1 scanned file during concurrent write_utf8".to_string());
                }
            }
            Ok(())
        });
        writer.join().map_err(|_| "writer thread panicked")??;
        reader.join().map_err(|_| "reader thread panicked")??;
        Ok(())
    })?;

    // (c) Atomic temp pattern & persisting temp-file fail-closed checks.
    let sample_pid = NonZeroU32::new(12345).ok_or("invalid non-zero pid")?;
    let sample_tmp = atomic_temp_file_name("index.html", sample_pid, 0)
        .ok_or("valid base must build atomic temp name")?;
    assert!(is_atomic_temp_name(&sample_tmp));
    assert!(!is_atomic_temp_name("index.html"));
    assert!(!is_atomic_temp_name(".nojekyll"));
    assert!(!is_atomic_temp_name("foo.tmp"));
    assert!(!is_atomic_temp_name(".index.html.tmp.1.2.tmp.12345.0"));
    let stale_pid = NonZeroU32::new(99).ok_or("invalid stale pid")?;
    let stale_name = atomic_temp_file_name("stale", stale_pid, 0)
        .ok_or("valid stale base must build atomic temp name")?;
    let stale_tmp = tmp_dir.join(stale_name);
    fs::write(&stale_tmp, format!("http://{}.{}.0.1", 100, 64))?;
    assert!(
        scan_opsec_tree(&tmp_dir, MAX_OPSEC_WALK_DEPTH, MAX_OPSEC_WALK_FILES).is_err(),
        "Persisting atomic temp file with CGNAT IP must still fail closed"
    );
    fs::remove_file(&stale_tmp)?;

    // (d) Depth and file-count bound enforcement.
    let nested = tmp_dir.join("a").join("b");
    fs::create_dir_all(&nested)?;
    fs::write(nested.join("deep.txt"), "clean nested file")?;
    assert!(scan_opsec_tree(&tmp_dir, 1, MAX_OPSEC_WALK_FILES).is_err());
    assert!(scan_opsec_tree(&tmp_dir, MAX_OPSEC_WALK_DEPTH, 1).is_err());
    let total = scan_opsec_tree(&tmp_dir, MAX_OPSEC_WALK_DEPTH, MAX_OPSEC_WALK_FILES)?;
    assert!(total >= 2);
    Ok(())
}
