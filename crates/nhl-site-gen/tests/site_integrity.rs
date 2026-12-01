// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Enterprise site integrity, Strict CSP, A11y, WASM header, WOFF2/PNG binary, OPSEC, and JS syntax tests.

#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use nhl_site_gen::{build_all, collect_files_by_ext, read_utf8, repo_root};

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
        ".nojekyll",
        "404.html",
        "CNAME",
        "MANIFEST.sha256",
        "_headers",
        "_redirects",
        "robots.txt",
        "sitemap.xml",
        "feed.xml",
        "favicon.svg",
        "style.css",
        "index.html",
        "th/index.html",
        "chronicle/index.html",
        "th/chronicle/index.html",
        "security/index.html",
        "th/security/index.html",
        ".well-known/security.txt",
        "assets/og-card.svg",
        "assets/og-card.png",
        "assets/brand/logo-light.webp",
        "assets/brand/logo-dark.webp",
        "assets/brand/logo-mark-512.png",
        "assets/brand/favicon-64.png",
        "assets/brand/apple-touch-icon.png",
        "assets/js/theme.js",
        "assets/js/rehoboam.js",
        "assets/wasm/rehoboam_ring.wasm",
        "assets/horizons/horizon-01-horse.webp",
        "assets/horizons/horizon-02-bison.webp",
        "assets/horizons/horizon-03-eagle.webp",
        "assets/horizons/horizon-04-fly.webp",
        "assets/rsi-4pillar-architecture.svg",
        "assets/rsi-4pillar-architecture-dark.svg",
        "assets/h100-vs-h200-inversion.svg",
        "assets/h100-vs-h200-inversion-dark.svg",
        "assets/fonts/OFL-ATTRIBUTION.txt",
        "assets/fonts/instrument-serif-latin-400.woff2",
        "assets/fonts/instrument-serif-latin-400-italic.woff2",
        "assets/fonts/geist-latin.woff2",
        "assets/fonts/geist-mono-latin.woff2",
        "assets/fonts/noto-sans-thai-looped.woff2",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.html",
        "posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/index.html",
    ];
    for rel in required {
        assert!(root.join(rel).is_file(), "Missing artifact: {rel}");
    }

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
    Ok(())
}

