// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Dossier #02, Tier-1 public repo link (`hopper-nvfp4-moe-bench`), and `<=1.25%` cross-corpus PPL gate parity tests.

#![forbid(unsafe_code)]

use std::error::Error;

use nhl_site_gen::ssot::{
    BENCH_DFLASH2_LAT_CUT_PCT, BENCH_DFLASH2_MERGE_SPEEDUP, BENCH_DFLASH2_SPEEDUP,
    BENCH_PPL_GATE_PCT, BENCH_REPO_URL, SGLANG_PR_55424_TAG, SGLANG_PR_55424_URL,
    SGLANG_PR_55476_TAG, SGLANG_PR_55476_URL,
};
use nhl_site_gen::{read_utf8, repo_root};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn test_dossier02_repo_links_and_cross_corpus_ppl_gate_parity() -> TestResult {
    let root = repo_root();

    for home_rel in ["index.html", "th/index.html", "zh/index.html"] {
        let page = read_utf8(&root.join(home_rel))?;
        assert!(page.contains(BENCH_REPO_URL), "Missing BENCH_REPO_URL in {home_rel}");
        assert!(page.contains("&lt;=1.25%"), "Missing <=1.25% gate in {home_rel}");
        assert!(!page.contains("&lt;=1.0%"), "Stale <=1.0% gate in {home_rel}");
    }

    for dossier_rel in [
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.html",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.html",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/index.html",
    ] {
        let dpage = read_utf8(&root.join(dossier_rel))?;
        assert!(dpage.contains(BENCH_REPO_URL), "Missing BENCH_REPO_URL in {dossier_rel}");
        assert!(dpage.contains("verify_silicon_receipt.py"), "Missing receipt verifier in {dossier_rel}");
        assert!(dpage.contains("1.25%"), "Missing 1.25% gate in {dossier_rel}");
        assert!(!dpage.contains("&lt;= 1.0%"), "Stale <= 1.0% in {dossier_rel}");
        assert!(!dpage.contains("&lt;=1.0%"), "Stale <=1.0% in {dossier_rel}");
    }

    let llms = read_utf8(&root.join("llms.txt"))?;
    assert!(llms.contains(BENCH_REPO_URL), "Missing BENCH_REPO_URL in llms.txt");
    assert!(llms.contains(BENCH_PPL_GATE_PCT), "Missing BENCH_PPL_GATE_PCT in llms.txt");
    assert!(!llms.contains("<=1.0%"), "Stale <=1.0% in llms.txt");

    for svg_rel in ["assets/nvfp4-sm90-pareto.svg", "assets/nvfp4-sm90-pareto-dark.svg"] {
        let svg = read_utf8(&root.join(svg_rel))?;
        assert!(svg.contains("1.25% CROSS-CORPUS PPL GATE"), "Missing 1.25% gate in {svg_rel}");
        assert!(svg.contains("PASSES &lt;=1.25%"), "Missing Gen 4 <=1.25% badge in {svg_rel}");
        assert!(!svg.contains("PASSES &lt;=1%"), "Stale <=1% badge in {svg_rel}");
    }
    Ok(())
}

#[test]
fn test_sglang_pr_55424_canonical_links_and_geo_parity() -> TestResult {
    let root = repo_root();

    for home_rel in ["index.html", "th/index.html", "zh/index.html"] {
        let page = read_utf8(&root.join(home_rel))?;
        assert!(
            page.contains(SGLANG_PR_55424_URL),
            "Missing SGLANG_PR_55424_URL in {home_rel}"
        );
        assert!(
            page.contains(SGLANG_PR_55424_TAG),
            "Missing SGLANG_PR_55424_TAG in {home_rel}"
        );
        assert!(
            page.contains("PR #55424 ↗"),
            "Missing PR #55424 pill link in {home_rel}"
        );
        assert!(
            !page.contains("moe_align &amp; silu_and_mul <span class=\"ep-tag is-rnd\">"),
            "Stale unlinked UPSTREAM PR TRACK row for moe_align in {home_rel}"
        );
        assert!(
            !page.contains("SGLANG PR #55424 · OPEN"),
            "Mutable PR lifecycle tag ('OPEN') must not be hardcoded into static {home_rel}"
        );
    }

    for geo_rel in ["index.md", "th/index.md", "zh/index.md", "llms.txt", "llms-full.txt"] {
        let doc = read_utf8(&root.join(geo_rel))?;
        assert!(
            doc.contains(SGLANG_PR_55424_URL),
            "Missing SGLANG_PR_55424_URL in {geo_rel}"
        );
        assert!(
            !doc.contains("(#55424, Open)") && !doc.contains("PR #55424](https://github.com/sgl-project/sglang/pull/55424), open)"),
            "Mutable PR lifecycle status must not be hardcoded into static {geo_rel}"
        );
    }
    Ok(())
}

