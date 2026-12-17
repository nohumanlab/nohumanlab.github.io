// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! SEO & AI Search (GEO) integrity suite: `/llms.txt`, `/llms-full.txt`, per-page Markdown mirrors,
//! unified Schema.org `@graph` JSON-LD, Thai semantic `<h1>`, SERP length budgets, bilingual
//! `sitemap.xml`/`feed.xml`, OPSEC hygiene, and progressive Horizons tab visibility.

#![forbid(unsafe_code)]

use std::error::Error;
use std::path::PathBuf;
use std::sync::OnceLock;

use nhl_site_gen::{build_all, collect_files_by_ext, read_utf8, repo_root};

type TestResult = Result<(), Box<dyn Error>>;

static BUILD_ONCE: OnceLock<Result<(), String>> = OnceLock::new();

const FORBIDDEN_INTERNAL_DIGESTS: [&str; 4] = [
    "487d323cfaa79df6d3b3995de89cedc35d1144b6ff65556fd33d4dc99c7c65d0",
    "30e1128c56c7099e01f96594f5ec9c61a9968366dd19fddb5292cb3c96982511",
    "dd6d3e1f2adb0ea21705a036f6abcf9f70549256a83a1e6a6d6dfe983c133c84",
    "03a8f0dd8edb33781a836ac497800b5f9c5c47c2ddbfd0f89581140589725a85",
];

