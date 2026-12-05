// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Pure-Path Sovereign V-Prism (`1 · 6 · 1`) brand pack parity and negative-guard integration tests.

#![forbid(unsafe_code)]

use std::error::Error;

use nhl_site_gen::svg_vprism::{
    VPRISM_CORE_R, VPRISM_CROWN_R, VPRISM_FAVICON_16_PATH_D, VPRISM_FILLET_R, VPRISM_KEYSTONE_R,
    VPRISM_LIMB_R_RANGE, VPRISM_MASTER_PATH_D, VPRISM_OPTICAL_MARGIN, VPRISM_ORBIT_R,
    VPRISM_RING_WALL,
};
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

    let en_home = read_utf8(&root.join("index.html"))?;
    assert!(en_home.contains("class=\"hero-topology-link\" href=\"/chronicle/#why-nohuman\""));
    let th_home = read_utf8(&root.join("th/index.html"))?;
    assert!(th_home.contains("class=\"hero-topology-link\" href=\"/th/chronicle/#why-nohuman\""));
    let zh_home = read_utf8(&root.join("zh/index.html"))?;
    assert!(zh_home.contains("class=\"hero-topology-link\" href=\"/zh/chronicle/#why-nohuman\""));

    let en_margin_hdr = format!("I · BOUNDED RING ({VPRISM_OPTICAL_MARGIN} PX MARGIN)");
    let th_margin_hdr = format!("I · วงแหวนปิดคุมขอบเขต (ระยะห่าง {VPRISM_OPTICAL_MARGIN} PX)");
    let zh_margin_hdr = format!("I · 闭合受界环（{VPRISM_OPTICAL_MARGIN} PX 光学余量）");
    let md_margin_tok = format!("{VPRISM_OPTICAL_MARGIN} px");

    let en_chr = read_utf8(&root.join("chronicle/index.html"))?;
    assert!(en_chr.contains("class=\"vprism-geometry-grid\""));
    assert!(en_chr.contains("GEOMETRIC RATIONALE // THREE STRUCTURAL INVARIANTS"));
    assert!(en_chr.contains(&en_margin_hdr));
    assert!(en_chr.contains("II · V-PRISM CONVERGENCE (KEYSTONE SIEVE)"));
    assert!(en_chr.contains("III · PURE-PATH CRAFT (0 MASK · NYQUIST 16PX)"));
    assert!(!en_chr.contains("style=\""));

    let th_chr = read_utf8(&root.join("th/chronicle/index.html"))?;
    assert!(th_chr.contains("class=\"vprism-geometry-grid\""));
    assert!(th_chr.contains("ปรัชญาเรขาคณิต // กฎการออกแบบ 3 แกนหลัก"));
    assert!(th_chr.contains(&th_margin_hdr));
    assert!(th_chr.contains("II · คานรวมแสงรูปตัว V ผ่านแกนกลาง (SPLIT-TRUST)"));
    assert!(th_chr.contains("III · เส้น Compound Path เดียวจบ (ไร้ MASK/STROKE)"));
    assert!(!th_chr.contains("style=\""));

    let zh_chr = read_utf8(&root.join("zh/chronicle/index.html"))?;
    assert!(zh_chr.contains("class=\"vprism-geometry-grid\""));
    assert!(zh_chr.contains("几何设计哲学 // 三项结构不变量"));
    assert!(zh_chr.contains(&zh_margin_hdr));
    assert!(zh_chr.contains("II · V 形棱镜汇聚（分权筛网）"));
    assert!(zh_chr.contains("III · 纯复合路径工艺（0 遮罩 · NYQUIST 16PX）"));
    assert!(!zh_chr.contains("style=\""));

    for rel_md in [
        "llms.txt",
        "llms-full.txt",
        "chronicle/index.md",
        "th/chronicle/index.md",
        "zh/chronicle/index.md",
    ] {
        let md = read_utf8(&root.join(rel_md))?;
        assert!(md.contains("V-Prism"), "Missing V-Prism rationale in {rel_md}");
        assert!(
            md.contains(&md_margin_tok),
            "Missing {md_margin_tok} margin invariant in {rel_md}"
        );
        assert!(md.contains("Nyquist"), "Missing Nyquist 16x16 invariant in {rel_md}");
    }

    let ssot_numerics = [
        VPRISM_CROWN_R,
        VPRISM_CORE_R,
        VPRISM_LIMB_R_RANGE,
        VPRISM_KEYSTONE_R,
        VPRISM_ORBIT_R,
        VPRISM_RING_WALL,
        VPRISM_OPTICAL_MARGIN,
        VPRISM_FILLET_R,
    ];
    let en_chr_md = read_utf8(&root.join("chronicle/index.md"))?;
    let th_chr_md = read_utf8(&root.join("th/chronicle/index.md"))?;
    let zh_chr_md = read_utf8(&root.join("zh/chronicle/index.md"))?;
    for (doc_name, doc) in [
        ("chronicle/index.html", &en_chr),
        ("th/chronicle/index.html", &th_chr),
        ("zh/chronicle/index.html", &zh_chr),
        ("chronicle/index.md", &en_chr_md),
        ("th/chronicle/index.md", &th_chr_md),
        ("zh/chronicle/index.md", &zh_chr_md),
    ] {
        for num in ssot_numerics {
            assert!(doc.contains(num), "Missing SSOT geometry numeric {num} in {doc_name}");
        }
    }

    let legacy_vitruvian_prefixes = [
        "c95e9d73", "900a636c", "8263ae54", "a94a4512", "6b78bee3", "c1bf4218",
    ];
    for rel_bin in [
        "assets/brand/logo-mark-512.png",
        "assets/brand/favicon-64.png",
        "assets/brand/apple-touch-icon.png",
        "assets/brand/logo-light.webp",
        "assets/brand/logo-dark.webp",
        "assets/og-card.png",
    ] {
        let raw = std::fs::read(root.join(rel_bin))?;
        let digest = nhl_site_gen::sha256_manifest::sha256_hex(&raw);
        for old in legacy_vitruvian_prefixes {
            assert!(
                !digest.starts_with(old),
                "Legacy Vitruvian raster hash {old} leaked in {rel_bin}"
            );
        }
    }
    Ok(())
}