#[test]
fn test_sglang_pr_55476_canonical_links_and_geo_parity() -> TestResult {
    let root = repo_root();

    for home_rel in ["index.html", "th/index.html", "zh/index.html"] {
        let page = read_utf8(&root.join(home_rel))?;
        assert!(
            page.contains(SGLANG_PR_55476_URL),
            "Missing SGLANG_PR_55476_URL in {home_rel}"
        );
        assert!(
            page.contains(SGLANG_PR_55476_TAG),
            "Missing SGLANG_PR_55476_TAG in {home_rel}"
        );
        assert!(
            page.contains("PR #55476 ↗"),
            "Missing PR #55476 pill link in {home_rel}"
        );
        assert!(
            page.contains(BENCH_DFLASH2_LAT_CUT_PCT)
                && page.contains(BENCH_DFLASH2_SPEEDUP)
                && page.contains(BENCH_DFLASH2_MERGE_SPEEDUP),
            "Missing verified DFlash2 PR #55476 metrics in {home_rel}"
        );
        assert!(
            !page.contains("dflash2-lattice-selector <span class=\"ep-tag is-rnd\">"),
            "Stale unlinked UPSTREAM PR TRACK row for dflash2-lattice-selector in {home_rel}"
        );
        assert!(
            !page.contains("UPSTREAM PR TRACK"),
            "Stale UPSTREAM PR TRACK placeholder tag must not remain in {home_rel}"
        );
        assert!(
            !page.contains("+19.5%"),
            "Stale unverified +19.5% placeholder must not remain in {home_rel}"
        );
        for forbidden_status in [
            "SGLANG PR #55476 · OPEN",
            "SGLANG PR #55476 · MERGED",
            "SGLANG PR #55476 · CLOSED",
            "SGLANG PR #55476 · DRAFT",
        ] {
            assert!(
                !page.contains(forbidden_status),
                "Mutable PR lifecycle tag ('{forbidden_status}') must not be hardcoded into static {home_rel}"
            );
        }
    }

    for geo_rel in ["index.md", "th/index.md", "zh/index.md", "llms.txt", "llms-full.txt", "README.md"] {
        let doc = read_utf8(&root.join(geo_rel))?;
        assert!(
            doc.contains(SGLANG_PR_55476_URL),
            "Missing SGLANG_PR_55476_URL in {geo_rel}"
        );
        assert!(
            doc.contains(BENCH_DFLASH2_LAT_CUT_PCT) && doc.contains(BENCH_DFLASH2_SPEEDUP),
            "Missing verified DFlash2 PR #55476 metrics in {geo_rel}"
        );
        assert!(
            !doc.contains("+19.5%"),
            "Stale unverified +19.5% placeholder must not remain in {geo_rel}"
        );
        for forbidden_status in [
            "(#55476, Open)",
            "(#55476, Merged)",
            "(#55476, Closed)",
            "(#55476, Draft)",
            "PR #55476](https://github.com/sgl-project/sglang/pull/55476), open)",
            "PR #55476](https://github.com/sgl-project/sglang/pull/55476), merged)",
            "PR #55476](https://github.com/sgl-project/sglang/pull/55476), closed)",
            "PR #55476](https://github.com/sgl-project/sglang/pull/55476), draft)",
        ] {
            assert!(
                !doc.contains(forbidden_status),
                "Mutable PR lifecycle status ('{forbidden_status}') must not be hardcoded into static {geo_rel}"
            );
        }
    }

    // Verify MANIFEST.sha256 seals every PR #55476-updated artifact with live matching SHA-256 digests.
    let manifest = read_utf8(&root.join("MANIFEST.sha256"))?;
    for sealed_rel in [
        "index.html",
        "th/index.html",
        "zh/index.html",
        "index.md",
        "th/index.md",
        "zh/index.md",
        "llms.txt",
        "llms-full.txt",
    ] {
        let raw = std::fs::read(root.join(sealed_rel))?;
        let digest = nhl_site_gen::sha256_manifest::sha256_hex(&raw);
        let expected_line = format!("{digest}  {sealed_rel}");
        assert!(
            manifest.lines().any(|line| line == expected_line),
            "MANIFEST.sha256 missing fresh SHA-256 entry for {sealed_rel}"
        );
    }
    Ok(())
}