#[test]
fn test_02_internal_links_hreflang_zero_inline_and_toc() -> TestResult {
    let root = ensure_built()?;
    let mut html_files = Vec::new();
    collect_files_by_ext(&root, "html", &mut html_files)?;
    assert_eq!(html_files.len(), 9);

    for f in &html_files {
        let txt = read_utf8(f)?;
        let is_404 = f.file_name().and_then(|s| s.to_str()) == Some("404.html");
        assert!(txt.contains("https://nohumanlab.com/assets/og-card.png"));
        assert!(txt.contains("property=\"og:image:alt\""));
        assert!(txt.contains("name=\"theme-color\" content=\"#ffffff\""));
        assert!(txt.contains("property=\"og:locale\""));
        assert!(txt.contains("data-theme=\"light\""));
        assert!(txt.contains("id=\"theme-toggle\" class=\"pill-btn\" type=\"button\" aria-pressed=\"false\""));
        assert!(txt.contains("/assets/brand/logo-light.webp"), "Missing light brand logo in {}", f.display());
        assert!(txt.contains("/assets/brand/logo-dark.webp"), "Missing dark brand logo in {}", f.display());
        assert!(txt.contains("/assets/brand/apple-touch-icon.png"), "Missing apple-touch-icon in {}", f.display());
        if is_404 {
            assert!(
                txt.contains("<meta name=\"robots\" content=\"noindex, follow\"/>"),
                "404.html must include robots noindex"
            );
            assert!(txt.contains("ไม่พบหน้าเว็บ"), "404.html must include Thai bilingual notice");
            assert!(!txt.contains("rel=\"canonical\""), "404.html must not emit canonical");
            assert!(!txt.contains("hreflang="), "404.html must not emit non-reciprocal hreflang");
            assert!(!txt.contains("application/ld+json"), "404.html must not emit JSON-LD");
        } else {
            assert!(txt.contains("rel=\"canonical\""), "Missing canonical in {}", f.display());
            assert!(txt.contains("hreflang=\"en\""), "Missing hreflang=en in {}", f.display());
            assert!(txt.contains("hreflang=\"th\""), "Missing hreflang=th in {}", f.display());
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
        let is_article = f.components().any(|c| c.as_os_str() == "posts" || c.as_os_str() == "chronicle");
        if is_article {
            assert!(
                txt.contains("property=\"og:type\" content=\"article\""),
                "Missing og:type=article in {}",
                f.display()
            );
            assert!(txt.contains("\"@type\":\"TechArticle\""), "Missing TechArticle JSON-LD in {}", f.display());
        }
        if f.components().any(|c| c.as_os_str() == "posts") {
            assert!(txt.contains("class=\"toc-rail\""));
            assert!(txt.contains("class=\"table-scroll-hint\""));
            assert!(txt.contains("class=\"chronicle-actions\""));
            assert!(txt.contains("rsi-4pillar-architecture.svg\" width=\"820\" height=\"284\""));
            assert!(txt.contains("h100-vs-h200-inversion.svg\" width=\"820\" height=\"292\""));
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

#[test]
fn test_03_zero_private_ip_zero_legacy_tokens_zero_bidi() -> TestResult {
    let root = repo_root();
    let legacy_domain = ["nohumanlab", "github", "io"].join(".");
    let mut stack = vec![root];
    let bidi = [
        '\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}', '\u{202E}', '\u{2066}', '\u{2067}',
        '\u{2068}', '\u{2069}', '\u{200B}', '\u{200C}', '\u{200D}', '\u{200E}', '\u{200F}',
        '\u{FEFF}',
    ];
    while let Some(dir) = stack.pop() {
        for entry_res in fs::read_dir(&dir)? {
            let p = entry_res?.path();
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(name, ".git" | "target" | "__pycache__") {
                continue;
            }
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let raw = fs::read(&p)?;
            let lower_ascii = String::from_utf8_lossy(&raw).to_ascii_lowercase();
            if name != "README.md" {
                assert!(
                    !lower_ascii.contains(&legacy_domain),
                    "Forbidden legacy domain in {}",
                    p.display()
                );
            }
            assert!(
                !contains_cgnat_ipv4(&lower_ascii),
                "Private RFC 6598 CGNAT IP in {}",
                p.display()
            );
            if let Ok(txt) = std::str::from_utf8(&raw) {
                for ch in bidi {
                    assert!(!txt.contains(ch), "BiDi Trojan char in {}", p.display());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn test_04_wasm_sleep_engine_a11y_and_node_js_syntax() -> TestResult {
    let root = ensure_built()?;
    let en = read_utf8(&root.join("index.html"))?;
    let th = read_utf8(&root.join("th/index.html"))?;
    for page in [&en, &th] {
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
        assert!(!page.contains("github.com/nohumanlab/hopper-nvfp4-moe-bench"));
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
    let sec_en = read_utf8(&root.join("security/index.html"))?;
    let sec_th = read_utf8(&root.join("th/security/index.html"))?;
    assert!(sec_en.contains("Inspect SHA-256 Manifest"));
    assert!(sec_th.contains("เปิดตรวจไฟล์ MANIFEST.sha256"));
    assert!(chr_en.contains("instrument-serif-latin-400.woff2"));
    assert!(!chr_th.contains("instrument-serif-latin-400.woff2"));
    assert!(!sec_th.contains("instrument-serif-latin-400.woff2"));
    for cpage in [&chr_en, &chr_th] {
        assert!(cpage.contains("VERIFIED TODAY"));
        assert!(cpage.contains("ACTIVE LAB R&amp;D"));
        assert!(cpage.contains("NORMATIVE COVENANT"));
        assert!(!contains_forbidden_digest(cpage, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!cpage.contains(".db"));
        assert!(!cpage.contains(".sqlite"));
    }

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
        for rel_js in ["assets/js/theme.js", "assets/js/rehoboam.js"] {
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
fn test_05_launch_copy_zero_okc_embargo_and_ssot_scopes() -> TestResult {
    let root = ensure_built()?;
    let mut html_files = Vec::new();
    collect_files_by_ext(&root, "html", &mut html_files)?;
    for hf in &html_files {
        let txt = read_utf8(hf)?;
        assert!(!txt.contains("OKC EMBARGO"), "Stale OKC EMBARGO tag in {}", hf.display());
        assert!(!txt.contains("รอเปิดหลังผล OKC"), "Stale TH OKC embargo tag in {}", hf.display());
        assert!(
            !txt.contains("Open Kernel Challenge"),
            "Stale competition embargo copy in {}",
            hf.display()
        );
        assert!(
            !txt.contains("Super Recursive Self-Improvement") && !txt.contains("Super RSI"),
            "Forbidden hype wording in {}",
            hf.display()
        );
        assert!(
            !contains_forbidden_digest(&txt, &FORBIDDEN_INTERNAL_DIGESTS),
            "Internal codename leaked into {}",
            hf.display()
        );
    }

    let en = read_utf8(&root.join("index.html"))?;
    let th = read_utf8(&root.join("th/index.html"))?;
    let expected_speed_attr = format!("data-count-target=\"{}\"", nhl_site_gen::ssot::BENCH_SPEEDUP_NUM);
    let expected_vram_attr = format!("data-count-target=\"{}\"", nhl_site_gen::ssot::BENCH_VRAM_CUT_ABS);
    let expected_lean_attr = format!("data-count-target=\"{}\"", nhl_site_gen::ssot::BENCH_LEAN_PROVED_PCT);
    for (lang, page) in [("en", &en), ("th", &th)] {
        for token in [
            "Bounded Recursive Self-Improvement",
            nhl_site_gen::ssot::BENCH_SM90_TAG,
            nhl_site_gen::ssot::BENCH_VRAM_TAG,
            nhl_site_gen::ssot::BENCH_H200_PROOF,
            nhl_site_gen::ssot::BENCH_UPSTREAM_TAG,
            nhl_site_gen::ssot::BENCH_SCOPE_MOE,
            nhl_site_gen::ssot::BENCH_SCOPE_VRAM_M,
            nhl_site_gen::ssot::BENCH_VRAM_CUT_PCT,
            nhl_site_gen::ssot::BENCH_MOE_LAT_CUT_PCT,
            nhl_site_gen::ssot::BENCH_SPEC_GAIN_PCT,
            nhl_site_gen::ssot::RSI_GEN0_PERF,
            nhl_site_gen::ssot::RSI_GEN1_GATE,
            nhl_site_gen::ssot::RSI_GEN2_PERF,
            nhl_site_gen::ssot::RSI_GEN3_PERF,
            nhl_site_gen::ssot::RSI_GEN4_PERF,
            expected_speed_attr.as_str(),
            expected_vram_attr.as_str(),
            expected_lean_attr.as_str(),
        ] {
            assert!(
                page.contains(token),
                "Missing SSOT scope/counter/RSI token '{token}' on {lang} home page"
            );
        }
        if let Some(li_url) = nhl_site_gen::ssot::LINKEDIN_COMPANY_URL {
            assert!(
                page.contains(&format!("\"sameAs\":[\"{}\",\"{li_url}\"]", nhl_site_gen::ssot::GITHUB_ORG_URL)),
                "Missing LinkedIn URL in JSON-LD sameAs on {lang} home page"
            );
            assert!(
                page.contains(&format!("href=\"{li_url}\"")) && page.contains("LinkedIn ↗"),
                "Missing LinkedIn footer link on {lang} home page"
            );
        }
    }
    Ok(())
}

#[test]
fn test_06_adversarial_ssot_html_and_js_escaping() -> TestResult {
    let xss = "</script><img src=\"x\" onerror='alert(1)'>\\n\r\n\u{00A0}";
    let escaped_html = nhl_site_gen::ssot::html_text_with_nbsp(xss);
    assert!(!escaped_html.contains('<'), "Raw '<' leaked in html_text_with_nbsp: {escaped_html}");
    assert!(!escaped_html.contains('>'), "Raw '>' leaked in html_text_with_nbsp: {escaped_html}");
    assert!(!escaped_html.contains('"'), "Raw '\"' leaked in html_text_with_nbsp: {escaped_html}");
    assert!(escaped_html.contains("&nbsp;"), "Expected &nbsp; conversion for U+00A0");
    assert_eq!(nhl_site_gen::ssot::html_text_with_nbsp(""), "");

    let escaped_js = nhl_site_gen::ssot::js_escape_str(xss);
    assert!(!escaped_js.contains('<'), "Raw '<' leaked in js_escape_str: {escaped_js}");
    assert!(escaped_js.contains("\\u003c/script>"), "Expected </script> break-out neutralized");
    assert!(escaped_js.contains("\\\""), "Expected escaped double-quotes in js_escape_str");
    assert!(escaped_js.contains("\\\\"), "Expected escaped backslashes in js_escape_str");
    assert!(escaped_js.contains("\\r\\n"), "Expected escaped CRLF in js_escape_str");
    assert!(escaped_js.contains("\\u00A0"), "Expected escaped NBSP in js_escape_str");
    assert_eq!(nhl_site_gen::ssot::js_escape_str(""), "");

    let synthetic_cgnat_low = format!("http://{}.{}.0.1:8080", 100, 64);
    let synthetic_cgnat_high = format!("{}.{}.255.9", 100, 127);
    let synthetic_outside = format!("{}.{}.1.1", 100, 63);
    assert!(contains_cgnat_ipv4(&synthetic_cgnat_low));
    assert!(contains_cgnat_ipv4(&synthetic_cgnat_high));
    assert!(!contains_cgnat_ipv4(&synthetic_outside));
    assert!(!contains_cgnat_ipv4("100.0% · 1,009.9 TFLOP/s · 2100.64.0.1"));

    let canary_hash = nhl_site_gen::sha256_manifest::sha256_hex(b"canary-opsec-token");
    assert!(contains_forbidden_digest("hello CANARY-OPSEC-TOKEN world", &[canary_hash.as_str()]));
    assert!(!contains_forbidden_digest("clean public telemetry", &[canary_hash.as_str()]));
    Ok(())
}