fn ensure_built() -> Result<PathBuf, Box<dyn Error>> {
    let root = repo_root();
    let res = BUILD_ONCE.get_or_init(|| build_all(&root).map_err(|e| e.to_string()));
    if let Err(msg) = res {
        return Err(msg.clone().into());
    }
    Ok(root)
}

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
fn test_seo_geo_llms_markdown_schema_and_horizons_visibility() -> TestResult {
    let root = ensure_built()?;
    let legacy_domain = ["nohumanlab", "github", "io"].join(".");

    // 1. Validate /llms.txt, /llms-full.txt, and every per-page Markdown mirror + OPSEC guard.
    let llms = read_utf8(&root.join("llms.txt"))?;
    let llms_full = read_utf8(&root.join("llms-full.txt"))?;
    assert!(llms.starts_with("# NoHuman Lab\n"));
    assert!(llms.contains("https://nohumanlab.com/llms-full.txt"));
    assert!(llms_full.len() > 20_000, "llms-full.txt unexpectedly short: {}B", llms_full.len());

    let mut ai_docs: Vec<(String, String)> = vec![
        ("llms.txt".to_string(), llms),
        ("llms-full.txt".to_string(), llms_full),
    ];
    for r in &nhl_site_gen::ssot::SITE_ROUTES {
        let rel_md = r.md_path.trim_start_matches('/');
        let md_txt = read_utf8(&root.join(rel_md))?;
        assert!(md_txt.len() > 300, "Markdown mirror too short: {rel_md}");
        assert!(md_txt.contains(&format!("Canonical: https://nohumanlab.com{}", r.canonical_path)));
        ai_docs.push((rel_md.to_string(), md_txt));
    }
    for (name, txt) in &ai_docs {
        assert!(
            !contains_forbidden_digest(txt, &FORBIDDEN_INTERNAL_DIGESTS),
            "OPSEC codename leak in {name}"
        );
        assert!(
            !txt.to_ascii_lowercase().contains(&legacy_domain),
            "Legacy domain leak in {name}"
        );
        assert!(
            !txt.contains(".db") && !txt.contains(".sqlite"),
            "Internal DB extension leaked in {name}"
        );
    }

    // 2. Validate SERP title/description budgets, Markdown alternate links, rich JSON-LD @graph, and breadcrumbs.
    for r in &nhl_site_gen::ssot::SITE_ROUTES {
        let title_chars = r.title.chars().count();
        let desc_chars = r.description.chars().count();
        assert!(
            title_chars <= 75,
            "SERP title too long ({title_chars}c > 75c) for {}: {}",
            r.canonical_path,
            r.title
        );
        let desc_range = if r.lang.starts_with("zh") {
            65..=115
        } else {
            110..=165
        };
        assert!(
            desc_range.contains(&desc_chars),
            "Meta description out of {desc_range:?}c budget ({desc_chars}c) for {}: {}",
            r.canonical_path,
            r.description
        );

        let html_rel = if r.canonical_path == "/" {
            "index.html".to_string()
        } else {
            format!("{}index.html", r.canonical_path.trim_start_matches('/'))
        };
        let html = read_utf8(&root.join(&html_rel))?;
        assert!(
            html.contains(&format!(
                "<link rel=\"alternate\" type=\"text/markdown\" href=\"{}\"/>",
                r.md_path
            )),
            "Missing Markdown alternate link in {html_rel}"
        );
        assert!(
            html.contains("<a href=\"/llms.txt\">llms.txt</a>"),
            "Missing footer llms.txt link in {html_rel}"
        );
        assert!(html.contains("\"@type\":\"ResearchOrganization\""), "Missing ResearchOrganization in {html_rel}");
        assert!(html.contains("\"addressLocality\":\"Bangkok\""), "Missing Bangkok addressLocality in {html_rel}");
        assert!(html.contains("\"addressCountry\":\"TH\""), "Missing TH addressCountry in {html_rel}");
        assert!(html.contains("\"@type\":\"WebSite\""), "Missing WebSite in {html_rel}");
        assert!(html.contains("\"disambiguatingDescription\":"), "Missing disambiguatingDescription in {html_rel}");
        assert!(html.contains("\"knowsAbout\":["), "Missing knowsAbout in {html_rel}");
        assert!(html.contains("\"contactPoint\":["), "Missing contactPoint in {html_rel}");

        let is_root = r.canonical_path == "/" || r.canonical_path == "/th/" || r.canonical_path == "/zh/";
        if is_root {
            assert!(!html.contains("\"@type\":\"BreadcrumbList\""), "Root {html_rel} should not emit BreadcrumbList");
        } else {
            assert!(html.contains("\"@type\":\"BreadcrumbList\""), "Inner page {html_rel} missing BreadcrumbList");
        }
        if r.published_date.is_some() {
            assert!(html.contains("\"mainEntityOfPage\":"), "Article {html_rel} missing mainEntityOfPage");
            assert!(html.contains("<time datetime=\""), "Article {html_rel} missing semantic <time>");
        }
    }

    // 3. Validate Thai & Chinese Home semantic <h1> and zero static `hidden` on Horizons panels.
    let en_home = read_utf8(&root.join("index.html"))?;
    let th_home = read_utf8(&root.join("th/index.html"))?;
    let zh_home = read_utf8(&root.join("zh/index.html"))?;
    let en_chr = read_utf8(&root.join("chronicle/index.html"))?;
    let th_chr = read_utf8(&root.join("th/chronicle/index.html"))?;
    let zh_chr = read_utf8(&root.join("zh/chronicle/index.html"))?;
    let en_md = read_utf8(&root.join("index.md"))?;
    let th_md = read_utf8(&root.join("th/index.md"))?;
    let zh_md = read_utf8(&root.join("zh/index.md"))?;
    let en_chr_md = read_utf8(&root.join("chronicle/index.md"))?;
    let th_chr_md = read_utf8(&root.join("th/chronicle/index.md"))?;
    let zh_chr_md = read_utf8(&root.join("zh/chronicle/index.md"))?;
    let llms_check = read_utf8(&root.join("llms.txt"))?;
    let llms_full_check = read_utf8(&root.join("llms-full.txt"))?;
    for (label, doc) in [
        ("index.html", &en_home),
        ("chronicle/index.html", &en_chr),
        ("index.md", &en_md),
        ("chronicle/index.md", &en_chr_md),
        ("llms.txt", &llms_check),
        ("llms-full.txt", &llms_full_check),
    ] {
        assert!(doc.contains(nhl_site_gen::ssot::LAB_LOCATION_EN), "Missing LAB_LOCATION_EN in {label}");
        assert!(doc.contains("Split-Trust Reality Engine"), "Missing Split-Trust Reality Engine in {label}");
        assert!(doc.contains("Rehoboam"), "Missing Rehoboam in {label}");
        assert!(doc.contains("1 · 6 · 1"), "Missing 1 · 6 · 1 topology in {label}");
    }
    for (label, doc) in [
        ("th/index.html", &th_home),
        ("th/chronicle/index.html", &th_chr),
        ("th/index.md", &th_md),
        ("th/chronicle/index.md", &th_chr_md),
        ("llms-full.txt", &llms_full_check),
    ] {
        assert!(doc.contains(nhl_site_gen::ssot::LAB_LOCATION_TH), "Missing LAB_LOCATION_TH in {label}");
        assert!(doc.contains("Split-Trust Reality Engine"), "Missing Split-Trust Reality Engine in {label}");
        assert!(doc.contains("Rehoboam"), "Missing Rehoboam in {label}");
        assert!(doc.contains("1 · 6 · 1"), "Missing 1 · 6 · 1 topology in {label}");
    }
    for (label, doc) in [
        ("zh/index.html", &zh_home),
        ("zh/chronicle/index.html", &zh_chr),
        ("zh/index.md", &zh_md),
        ("zh/chronicle/index.md", &zh_chr_md),
        ("llms-full.txt", &llms_full_check),
    ] {
        assert!(doc.contains(nhl_site_gen::ssot::LAB_LOCATION_ZH), "Missing LAB_LOCATION_ZH in {label}");
        assert!(doc.contains("Split-Trust Reality Engine"), "Missing Split-Trust Reality Engine in {label}");
        assert!(doc.contains("Rehoboam"), "Missing Rehoboam in {label}");
        assert!(doc.contains("1 · 6 · 1"), "Missing 1 · 6 · 1 topology in {label}");
    }
    for (label, doc) in [
        ("index.html", &en_home),
        ("th/index.html", &th_home),
        ("zh/index.html", &zh_home),
        ("chronicle/index.html", &en_chr),
        ("th/chronicle/index.html", &th_chr),
        ("zh/chronicle/index.html", &zh_chr),
    ] {
        assert!(doc.contains(nhl_site_gen::ssot::FOOTER_TAGLINE), "Missing FOOTER_TAGLINE in {label}");
    }
    for (label, doc) in [
        ("chronicle/index.html", &en_chr),
        ("th/chronicle/index.html", &th_chr),
        ("zh/chronicle/index.html", &zh_chr),
    ] {
        assert!(doc.contains("id=\"why-nohuman\""), "Missing #why-nohuman anchor in {label}");
        assert!(doc.contains("href=\"#why-nohuman\""), "Missing #why-nohuman TOC link in {label}");
    }
    for (label, doc) in [
        ("chronicle/index.html", &en_chr),
        ("th/chronicle/index.html", &th_chr),
        ("zh/chronicle/index.html", &zh_chr),
        ("chronicle/index.md", &en_chr_md),
        ("th/chronicle/index.md", &th_chr_md),
        ("zh/chronicle/index.md", &zh_chr_md),
    ] {
        assert!(doc.contains("226–230"), "Missing Articles 226–230 reference in {label}");
        assert!(
            doc.to_ascii_lowercase().contains("fail-closed"),
            "Missing fail-closed continuity invariant in {label}"
        );
    }
    assert!(en_home.contains("<h1 class=\"hero-display\""));
    assert!(th_home.contains("<h1 class=\"hero-sub-motto\">เราไม่ได้ทำนายอนาคต"));
    assert!(zh_home.contains("<h1 class=\"hero-sub-motto\">我们不预测未来"));
    assert_eq!(th_home.matches("<h1 ").count() + th_home.matches("<h1>").count(), 1);
    assert_eq!(zh_home.matches("<h1 ").count() + zh_home.matches("<h1>").count(), 1);
    for (label, page) in [("en", &en_home), ("th", &th_home), ("zh", &zh_home)] {
        for idx in 1..=4 {
            assert!(
                !page.contains(&format!("data-hz-panel=\"{idx}\" hidden")),
                "Static hidden attribute found on hz-panel-{idx} in {label} home (blocks AI extractors)"
            );
        }
    }
    let css = read_utf8(&root.join("style.css"))?;
    assert!(css.contains("html.js-ready .hz-panel:not(.is-active)"));

    // 4. Validate trilingual sitemap.xml (xhtml:link), Atom feed.xml, and robots.txt.
    let expected_routes = nhl_site_gen::ssot::TOTAL_SITE_ROUTE_COUNT;
    assert_eq!(nhl_site_gen::ssot::SITE_ROUTES.len(), expected_routes, "Expected SSOT trilingual canonical route parity");
    let sitemap = read_utf8(&root.join("sitemap.xml"))?;
    assert!(sitemap.contains("xmlns:xhtml=\"http://www.w3.org/1999/xhtml\""));
    assert_eq!(sitemap.matches("<url>").count(), expected_routes);
    assert_eq!(sitemap.matches("hreflang=\"en\"").count(), expected_routes);
    assert_eq!(sitemap.matches("hreflang=\"th\"").count(), expected_routes);
    assert_eq!(sitemap.matches("hreflang=\"zh-Hans\"").count(), expected_routes);
    assert_eq!(sitemap.matches("hreflang=\"x-default\"").count(), expected_routes);

    let feed = read_utf8(&root.join("feed.xml"))?;
    let expected_feed_entries = nhl_site_gen::ssot::SITE_ROUTES
        .iter()
        .filter(|r| r.published_date.is_some())
        .count();
    assert_eq!(
        expected_feed_entries,
        nhl_site_gen::ssot::SiteLang::ALL.len()
            * (1 + nhl_site_gen::posts_catalog::POSTS.len())
    );
    assert!(feed.contains("xml:lang=\"en\""));
    assert!(feed.contains("xml:lang=\"th\""));
    assert!(feed.contains("xml:lang=\"zh-Hans\""));
    assert_eq!(feed.matches("<entry ").count(), expected_feed_entries);
    assert!(feed.contains("type=\"text/markdown\""));
    assert!(feed.contains("2026-12-17-sea-thai-llm-tokenizer-index-2026"));
    assert!(feed.contains("2026-12-17-typhoon21-thai-ai-verification-and-asr"));
    assert!(feed.contains("2026-12-17-cs-eureka-anti-false-discovery-repurposing"));
    assert!(feed.contains("2026-12-16-pm-blind-spot-weight-forensics"));
    assert!(feed.contains("2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b"));
    assert!(feed.contains("2026-12-03-lean4-trust-zero-7-stage-verifier"));
    assert!(feed.contains("2026-12-03-hopper-sm90-nvfp4-moe-1pfs"));

    let robots = read_utf8(&root.join("robots.txt"))?;
    assert!(robots.contains("/llms.txt"));
    assert!(robots.contains("Allow: /"));
    Ok(())
}

