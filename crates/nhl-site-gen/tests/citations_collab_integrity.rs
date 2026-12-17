// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Academic citation (Google Scholar Highwire Press meta tags + BibTeX `@techreport`) and
//! Research Collaboration Scope (`#collaborate`) end-to-end integrity verification.

#![forbid(unsafe_code)]

use std::error::Error;

use nhl_site_gen::{read_utf8, repo_root};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn test_scholar_meta_bibtex_citations_and_collab_scope() -> TestResult {
    let root = repo_root();

    // 1. Every Research Dossier (EN + TH + ZH: #01, #02, #03) must emit complete Highwire Press
    //    Google Scholar meta tags, Schema.org identifier, TOC anchor, and copyable BibTeX @techreport.
    for post in &nhl_site_gen::posts_catalog::POSTS {
        let scholar_date = post.published_date.replace('-', "/");
        for (lang, scholar_lang, route) in [
            ("en", "en", &post.route_en),
            ("th", "th", &post.route_th),
            ("zh-Hans", "zh", &post.route_zh),
        ] {
            let html_rel = format!("{}index.html", route.canonical_path.trim_start_matches('/'));
            let html = read_utf8(&root.join(&html_rel))?;
            let expected_url =
                format!("{}{}", nhl_site_gen::ssot::CANONICAL_ORIGIN, route.canonical_path);
            let expected_title = nhl_site_gen::markdown::html_escape(
                nhl_site_gen::citations::post_citation_title(post, lang),
            );
            let expected_key = match lang {
                "th" => format!("{}_th", post.bibtex_key),
                "zh-Hans" => format!("{}_zh", post.bibtex_key),
                _ => post.bibtex_key.to_string(),
            };

            assert!(
                html.contains(&format!("<meta name=\"citation_title\" content=\"{expected_title}\"/>")),
                "Missing/mismatched citation_title in {html_rel}"
            );
            assert!(
                html.contains(&format!(
                    "<meta name=\"citation_author\" content=\"{}\"/>",
                    nhl_site_gen::ssot::SITE_NAME
                )),
                "Missing citation_author in {html_rel}"
            );
            assert!(
                html.contains(&format!(
                    "<meta name=\"citation_publication_date\" content=\"{scholar_date}\"/>"
                )),
                "Missing citation_publication_date in {html_rel}"
            );
            assert!(
                html.contains(&format!(
                    "<meta name=\"citation_technical_report_number\" content=\"{}\"/>",
                    post.report_number
                )),
                "Missing citation_technical_report_number in {html_rel}"
            );
            assert!(
                html.contains(&format!(
                    "<meta name=\"citation_technical_report_institution\" content=\"{}\"/>",
                    nhl_site_gen::ssot::SITE_NAME
                )),
                "Missing citation_technical_report_institution in {html_rel}"
            );
            assert!(
                html.contains(&format!(
                    "<meta name=\"citation_language\" content=\"{scholar_lang}\"/>"
                )),
                "Missing citation_language in {html_rel}"
            );
            assert!(
                html.contains(&format!(
                    "<meta name=\"citation_public_url\" content=\"{expected_url}\"/>"
                )),
                "Missing citation_public_url in {html_rel}"
            );
            assert!(
                html.contains(&format!("\"identifier\":\"{}\"", post.report_number)),
                "Missing TechArticle JSON-LD identifier in {html_rel}"
            );
            assert!(html.contains("id=\"how-to-cite\""), "Missing #how-to-cite section in {html_rel}");
            assert!(html.contains("href=\"#how-to-cite\""), "Missing #how-to-cite TOC link in {html_rel}");
            assert!(html.contains("class=\"language-bibtex\""), "Missing BibTeX code block in {html_rel}");
            assert!(
                html.contains(&format!("@techreport{{{expected_key},")),
                "Missing BibTeX @techreport key {expected_key} in {html_rel}"
            );
            assert!(
                html.contains("class=\"pill-btn cite-copy-btn\" type=\"button\" data-copy"),
                "Missing Strict-CSP BibTeX copy button in {html_rel}"
            );

            let md_rel = route.md_path.trim_start_matches('/');
            let md_txt = read_utf8(&root.join(md_rel))?;
            let expected_bib = nhl_site_gen::citations::build_post_bibtex(post, lang);
            assert!(
                md_txt.contains(&expected_bib),
                "Markdown mirror {md_rel} missing SSOT BibTeX block"
            );
        }
    }

    // Dossier #01 BibTeX must properly escape LaTeX $ and % tokens inside HTML and Markdown.
    let p1_html = read_utf8(&root.join("posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.html"))?;
    assert!(p1_html.contains(r"\$0.14"), "Dossier #01 BibTeX missing escaped \\$0.14");
    assert!(p1_html.contains(r"+28\%"), "Dossier #01 BibTeX missing escaped +28\\%");

    // 2. Negative guard: non-dossier pages must NEVER emit Google Scholar citation_* tags.
    for non_dossier in [
        "index.html",
        "th/index.html",
        "zh/index.html",
        "posts/index.html",
        "th/posts/index.html",
        "zh/posts/index.html",
        "chronicle/index.html",
        "th/chronicle/index.html",
        "zh/chronicle/index.html",
        "security/index.html",
        "th/security/index.html",
        "zh/security/index.html",
        "audit/index.html",
        "th/audit/index.html",
        "zh/audit/index.html",
        "404.html",
    ] {
        let html = read_utf8(&root.join(non_dossier))?;
        assert!(
            !html.contains("name=\"citation_title\"")
                && !html.contains("name=\"citation_technical_report_number\""),
            "Non-dossier page {non_dossier} must not emit Google Scholar citation_* meta tags"
        );
    }

    // 3. Collaboration Scope (#collaborate) parity across Home HTML, Home Markdown, and llms.txt.
    let en_home = read_utf8(&root.join("index.html"))?;
    let th_home = read_utf8(&root.join("th/index.html"))?;
    let zh_home = read_utf8(&root.join("zh/index.html"))?;
    let en_md = read_utf8(&root.join("index.md"))?;
    let th_md = read_utf8(&root.join("th/index.md"))?;
    let zh_md = read_utf8(&root.join("zh/index.md"))?;
    let llms = read_utf8(&root.join("llms.txt"))?;
    let llms_full = read_utf8(&root.join("llms-full.txt"))?;

    assert!(en_home.contains("id=\"collaborate\""), "Missing #collaborate on EN home");
    assert!(th_home.contains("id=\"collaborate\""), "Missing #collaborate on TH home");
    assert!(zh_home.contains("id=\"collaborate\""), "Missing #collaborate on ZH home");
    assert_eq!(nhl_site_gen::ssot::COLLAB_TRACKS.len(), 4, "COLLAB_TRACKS must have 4 tracks");
    assert_eq!(nhl_site_gen::ssot::COPOC_STEPS.len(), 3, "COPOC_STEPS must have 3 steps");
    assert!(en_home.contains(&nhl_site_gen::markdown::html_escape(nhl_site_gen::ssot::COLLAB_BOUNDARY_EN)));
    assert!(th_home.contains(&nhl_site_gen::markdown::html_escape(nhl_site_gen::ssot::COLLAB_BOUNDARY_TH)));
    assert!(zh_home.contains(&nhl_site_gen::markdown::html_escape(nhl_site_gen::ssot::COLLAB_BOUNDARY_ZH)));
    assert!(en_md.contains(nhl_site_gen::ssot::COLLAB_BOUNDARY_EN));
    assert!(th_md.contains(nhl_site_gen::ssot::COLLAB_BOUNDARY_TH));
    assert!(zh_md.contains(nhl_site_gen::ssot::COLLAB_BOUNDARY_ZH));
    assert!(llms.contains(nhl_site_gen::ssot::COLLAB_BOUNDARY_EN));
    assert!(en_home.contains("01 // MODEL HYGIENE &amp; THAI EVAL"));
    assert!(en_home.contains("04 // SCOPED CO-POC"));
    assert!(en_home.contains("staff augmentation"));
    assert!(en_home.contains("24×7 enterprise production SLAs"));
    assert!(en_home.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_KICKER));
    assert!(th_home.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_KICKER));
    assert!(zh_home.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_KICKER));
    assert!(en_home.contains(&nhl_site_gen::markdown::html_escape(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_EN)));
    assert!(th_home.contains(&nhl_site_gen::markdown::html_escape(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_TH)));
    assert!(zh_home.contains(&nhl_site_gen::markdown::html_escape(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_ZH)));
    assert!(en_md.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_EN));
    assert!(th_md.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_TH));
    assert!(zh_md.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_ZH));
    assert!(llms.contains(nhl_site_gen::ssot::COPOC_PROTOCOL_TITLE_EN));

    for tr in &nhl_site_gen::ssot::COLLAB_TRACKS {
        assert!(
            en_home.contains(&nhl_site_gen::markdown::html_escape(tr.tag))
                && en_home.contains(&nhl_site_gen::markdown::html_escape(tr.title_en))
                && en_home.contains(&nhl_site_gen::markdown::html_escape(tr.body_en))
        );
        assert!(
            th_home.contains(&nhl_site_gen::markdown::html_escape(tr.tag))
                && th_home.contains(&nhl_site_gen::markdown::html_escape(tr.title_th))
                && th_home.contains(&nhl_site_gen::markdown::html_escape(tr.body_th))
        );
        assert!(
            zh_home.contains(&nhl_site_gen::markdown::html_escape(tr.tag))
                && zh_home.contains(&nhl_site_gen::markdown::html_escape(tr.title_zh))
                && zh_home.contains(&nhl_site_gen::markdown::html_escape(tr.body_zh))
        );
        assert!(en_md.contains(tr.tag) && en_md.contains(tr.title_en) && en_md.contains(tr.body_en));
        assert!(th_md.contains(tr.tag) && th_md.contains(tr.title_th) && th_md.contains(tr.body_th));
        assert!(zh_md.contains(tr.tag) && zh_md.contains(tr.title_zh) && zh_md.contains(tr.body_zh));
        assert!(llms.contains(tr.tag) && llms.contains(tr.title_en) && llms.contains(tr.body_en));
    }

    for step in &nhl_site_gen::ssot::COPOC_STEPS {
        assert!(
            en_home.contains(&nhl_site_gen::markdown::html_escape(step.tag))
                && en_home.contains(&nhl_site_gen::markdown::html_escape(step.phase_en))
                && en_home.contains(&nhl_site_gen::markdown::html_escape(step.body_en))
        );
        assert!(
            th_home.contains(&nhl_site_gen::markdown::html_escape(step.tag))
                && th_home.contains(&nhl_site_gen::markdown::html_escape(step.phase_th))
                && th_home.contains(&nhl_site_gen::markdown::html_escape(step.body_th))
        );
        assert!(
            zh_home.contains(&nhl_site_gen::markdown::html_escape(step.tag))
                && zh_home.contains(&nhl_site_gen::markdown::html_escape(step.phase_zh))
                && zh_home.contains(&nhl_site_gen::markdown::html_escape(step.body_zh))
        );
        assert!(en_md.contains(step.phase_en) && en_md.contains(step.body_en));
        assert!(th_md.contains(step.phase_th) && th_md.contains(step.body_th));
        assert!(zh_md.contains(step.phase_zh) && zh_md.contains(step.body_zh));
        assert!(llms.contains(step.phase_en) && llms.contains(step.body_en));
    }

    for doc in [&en_home, &th_home, &zh_home, &en_md, &th_md, &zh_md, &llms] {
        assert!(doc.contains(nhl_site_gen::ssot::CONTACT_EMAIL));
        assert!(doc.contains(nhl_site_gen::ssot::SECURITY_EMAIL));
    }

    let css = read_utf8(&root.join("style.css"))?;
    assert!(css.contains(".collab-grid {\n  display: grid;\n  grid-template-columns: repeat(2, minmax(0, 1fr));"));
    assert!(css.contains(".collab-copoc-grid {\n  list-style: none;\n  margin: 0;\n  padding: 0;\n  display: grid;\n  grid-template-columns: repeat(3, minmax(0, 1fr));"));

    let forbidden_ai_domain = ["nohumanlab", "ai"].join(".");
    let mut public_docs: Vec<std::path::PathBuf> = vec![
        root.join("llms.txt"),
        root.join("llms-full.txt"),
        root.join("style.css"),
        root.join("README.md"),
    ];
    nhl_site_gen::collect_files_by_ext(&root, "html", &mut public_docs)?;
    nhl_site_gen::collect_files_by_ext(&root, "md", &mut public_docs)?;
    for path in &public_docs {
        let doc = read_utf8(path)?;
        assert!(
            !doc.to_ascii_lowercase().contains(&forbidden_ai_domain),
            "Forbidden .ai domain leaked into {}",
            path.display()
        );
    }
    assert!(llms_full.contains("@techreport{nohumanlab2026lean4_trust_zero,"));
    assert!(llms_full.contains("@techreport{nohumanlab2026lean4_trust_zero_th,"));
    assert!(llms_full.contains("@techreport{nohumanlab2026lean4_trust_zero_zh,"));
    Ok(())
}
