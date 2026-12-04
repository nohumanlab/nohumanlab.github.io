// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Dossier #02, Tier-1 public repo link (`hopper-nvfp4-moe-bench`), and `<=1.25%` cross-corpus PPL gate parity tests.

#![forbid(unsafe_code)]

use std::error::Error;

use nhl_site_gen::ssot::{BENCH_PPL_GATE_PCT, BENCH_REPO_URL};
use nhl_site_gen::{read_utf8, repo_root};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn test_dossier02_repo_links_and_cross_corpus_ppl_gate_parity() -> TestResult {
    let root = repo_root();

    for home_rel in ["index.html", "th/index.html"] {
        let page = read_utf8(&root.join(home_rel))?;
        assert!(page.contains(BENCH_REPO_URL), "Missing BENCH_REPO_URL in {home_rel}");
        assert!(page.contains("&lt;=1.25%"), "Missing <=1.25% gate in {home_rel}");
        assert!(!page.contains("&lt;=1.0%"), "Stale <=1.0% gate in {home_rel}");
    }

    for dossier_rel in [
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.html",
        "posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.html",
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