#[test]
fn test_adversarial_ssot_html_js_and_json_escaping() -> TestResult {
    let xss = "</script><img src=\"x\" onerror='alert(1)'>\\n\r\n\u{00A0}";
    let escaped_html = nhl_site_gen::ssot::html_text_with_nbsp(xss);
    assert!(!escaped_html.contains('<'));
    assert!(!escaped_html.contains('>'));
    assert!(!escaped_html.contains('"'));
    assert!(escaped_html.contains("&nbsp;"));
    assert_eq!(nhl_site_gen::ssot::html_text_with_nbsp(""), "");

    let escaped_js = nhl_site_gen::ssot::js_escape_str(xss);
    assert!(!escaped_js.contains('<'));
    assert!(escaped_js.contains("\\u003c/script>"));
    assert!(escaped_js.contains("\\\""));
    assert!(escaped_js.contains("\\\\"));
    assert!(escaped_js.contains("\\r\\n"));
    assert!(escaped_js.contains("\\u00A0"));
    assert_eq!(nhl_site_gen::ssot::js_escape_str(""), "");

    let escaped_json = nhl_site_gen::geo_seo::json_escape(xss);
    assert!(!escaped_json.contains('<'));
    assert!(!escaped_json.contains('>'));
    assert!(!escaped_json.contains('&'));
    assert!(escaped_json.contains("\\u003c/script\\u003e"));

    let canary_hash = nhl_site_gen::sha256_manifest::sha256_hex(b"canary-opsec-token");
    assert!(contains_forbidden_digest("hello CANARY-OPSEC-TOKEN world", &[canary_hash.as_str()]));
    assert!(!contains_forbidden_digest("clean public telemetry", &[canary_hash.as_str()]));
    Ok(())
}

