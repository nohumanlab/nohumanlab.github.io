// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Pure-Path Sovereign V-Prism (`1 · 6 · 1`) brand pack parity and negative-guard integration tests.

#![forbid(unsafe_code)]

use std::error::Error;

use nhl_site_gen::svg_vprism::{VPRISM_FAVICON_16_PATH_D, VPRISM_MASTER_PATH_D};
use nhl_site_gen::{read_utf8, repo_root};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn test_vprism_brand_assets_match_ssot_and_forbid_raster_or_mask() -> TestResult {
    let root = repo_root();

    let fav_svg = read_utf8(&root.join("favicon.svg"))?;
    assert!(fav_svg.contains(VPRISM_FAVICON_16_PATH_D));
    assert!(fav_svg.contains("fill-rule=\"evenodd\""));
    assert!(fav_svg.len() < 2_500, "favicon.svg exceeded 2.5KB budget: {}B", fav_svg.len());
    assert!(!fav_svg.contains("data:image/"));
    assert!(!fav_svg.contains("<image"));
    assert!(!fav_svg.contains("<mask"));
    assert!(!fav_svg.contains("stroke="));

    let og_svg = read_utf8(&root.join("assets/og-card.svg"))?;
    assert!(og_svg.contains(VPRISM_MASTER_PATH_D));
    assert!(!og_svg.contains("data:image/"));
    assert!(!og_svg.contains("<image"));
    assert!(!og_svg.contains("<mask"));

    for rel_mark in [
        "assets/brand/nohumanlab-mark-currentColor.svg",
        "assets/brand/nohumanlab-mark-obsidian.svg",
        "assets/brand/nohumanlab-mark-light.svg",
    ] {
        let mtxt = read_utf8(&root.join(rel_mark))?;
        assert!(mtxt.contains(VPRISM_MASTER_PATH_D), "SSOT path drift in {rel_mark}");
        assert!(mtxt.contains("fill-rule=\"evenodd\""), "Missing evenodd rule in {rel_mark}");
        assert!(!mtxt.contains("<mask"), "Forbidden <mask> in {rel_mark}");
        assert!(!mtxt.contains("stroke="), "Forbidden stroke= in {rel_mark}");
        assert!(!mtxt.contains("data:image/"), "Forbidden raster data URI in {rel_mark}");
    }

    let fav16_txt = read_utf8(&root.join("assets/brand/nohumanlab-favicon-16.svg"))?;
    assert!(fav16_txt.contains(VPRISM_FAVICON_16_PATH_D));
    assert!(!fav16_txt.contains("<mask"));
    assert!(!fav16_txt.contains("stroke="));

    let err_page = read_utf8(&root.join("404.html"))?;
    assert!(err_page.contains("class=\"brand-logo-svg\""));
    assert!(!err_page.contains("vprism-topology-card"));
    Ok(())
}