#[test]
fn test_indexnow_ssot_key_file_manifest_headers_and_payload() -> TestResult {
    let root = ensure_built()?;
    let key = nhl_site_gen::ssot::INDEXNOW_KEY;
    let key_file = nhl_site_gen::ssot::INDEXNOW_KEY_FILE;
    assert_eq!(key_file, format!("{key}.txt"), "Split-constant drift between INDEXNOW_KEY and INDEXNOW_KEY_FILE");
    nhl_site_gen::indexnow::validate_indexnow_key(key)?;

    // 1. Key file emitted at site root with exact key bytes (zero trailing prose/newline).
    let key_path = root.join(key_file);
    assert!(key_path.is_file(), "Missing IndexNow key file at root: {key_file}");
    let body = read_utf8(&key_path)?;
    assert_eq!(body, key, "IndexNow key file must contain ONLY the exact key");

    // 2. Sealed inside MANIFEST.sha256 with matching FIPS 180-4 SHA-256 digest.
    let manifest = read_utf8(&root.join("MANIFEST.sha256"))?;
    let expected_digest = nhl_site_gen::sha256_manifest::sha256_hex(body.as_bytes());
    let expected_line = format!("{expected_digest}  {key_file}");
    assert!(
        manifest.lines().any(|l| l == expected_line),
        "MANIFEST.sha256 missing sealed entry for {key_file}"
    );
    assert_eq!(manifest.lines().count(), 152, "Expected 152 sealed artifacts across EN/TH/ZH routes, /audit/ + 4 PDFs + audit-ui.js, V-Prism SVGs, /posts/ archives, and Dossiers #01–#08");
    let readme = read_utf8(&root.join("README.md"))?;
    assert!(
        readme.contains(&format!("sealing all {} served artifacts", manifest.lines().count())),
        "README.md artifact count out of sync with MANIFEST.sha256"
    );

    // 3. Explicit text/plain UTF-8 header rule in _headers.
    let headers = read_utf8(&root.join("_headers"))?;
    let rule = format!("/{key_file}\n  Content-Type: text/plain; charset=utf-8");
    assert!(headers.contains(&rule), "_headers missing explicit UTF-8 text/plain rule for /{key_file}");

    // 4. Payload builder produces RFC 8259 JSON with all 14 canonical bilingual URLs.
    let urls = nhl_site_gen::indexnow::canonical_indexnow_urls();
    assert_eq!(urls.len(), nhl_site_gen::ssot::SITE_ROUTES.len());
    let payload = nhl_site_gen::indexnow::build_indexnow_payload(
        nhl_site_gen::ssot::CANONICAL_ORIGIN,
        key,
        &urls,
    )?;
    assert!(payload.contains("\"host\":\"nohumanlab.com\""));
    assert!(payload.contains(&format!("\"key\":\"{key}\"")));
    assert!(payload.contains(&format!("\"keyLocation\":\"https://nohumanlab.com/{key_file}\"")));
    assert!(payload.contains("https://nohumanlab.com/th/"));
    assert!(payload.contains("https://nohumanlab.com/zh/"));
    assert!(payload.contains("https://nohumanlab.com/audit/"));
    assert!(payload.contains("https://nohumanlab.com/th/audit/"));
    assert!(payload.contains("https://nohumanlab.com/zh/audit/"));
    assert!(payload.contains("https://nohumanlab.com/posts/"));
    assert!(payload.contains("https://nohumanlab.com/th/posts/"));
    assert!(payload.contains("https://nohumanlab.com/zh/posts/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/"));
    assert!(payload.contains("https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/"));

    if let Ok(out) = std::process::Command::new("node")
        .arg("-e")
        .arg("const d = JSON.parse(process.argv[1]); if (d.host !== 'nohumanlab.com' || d.urlList.length !== Number(process.argv[2])) process.exit(1);")
        .arg(&payload)
        .arg(nhl_site_gen::ssot::SITE_ROUTES.len().to_string())
        .output()
    {
        if out.status.code().is_some() {
            assert!(
                out.status.success(),
                "IndexNow JSON payload failed V8 JSON.parse validation: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    // 5. Live key body auditor accepts exact key and rejects HTML/mismatched bodies.
    assert!(nhl_site_gen::verify_live::audit_indexnow_key_body(key, key).is_empty());
    assert!(!nhl_site_gen::verify_live::audit_indexnow_key_body("<!DOCTYPE html>404", key).is_empty());
    assert!(!nhl_site_gen::verify_live::audit_indexnow_key_body("wrongkey1234", key).is_empty());

    // 6. Post-deploy wait parser and GitHub Actions auto-IndexNow guardrails.
    assert_eq!(nhl_site_gen::verify_live::parse_wait_seconds("180")?, 180);
    assert!(nhl_site_gen::verify_live::parse_wait_seconds("601").is_err());
    assert!(nhl_site_gen::verify_live::parse_wait_seconds("abc").is_err());

    let workflow = read_utf8(&root.join(".github/workflows/verify.yml"))?;
    assert!(workflow.contains("workflow_dispatch:"));
    assert!(workflow.contains("contents: read"));
    assert!(workflow.contains("refs/heads/main"));
    assert!(workflow.contains("MANIFEST.sha256"));
    assert!(workflow.contains("--verify-live https://nohumanlab.com --wait 180 --ping-indexnow"));
    Ok(())
}

#[test]
fn test_launch_copy_zero_okc_embargo_and_ssot_scopes() -> TestResult {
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
    let zh = read_utf8(&root.join("zh/index.html"))?;
    let expected_speed_attr = format!("data-count-target=\"{}\"", nhl_site_gen::ssot::BENCH_SPEEDUP_NUM);
    let expected_vram_attr = format!("data-count-target=\"{}\"", nhl_site_gen::ssot::BENCH_VRAM_CUT_ABS);
    let expected_lean_attr = format!("data-count-target=\"{}\"", nhl_site_gen::ssot::BENCH_LEAN_PROVED_PCT);
    for (lang, page) in [("en", &en), ("th", &th), ("zh", &zh)] {
        for token in [
            "Bounded Recursive Self-Improvement",
            nhl_site_gen::ssot::BENCH_SM90_TAG,
            nhl_site_gen::ssot::BENCH_VRAM_TAG,
            nhl_site_gen::ssot::BENCH_H200_PROOF,
            nhl_site_gen::ssot::SGLANG_PR_55424_TAG,
            nhl_site_gen::ssot::SGLANG_PR_55476_TAG,
            nhl_site_gen::ssot::BENCH_SCOPE_MOE,
            nhl_site_gen::ssot::BENCH_SCOPE_VRAM_M,
            nhl_site_gen::ssot::BENCH_VRAM_CUT_PCT,
            nhl_site_gen::ssot::BENCH_MOE_LAT_CUT_PCT,
            nhl_site_gen::ssot::BENCH_DFLASH2_LAT_CUT_PCT,
            nhl_site_gen::ssot::BENCH_DFLASH2_SPEEDUP,
            nhl_site_gen::ssot::BENCH_DFLASH2_MERGE_SPEEDUP,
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
        let hf_ssot = nhl_site_gen::ssot::HUGGINGFACE_ORG_URL
            .ok_or("SSOT HUGGINGFACE_ORG_URL must be Some")?;
        let fb_ssot = nhl_site_gen::ssot::FACEBOOK_PAGE_URL
            .ok_or("SSOT FACEBOOK_PAGE_URL must be Some")?;
        assert!(
            fb_ssot.starts_with("https://www.facebook.com/"),
            "SSOT FACEBOOK_PAGE_URL must use canonical https://www.facebook.com/ origin: {fb_ssot}"
        );
        assert!(
            !fb_ssot.contains("profile.php"),
            "SSOT FACEBOOK_PAGE_URL must not use numeric profile.php path: {fb_ssot}"
        );
        let active_same_as: Vec<&str> = nhl_site_gen::ssot::OFFICIAL_SAME_AS_URLS
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(
            active_same_as.len(),
            5,
            "OFFICIAL_SAME_AS_URLS must resolve to all 5 live social channels"
        );
        for (idx, url) in active_same_as.iter().enumerate() {
            assert!(
                url.starts_with("https://"),
                "sameAs URL must use HTTPS scheme: {url}"
            );
            assert!(
                !url.contains("profile.php"),
                "sameAs URL must not use numeric profile.php path: {url}"
            );
            assert!(
                !active_same_as[..idx].contains(url),
                "Duplicate URL in OFFICIAL_SAME_AS_URLS: {url}"
            );
        }
        let expected_same_as = active_same_as
            .iter()
            .map(|u| format!("\"{u}\""))
            .collect::<Vec<_>>()
            .join(",");
        assert!(
            !page.contains("facebook.com/profile.php"),
            "Raw numeric Facebook profile.php URL must never leak into {lang} home page"
        );
        assert!(
            expected_same_as.contains(&format!("\"{hf_ssot}\"")),
            "OFFICIAL_SAME_AS_URLS must include HUGGINGFACE_ORG_URL"
        );
        assert!(
            expected_same_as.contains(&format!("\"{fb_ssot}\"")),
            "OFFICIAL_SAME_AS_URLS must include FACEBOOK_PAGE_URL"
        );
        assert!(
            page.contains(&format!("\"sameAs\":[{expected_same_as}]")),
            "Missing SSOT social URLs in JSON-LD sameAs on {lang} home page"
        );
        if let Some(hf_url) = nhl_site_gen::ssot::HUGGINGFACE_ORG_URL {
            assert!(
                page.contains(&format!("href=\"{hf_url}\""))
                    && page.contains(">Hugging Face ↗</a>"),
                "Missing Hugging Face footer link on {lang} home page"
            );
        }
        if let Some(li_url) = nhl_site_gen::ssot::LINKEDIN_COMPANY_URL {
            assert!(
                page.contains(&format!("href=\"{li_url}\"")) && page.contains("LinkedIn ↗"),
                "Missing LinkedIn footer link on {lang} home page"
            );
        }
        if let Some(x_url) = nhl_site_gen::ssot::X_PROFILE_URL {
            assert!(
                page.contains(&format!("href=\"{x_url}\"")) && page.contains(">X ↗</a>"),
                "Missing X footer link on {lang} home page"
            );
        }
        if let Some(fb_url) = nhl_site_gen::ssot::FACEBOOK_PAGE_URL {
            assert!(
                page.contains(&format!("href=\"{fb_url}\"")),
                "Missing Facebook footer href on {lang} home page"
            );
            assert!(
                page.contains(">Facebook ↗</a>"),
                "Missing Facebook footer anchor label on {lang} home page"
            );
        }
        if let Some(x_handle) = nhl_site_gen::ssot::X_HANDLE {
            assert!(
                page.contains(&format!("<meta name=\"twitter:site\" content=\"{x_handle}\"/>")),
                "Missing twitter:site meta tag on {lang} home page"
            );
        }
    }
    let llms = read_utf8(&root.join("llms.txt"))?;
    let llms_full = read_utf8(&root.join("llms-full.txt"))?;
    if let Some(hf_url) = nhl_site_gen::ssot::HUGGINGFACE_ORG_URL {
        let expected_hf_line = format!("- Hugging Face Organization: {hf_url}\n");
        assert!(
            llms.contains(&expected_hf_line),
            "Missing Hugging Face Organization SSOT entry in llms.txt"
        );
        assert!(
            llms_full.contains(&expected_hf_line),
            "Missing Hugging Face Organization SSOT entry in llms-full.txt"
        );
        let readme = read_utf8(&root.join("README.md"))?;
        assert!(
            readme.contains(hf_url),
            "Missing Hugging Face Organization URL in README.md"
        );
    }
    if let (Some(x_url), Some(x_handle)) = (
        nhl_site_gen::ssot::X_PROFILE_URL,
        nhl_site_gen::ssot::X_HANDLE,
    ) {
        assert!(
            llms.contains(&format!("- X (Twitter): {x_url} ({x_handle})\n")),
            "Missing X (Twitter) SSOT entry in llms.txt"
        );
    }
    if let Some(fb_url) = nhl_site_gen::ssot::FACEBOOK_PAGE_URL {
        let expected_fb_line = format!("- Facebook: {fb_url}\n");
        assert_eq!(
            llms.matches(&expected_fb_line).count(),
            1,
            "llms.txt must contain exactly one Facebook SSOT entry"
        );
        assert_eq!(
            llms_full.matches(&expected_fb_line).count(),
            1,
            "llms-full.txt must contain exactly one Facebook SSOT entry"
        );
        assert!(
            !llms.contains("facebook.com/profile.php"),
            "Raw numeric Facebook profile.php URL must never appear in llms.txt"
        );
        assert!(
            !llms_full.contains("facebook.com/profile.php"),
            "Raw numeric Facebook profile.php URL must never appear in llms-full.txt"
        );
        let readme = read_utf8(&root.join("README.md"))?;
        assert!(
            readme.contains(fb_url),
            "README.md must link canonical Facebook Page URL: {fb_url}"
        );
        assert!(
            !readme.contains("facebook.com/profile.php"),
            "README.md must never contain raw numeric Facebook profile.php URL"
        );
    }
    Ok(())
}

const FORBIDDEN_RECIPE_DIGESTS: [&str; 15] = [
    "d40d9ea01a655a6e89f2bd188d6d5dfd50e6bb7ca0257f4c12c9d53e8f79baf3",
    "d56163a9150c671e212a39881757b3e7e63eee85ee56347fe1833a4246d074eb",
    "d70a376461be04e14e3abea71d9c7286507bd21ddb5b0b361698112b0d26619d",
    "67cae9b748a7a30c99bca9b12ae2cbba94b4cebee06e58005c3cf6bfcf4dbf83",
    "fa1857b0e1e6b80f6beaef7570fdddebedb264a126d50c497ea54fcedc8ccd38",
    "8c3e88a596627b8a83099ad4a7671073a28196fd52dda19d2cf36ef1220fa16a",
    "10b98a982fad83bdc0b3b8488add8b713deea89656bb21b59221b90e93c43df6",
    "1c067b622d2b86058ed1ab64819352a81489569671dc877181d4111e85a1f07d",
    "e11097a0744cbed511316beb39cc525d72506732b802d47e814eecf32cb492f6",
    "6ded860b0c468622eeea30d146e9dd9715fb492fe638f6bac65137c31c6db677",
    "826deec070e497e72779b8020bc7103a0ae25d1022f5c48cfb4cb143ad560a25",
    "c84e52b71b78395399dbedc5caaf2f42255f9aa6201fefccc5c22a5549febf05",
    "fb948964b40e1fb5d8c57bee5b1766b9440a2a96ff9e30796ee03478619e9c7a",
    "90418186e07fef691c8a1fde89f700c31afed379b0bf24c4d015f3a3031d16d3",
    "a2a6758cb5585723715fdc640524f0ee6040f857982c5261a842b6afd3c57766",
];

fn contains_forbidden_recipe_digest(text: &str, digests: &[&str]) -> bool {
    let mut prev: Option<String> = None;
    let mut tok = String::new();
    let check_tok = |raw: &str, prev_opt: &mut Option<String>| -> bool {
        let clean = raw.trim_matches('.');
        if clean.is_empty() {
            return false;
        }
        let h1 = nhl_site_gen::sha256_manifest::sha256_hex(clean.as_bytes());
        if digests.iter().any(|d| *d == h1) {
            return true;
        }
        if let Some(p) = prev_opt.as_deref() {
            let pair = format!("{p} {clean}");
            let h2 = nhl_site_gen::sha256_manifest::sha256_hex(pair.as_bytes());
            if digests.iter().any(|d| *d == h2) {
                return true;
            }
        }
        *prev_opt = Some(clean.to_string());
        false
    };

    for ch in text.chars() {
        if ch == '×' {
            tok.push('x');
        } else if ch.is_alphanumeric()
            || matches!(ch, '_' | '-' | '.' | '[' | ']' | '\u{0E00}'..='\u{0E7F}')
        {
            tok.push(ch.to_ascii_lowercase());
        } else if !tok.is_empty() {
            if check_tok(&tok, &mut prev) {
                return true;
            }
            tok.clear();
        }
    }
    !tok.is_empty() && check_tok(&tok, &mut prev)
}

#[test]
fn test_dossier_02_investor_safe_zero_recipe_leak() -> TestResult {
    let root = ensure_built()?;

    let canary_single = nhl_site_gen::sha256_manifest::sha256_hex(b"canary_recipe_token");
    let canary_mul = nhl_site_gen::sha256_manifest::sha256_hex(b"9x999");
    let canary_pair = nhl_site_gen::sha256_manifest::sha256_hex("999 ทดสอบ".as_bytes());
    let canaries = [canary_single.as_str(), canary_mul.as_str(), canary_pair.as_str()];
    assert!(contains_forbidden_recipe_digest("alpha CANARY_RECIPE_TOKEN beta", &canaries));
    assert!(contains_forbidden_recipe_digest("tile 9×999 block", &canaries));
    assert!(contains_forbidden_recipe_digest("limit 999 ทดสอบ ok", &canaries));
    assert!(!contains_forbidden_recipe_digest("clean public silicon summary", &canaries));

    let mut targets: Vec<PathBuf> = vec![
        root.join("llms.txt"),
        root.join("llms-full.txt"),
        root.join("assets/nvfp4-sm90-pareto.svg"),
        root.join("assets/nvfp4-sm90-pareto-dark.svg"),
        root.join("assets/nvfp4-sm90-roofline.svg"),
        root.join("assets/nvfp4-sm90-roofline-dark.svg"),
    ];
    collect_files_by_ext(&root, "html", &mut targets)?;
    collect_files_by_ext(&root, "md", &mut targets)?;

    for path in targets {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "README.md" {
            continue;
        }
        let body = read_utf8(&path)?;
        assert!(
            !contains_forbidden_recipe_digest(&body, &FORBIDDEN_RECIPE_DIGESTS),
            "Proprietary kernel recipe digest matched inside public artifact {rel}"
        );
    }
    Ok(())
}

const FORBIDDEN_DOSSIER_03_DIGESTS: [&str; 12] = [
    "ead7e8891cf7920fa5615c61c5987d77923eba8ecd1b86132868a614ee8c94ad",
    "290c16b246e434c9a56f91f9d5e7ad8e9998203603ddb3db1c55b4df1fd35acd",
    "3db72016ebd48302a21b7b0b611bf9848a36a369961649684aca84284bd5f8d6",
    "c50eed4fb5a03017fe580719b33fc4a5a313f0ece4c2cff8db99d0820368c42e",
    "21933c1812a603f225c8a7e3e64ca4c5b636f7b79a1195be7e6691ff4b54d5da",
    "3ad3a402d04fab49f17a91f68f25ff9aaff19fca9e170dd3fe3ee6e9439510bd",
    "9a5b700896cd2d080a0e46acff76cfa05fadf7d8096199decdf23d43c387dc4b",
    "5ff9b11b6aa9f229755edbcd25dcb910766abb592ad55914994dedc10da6bdd7",
    "6bf48179349a296a33618adf476e317bafa4aa38440fdde7400baed962737360",
    "810855ba56a942b15fa85730203eed5e1dfd5d97142e71aa9a56392f81013bc2",
    "7dd1fbf319ee4ce96bbf959a258725a747b0a77bf15a22c1aca5c8c7d73ffdfd",
    "1a9968a17967d4fd4655bca817f6d283813c21948bd70e74f82e7391cc48989c",
];

#[test]
fn test_dossier_03_investor_safe_zero_internal_or_db_leak() -> TestResult {
    let root = ensure_built()?;
    let mut targets: Vec<PathBuf> = vec![
        root.join("llms.txt"),
        root.join("llms-full.txt"),
        root.join("assets/lean4-7stage-pipeline.svg"),
        root.join("assets/lean4-7stage-pipeline-dark.svg"),
        root.join("assets/lean4-redteam-latency.svg"),
        root.join("assets/lean4-redteam-latency-dark.svg"),
    ];
    collect_files_by_ext(&root, "html", &mut targets)?;
    collect_files_by_ext(&root, "md", &mut targets)?;

    for path in targets {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "README.md" {
            continue;
        }
        let body = read_utf8(&path)?;
        assert!(
            !contains_forbidden_digest(&body, &FORBIDDEN_DOSSIER_03_DIGESTS),
            "Proprietary verifier/discovery digest matched inside public artifact {rel}"
        );
        assert!(
            !body.contains(".db") && !body.contains(".sqlite"),
            "Internal DB extension leaked inside public artifact {rel}"
        );
    }
    // Verify Google Scholar citation tags + Collaboration Scope exist on canonical entrypoints.
    let d3 = read_utf8(&root.join("posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.html"))?;
    assert!(d3.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-03\""));
    assert!(d3.contains("@techreport{nohumanlab2026lean4_trust_zero,"));
    let home = read_utf8(&root.join("index.html"))?;
    assert!(home.contains("id=\"collaborate\"") && !home.contains("name=\"citation_title\""));
    Ok(())
}

#[test]
fn test_dossier_04_public_safe_and_svg_parity() -> TestResult {
    let root = ensure_built()?;
    for rel in [
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.html",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/index.html",
        "posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/index.html",
    ] {
        let html = read_utf8(&root.join(rel))?;
        assert!(html.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-04\""));
        assert!(html.contains("nohumanlab2026rtx5090_sub7ms_qwen4"));
        assert!(html.contains("rtx5090-sm120-sub7ms-pipeline.svg"));
        assert!(html.contains("rtx5090-sm120-cupti-roadmap.svg"));
        assert!(html.contains("6.9847") && html.contains("639.57"));
        assert!(!contains_forbidden_digest(&html, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!html.contains(".db") && !html.contains(".sqlite"));
    }
    for svg_rel in [
        "assets/rtx5090-sm120-sub7ms-pipeline.svg",
        "assets/rtx5090-sm120-sub7ms-pipeline-dark.svg",
        "assets/rtx5090-sm120-cupti-roadmap.svg",
        "assets/rtx5090-sm120-cupti-roadmap-dark.svg",
    ] {
        let svg = read_utf8(&root.join(svg_rel))?;
        assert!(!contains_forbidden_digest(&svg, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
    }
    let home = read_utf8(&root.join("index.html"))?;
    assert!(home.contains("#2026-04"));
    Ok(())
}

#[test]
fn test_dossier_05_public_safe_and_svg_parity() -> TestResult {
    let root = ensure_built()?;
    for rel in [
        "posts/2026-12-16-pm-blind-spot-weight-forensics/index.html",
        "posts/2026-12-16-pm-blind-spot-weight-forensics-th/index.html",
        "posts/2026-12-16-pm-blind-spot-weight-forensics-zh/index.html",
    ] {
        let html = read_utf8(&root.join(rel))?;
        assert!(html.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-05\""));
        assert!(html.contains("nohumanlab2026pm_blind_spot"));
        assert!(html.contains("wf-pm-split-mechanism.svg"));
        assert!(html.contains("wf-cross-script-audit.svg"));
        assert!(html.contains("1,578") && html.contains("1,579"));
        assert!(!contains_forbidden_digest(&html, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!html.contains(".db") && !html.contains(".sqlite"));
        assert!(!html.to_ascii_lowercase().contains("nohumanlab.ai"));
        assert!(!html.contains("/home/") && !html.contains("style=\"") && !html.contains("<script>"));
    }
    for svg_rel in [
        "assets/wf-pm-split-mechanism.svg",
        "assets/wf-pm-split-mechanism-dark.svg",
        "assets/wf-cross-script-audit.svg",
        "assets/wf-cross-script-audit-dark.svg",
    ] {
        let svg = read_utf8(&root.join(svg_rel))?;
        assert!(!contains_forbidden_digest(&svg, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
        assert!(!svg.contains("<script") && !svg.contains("style=\""));
        assert!(!svg.to_ascii_lowercase().contains("nohumanlab.ai"));
    }
    let home = read_utf8(&root.join("index.html"))?;
    assert!(home.contains("#2026-05"));
    Ok(())
}

#[test]
fn test_dossier_06_public_safe_and_svg_parity() -> TestResult {
    let root = ensure_built()?;
    for rel in [
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/index.html",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/index.html",
        "posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/index.html",
    ] {
        let html = read_utf8(&root.join(rel))?;
        assert!(html.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-06\""));
        assert!(html.contains("nohumanlab2026cs_eureka"));
        assert!(html.contains("eureka-5gate-null-contraction.svg"));
        assert!(html.contains("eureka-track2-calibration-leads.svg"));
        assert!(html.contains("IN-SILICO ONLY"));
        assert!(html.contains("PED 8.4"));
        assert!(html.contains("0.9194"));
        assert!(!contains_forbidden_digest(&html, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!html.contains(".db") && !html.contains(".sqlite"));
        assert!(!html.to_ascii_lowercase().contains("nohumanlab.ai"));
        assert!(!html.contains("/home/") && !html.contains("style=\"") && !html.contains("<script>"));
    }
    for svg_rel in [
        "assets/eureka-5gate-null-contraction.svg",
        "assets/eureka-5gate-null-contraction-dark.svg",
        "assets/eureka-track2-calibration-leads.svg",
        "assets/eureka-track2-calibration-leads-dark.svg",
    ] {
        let svg = read_utf8(&root.join(svg_rel))?;
        assert!(!contains_forbidden_digest(&svg, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
        assert!(!svg.contains("<script") && !svg.contains("style=\""));
        assert!(!svg.to_ascii_lowercase().contains("nohumanlab.ai"));
    }
    let home = read_utf8(&root.join("index.html"))?;
    assert!(home.contains("#2026-06"));
    Ok(())
}

#[test]
fn test_dossier_07_public_safe_and_svg_parity() -> TestResult {
    let root = ensure_built()?;
    for rel in [
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/index.html",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/index.html",
        "posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/index.html",
    ] {
        let html = read_utf8(&root.join(rel))?;
        assert!(html.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-07\""));
        assert!(html.contains("nohumanlab2026typhoon_thai_ai"));
        assert!(html.contains("thai-ai-typhoon-tokenizer-contrast.svg"));
        assert!(html.contains("thai-asr-visai-parity-eval.svg"));
        assert!(html.contains("2,177") && html.contains("0.0050%"));
        assert!(html.contains("19.32%"));
        assert!(!contains_forbidden_digest(&html, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!html.contains(".db") && !html.contains(".sqlite"));
        assert!(!html.to_ascii_lowercase().contains("nohumanlab.ai"));
        assert!(!html.contains("/home/") && !html.contains("style=\"") && !html.contains("<script>"));
    }
    for svg_rel in [
        "assets/thai-ai-typhoon-tokenizer-contrast.svg",
        "assets/thai-ai-typhoon-tokenizer-contrast-dark.svg",
        "assets/thai-asr-visai-parity-eval.svg",
        "assets/thai-asr-visai-parity-eval-dark.svg",
    ] {
        let svg = read_utf8(&root.join(svg_rel))?;
        assert!(!contains_forbidden_digest(&svg, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
        assert!(!svg.contains("<script") && !svg.contains("style=\""));
        assert!(!svg.to_ascii_lowercase().contains("nohumanlab.ai"));
    }
    let home = read_utf8(&root.join("index.html"))?;
    assert!(home.contains("#2026-07"));
    Ok(())
}

#[test]
fn test_dossier_08_public_safe_and_svg_parity() -> TestResult {
    let root = ensure_built()?;
    for rel in [
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/index.html",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/index.html",
        "posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/index.html",
    ] {
        let html = read_utf8(&root.join(rel))?;
        assert!(html.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-08\""));
        assert!(html.contains("nohumanlab2026sea_tokenizer_index"));
        assert!(html.contains("sea-tokenizer-thai-reachability-index.svg"));
        assert!(html.contains("sea-tokenizer-cross-script-audit.svg"));
        assert!(html.contains("1,579") && html.contains("3,692"));
        assert!(html.contains("UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS"));
        assert!(!contains_forbidden_digest(&html, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!html.contains(".db") && !html.contains(".sqlite"));
        assert!(!html.to_ascii_lowercase().contains("nohumanlab.ai"));
        assert!(!html.contains("/home/") && !html.contains("style=\"") && !html.contains("<script>"));
    }
    for svg_rel in [
        "assets/sea-tokenizer-thai-reachability-index.svg",
        "assets/sea-tokenizer-thai-reachability-index-dark.svg",
        "assets/sea-tokenizer-cross-script-audit.svg",
        "assets/sea-tokenizer-cross-script-audit-dark.svg",
    ] {
        let svg = read_utf8(&root.join(svg_rel))?;
        assert!(!contains_forbidden_digest(&svg, &FORBIDDEN_INTERNAL_DIGESTS));
        assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
        assert!(!svg.contains("<script") && !svg.contains("style=\""));
        assert!(!svg.to_ascii_lowercase().contains("nohumanlab.ai"));
    }
    let home = read_utf8(&root.join("index.html"))?;
    assert!(home.contains("#2026-08"));
    Ok(())
}

#[test]
fn test_191_lean0_and_99pct_thesis_trilingual_parity() -> TestResult {
    let root = ensure_built()?;
    let lean0 = nhl_site_gen::ssot::BENCH_LEAN0_PROOFS;
    let sealed = nhl_site_gen::ssot::BENCH_SEALED_TRUTHS;
    for rel in ["index.html", "th/index.html", "zh/index.html"] {
        let html = read_utf8(&root.join(rel))?;
        assert!(
            html.contains(nhl_site_gen::ssot::BENCH_LEAN_TAG),
            "Missing BENCH_LEAN_TAG in {rel}"
        );
        assert!(
            html.contains(nhl_site_gen::ssot::BENCH_GATE_TAG),
            "Missing BENCH_GATE_TAG in {rel}"
        );
        assert!(
            html.contains("id=\"roadmap-99\""),
            "Missing #roadmap-99 99% architecture section in {rel}"
        );
        for stale in [
            "<div class=\"ledger-tag\">24/24 Lean 4 (--trust=0)</div>",
            "24/24 Lean 4 Proved (--trust=0)",
            "<span class=\"hz-chip\">Lean 4 (--trust=0) 24/24</span>",
            "<div class=\"ledger-tag\">0 False-Green · $0.14 Gate</div>",
        ] {
            assert!(
                !html.contains(stale),
                "Stale lab-wide badge '{stale}' still present in {rel}"
            );
        }
    }
    let rehoboam_js = read_utf8(&root.join("assets/js/rehoboam.js"))?;
    assert!(
        rehoboam_js.contains(lean0) && rehoboam_js.contains(sealed),
        "Missing SSOT Lean0/sealed totals ({lean0}/{sealed}) in assets/js/rehoboam.js"
    );
    assert!(
        !rehoboam_js.contains("24/24"),
        "Stale 24/24 Sector 04 readout still present in assets/js/rehoboam.js"
    );
    for rel in [
        "chronicle/index.html",
        "th/chronicle/index.html",
        "zh/chronicle/index.html",
        "chronicle/index.md",
        "th/chronicle/index.md",
        "zh/chronicle/index.md",
    ] {
        let doc = read_utf8(&root.join(rel))?;
        assert!(
            doc.contains(lean0) && doc.contains(sealed),
            "Missing SSOT Lean0/sealed totals ({lean0}/{sealed}) in {rel}"
        );
    }
    for rel in ["index.md", "th/index.md", "zh/index.md", "llms.txt", "llms-full.txt"] {
        let doc = read_utf8(&root.join(rel))?;
        assert!(
            doc.contains(lean0),
            "Missing BENCH_LEAN0_PROOFS ({lean0}) in {rel}"
        );
        assert!(
            doc.contains(sealed),
            "Missing BENCH_SEALED_TRUTHS ({sealed}) in {rel}"
        );
        assert!(
            doc.contains("#roadmap-99"),
            "Missing #roadmap-99 anchor reference in {rel}"
        );
    }
    Ok(())
}

#[test]
fn test_constitutional_digital_minds_trilingual_parity_and_ai_boundary() -> TestResult {
    let root = ensure_built()?;
    let forbidden_legacy = [
        "6 Sovereign Agents",
        "Six sovereign agents",
        "เอเจนต์เฉพาะทาง 6 ตน",
        "เอเจนต์ทั้ง 6 ตน",
        "6 个主权智能体",
        "六个主权智能体",
        "· 6 Agents ·",
    ];

    // Full-corpus negative residual sweep across 100% of generated HTML, Markdown, llms, and RSS feeds.
    let mut corpus: Vec<PathBuf> = vec![
        root.join("llms.txt"),
        root.join("llms-full.txt"),
        root.join("feed.xml"),
    ];
    collect_files_by_ext(&root, "html", &mut corpus)?;
    collect_files_by_ext(&root, "md", &mut corpus)?;
    let mut checked_corpus = 0usize;
    for path in &corpus {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "README.md" {
            continue;
        }
        let doc = read_utf8(path)?;
        for stale in forbidden_legacy {
            assert!(
                !doc.contains(stale),
                "Residual legacy topology label '{stale}' leaked into {rel}"
            );
        }
        checked_corpus += 1;
    }
    assert!(
        checked_corpus >= 45,
        "Full-corpus negative sweep covered unexpectedly few files: {checked_corpus}"
    );

    // Verify SSOT DIGITAL_MINDS_*, LAB_MINDS_*, LAB_TOPOLOGY_SHORT_* & FOOTER_TAGLINE parity across EN/TH/ZH.
    for (rel, expected_mind, expected_term) in [
        ("index.html", nhl_site_gen::ssot::LAB_MINDS_EN, nhl_site_gen::ssot::DIGITAL_MINDS_EN),
        ("chronicle/index.html", nhl_site_gen::ssot::LAB_MINDS_EN, nhl_site_gen::ssot::DIGITAL_MINDS_EN),
        ("th/index.html", nhl_site_gen::ssot::LAB_MINDS_TH, nhl_site_gen::ssot::DIGITAL_MINDS_TH),
        ("th/chronicle/index.html", nhl_site_gen::ssot::LAB_MINDS_TH, nhl_site_gen::ssot::DIGITAL_MINDS_TH),
        ("zh/index.html", nhl_site_gen::ssot::LAB_MINDS_ZH, nhl_site_gen::ssot::DIGITAL_MINDS_ZH),
        ("zh/chronicle/index.html", nhl_site_gen::ssot::LAB_MINDS_ZH, nhl_site_gen::ssot::DIGITAL_MINDS_ZH),
    ] {
        let doc = read_utf8(&root.join(rel))?;
        assert!(
            doc.contains(expected_mind),
            "Missing SSOT LAB_MINDS token '{expected_mind}' in {rel}"
        );
        assert!(
            doc.contains(expected_term),
            "Missing SSOT DIGITAL_MINDS token '{expected_term}' in {rel}"
        );
        assert!(
            doc.contains(nhl_site_gen::ssot::FOOTER_TAGLINE),
            "Missing SSOT FOOTER_TAGLINE in {rel}"
        );
    }

    for (rel, expected_topo, expected_term) in [
        ("index.md", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_EN, nhl_site_gen::ssot::DIGITAL_MINDS_EN),
        ("chronicle/index.md", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_EN, nhl_site_gen::ssot::DIGITAL_MINDS_EN),
        ("llms.txt", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_EN, nhl_site_gen::ssot::DIGITAL_MINDS_EN),
        ("llms-full.txt", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_EN, nhl_site_gen::ssot::DIGITAL_MINDS_EN),
        ("th/index.md", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_TH, nhl_site_gen::ssot::DIGITAL_MINDS_TH),
        ("th/chronicle/index.md", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_TH, nhl_site_gen::ssot::DIGITAL_MINDS_TH),
        ("zh/index.md", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_ZH, nhl_site_gen::ssot::DIGITAL_MINDS_ZH),
        ("zh/chronicle/index.md", nhl_site_gen::ssot::LAB_TOPOLOGY_SHORT_ZH, nhl_site_gen::ssot::DIGITAL_MINDS_ZH),
    ] {
        let doc = read_utf8(&root.join(rel))?;
        assert!(
            doc.contains(expected_topo),
            "Missing SSOT LAB_TOPOLOGY_SHORT token '{expected_topo}' in {rel}"
        );
        assert!(
            doc.contains(expected_term),
            "Missing SSOT DIGITAL_MINDS token '{expected_term}' in {rel}"
        );
    }

    // Zero False-Green & trilingual contextual separation boundary:
    // External market critiques and adversarial gaming patches keep 'AI' distinct from 'Digital Minds'.
    let en_chr = read_utf8(&root.join("chronicle/index.html"))?;
    assert!(
        en_chr.contains("Modern AI products")
            && en_chr.contains("never a claim that today’s software possesses consciousness"),
        "EN Chronicle must keep external AI critique & Zero False-Green disclaimer intact"
    );
    let th_chr = read_utf8(&root.join("th/chronicle/index.html"))?;
    assert!(
        th_chr.contains("อุตสาหกรรม AI ยุคปัจจุบัน")
            && th_chr.contains("มิใช่การอ้างว่าซอฟต์แวร์ปัจจุบันมีจิตสำนึกแล้ว"),
        "TH Chronicle must keep external AI critique & Zero False-Green disclaimer intact"
    );
    let zh_chr = read_utf8(&root.join("zh/chronicle/index.html"))?;
    assert!(
        zh_chr.contains("当下主流 AI 产品")
            && zh_chr.contains("绝非宣称当今软件已拥有意识"),
        "ZH Chronicle must keep external AI critique & Zero False-Green disclaimer intact"
    );

    let en_home = read_utf8(&root.join("index.html"))?;
    assert!(
        en_home.contains("AI Lab Claim") && en_home.contains("AI Patch in Prod (BLOCKED)"),
        "EN Home adversarial gaming labels must keep 'AI' distinct from 'Digital Minds'"
    );
    let th_home = read_utf8(&root.join("th/index.html"))?;
    assert!(
        th_home.contains("AI โชว์ผลลวงในแล็บ") && th_home.contains(nhl_site_gen::ssot::DIGITAL_MINDS_TH),
        "TH Home must preserve 'AI' gaming label alongside Thai DIGITAL_MINDS_TH"
    );
    let zh_home = read_utf8(&root.join("zh/index.html"))?;
    assert!(
        zh_home.contains("AI 实验室声称加速") && zh_home.contains(nhl_site_gen::ssot::LAB_MINDS_ZH_SHORT),
        "ZH Home must preserve 'AI' gaming label alongside Chinese LAB_MINDS_ZH_SHORT"
    );
    Ok(())
}
