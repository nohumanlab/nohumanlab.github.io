// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! AI Search / GEO Markdown emitter: `/llms.txt`, `/llms-full.txt`, and per-page Markdown mirrors.

use crate::posts_catalog::{
    build_post_bibtex, PostEntry, POSTS, POSTS_INDEX_EN_PATH, POSTS_INDEX_TH_PATH,
    POSTS_INDEX_ZH_PATH, ROUTE_POSTS_EN, ROUTE_POSTS_TH, ROUTE_POSTS_ZH,
};
use crate::ssot::{
    SiteLang, SiteRoute, APEX_URL, BENCH_DFLASH2_LAT_CUT_PCT, BENCH_DFLASH2_MERGE_SPEEDUP,
    BENCH_DFLASH2_SPEEDUP, BENCH_GATE_TAG, BENCH_H200_PROOF, BENCH_LEAN0_PROOFS,
    BENCH_LEAN_PROVED_PCT, BENCH_LEAN_TAG, BENCH_MOE_LAT_CUT_PCT, BENCH_PPL_GATE_PCT,
    BENCH_REPO_URL, BENCH_SCOPE_MOE, BENCH_SCOPE_VRAM_M, BENCH_SEALED_TRUTHS, BENCH_SM90_TAG,
    BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_PCT, BENCH_VRAM_TAG, CANONICAL_ORIGIN,
    CHRONICLE_PUBLISHED_DATE, COLLAB_BOUNDARY_EN, COLLAB_BOUNDARY_TH, COLLAB_BOUNDARY_ZH,
    COLLAB_TRACKS, CONTACT_EMAIL, COPOC_STEPS, copoc_protocol_title, CSP_SUMMARY_DISPLAY,
    DIGITAL_MINDS_EN, DIGITAL_MINDS_TH,
    DIGITAL_MINDS_ZH, ENTITY_DISAMBIGUATION_EN, ENTITY_DISAMBIGUATION_TH, ENTITY_DISAMBIGUATION_ZH,
    FACEBOOK_PAGE_URL, GITHUB_ORG_URL, HUGGINGFACE_ORG_URL, LAB_LOCATION_EN, LAB_LOCATION_TH,
    LAB_LOCATION_ZH, LAB_MINDS_EN, LAB_MINDS_TH_SHORT, LAB_MINDS_ZH_SHORT, LAB_TOPOLOGY_SHORT_EN,
    LAB_TOPOLOGY_SHORT_TH, LAB_TOPOLOGY_SHORT_ZH, LINKEDIN_COMPANY_URL, POST_PUBLISHED_DATE,
    ROUTE_CHRONICLE_EN,
    ROUTE_CHRONICLE_TH, ROUTE_CHRONICLE_ZH, ROUTE_HOME_EN, ROUTE_HOME_TH, ROUTE_HOME_ZH,
    ROUTE_SECURITY_EN, ROUTE_SECURITY_TH, ROUTE_SECURITY_ZH, RSI_GEN0_PERF, RSI_GEN1_GATE,
    RSI_GEN2_PERF, RSI_GEN3_PERF, RSI_GEN4_PERF, SECURITY_EMAIL, SGLANG_PR_55424_URL,
    SGLANG_PR_55476_URL, SITE_LASTMOD_DATE, SITE_NAME, SITE_ROUTES, X_HANDLE, X_PROFILE_URL,
};
use crate::svg_vprism::{
    VPRISM_CORE_R, VPRISM_CROWN_R, VPRISM_FILLET_R, VPRISM_KEYSTONE_R, VPRISM_LIMB_R_RANGE,
    VPRISM_OPTICAL_MARGIN, VPRISM_ORBIT_R, VPRISM_RING_WALL,
};

pub struct LoadedPost<'a> {
    pub entry: &'a PostEntry,
    pub en_md: String,
    pub th_md: String,
    pub zh_md: String,
}

/// Appends decimal ASCII digits for `value` directly onto `out` without allocating or `Result` checks.
fn push_usize_ascii(out: &mut String, mut value: usize) {
    if value == 0 {
        out.push('0');
        return;
    }
    // 39 decimal digits accommodate up to 128-bit `usize`; `pos > 0` prevents underflow.
    let mut buf = [0u8; 39];
    let mut pos = buf.len();
    while value > 0 && pos > 0 {
        pos -= 1;
        buf[pos] = b'0' + (value % 10) as u8;
        value /= 10;
    }
    for &digit in &buf[pos..] {
        out.push(char::from(digit));
    }
}

fn build_collab_md_block(lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let track_bytes: usize = COLLAB_TRACKS
        .iter()
        .map(|tr| {
            let (t, b) = tr.text_for(site_lang);
            t.len() + tr.tag.len() + b.len() + 16
        })
        .sum();
    let step_bytes: usize = COPOC_STEPS
        .iter()
        .map(|st| {
            let (p, b) = st.text_for(site_lang);
            p.len() + b.len() + 16
        })
        .sum();
    let mut out = String::with_capacity(track_bytes + step_bytes + 512);
    for tr in &COLLAB_TRACKS {
        let (title, body) = tr.text_for(site_lang);
        out.push_str("- **");
        out.push_str(title);
        out.push_str(" (");
        out.push_str(tr.tag);
        out.push_str("):** ");
        out.push_str(body);
        out.push('\n');
    }
    let copoc_heading = copoc_protocol_title(site_lang);
    out.push_str("\n### ");
    out.push_str(copoc_heading);
    out.push_str("\n\n");
    for (idx, step) in COPOC_STEPS.iter().enumerate() {
        let (phase, body) = step.text_for(site_lang);
        push_usize_ascii(&mut out, idx + 1);
        out.push_str(". **");
        out.push_str(phase);
        out.push_str(":** ");
        out.push_str(body);
        out.push('\n');
    }
    out.push('\n');
    match site_lang {
        SiteLang::Th => {
            out.push_str("- **ขอบเขตแล็บ (`1 · 6 · 1`):** ");
            out.push_str(COLLAB_BOUNDARY_TH);
            out.push_str(" ติดต่อวิจัยและ Co-PoC: `");
            out.push_str(CONTACT_EMAIL);
            out.push_str("` · แจ้งช่องโหว่ (RFC 9116): `");
            out.push_str(SECURITY_EMAIL);
            out.push_str("`.\n");
        }
        SiteLang::Zh => {
            out.push_str("- **实验室边界 (`1 · 6 · 1`):** ");
            out.push_str(COLLAB_BOUNDARY_ZH);
            out.push_str("科研与联合 PoC 联系：`");
            out.push_str(CONTACT_EMAIL);
            out.push_str("` · 安全披露（RFC 9116）：`");
            out.push_str(SECURITY_EMAIL);
            out.push_str("`。\n");
        }
        SiteLang::En => {
            out.push_str("- **Lab Boundary (`1 · 6 · 1`):** ");
            out.push_str(COLLAB_BOUNDARY_EN);
            out.push_str(" Research / Co-PoC contact: `");
            out.push_str(CONTACT_EMAIL);
            out.push_str("` · Security (RFC 9116): `");
            out.push_str(SECURITY_EMAIL);
            out.push_str("`.\n");
        }
    }
    out
}

fn format_optional_llms_line(label: &str, url: Option<&str>) -> String {
    match url {
        Some(u) => format!("- {label}: {u}\n"),
        None => String::new(),
    }
}

/// Emits `/llms.txt` following the llmstxt.org convention with positive entity disambiguation,
/// verified benchmark SSOT figures, and trilingual Markdown mirror links for every registered route.
pub fn build_llms_txt() -> String {
    let hf_line = format_optional_llms_line("Hugging Face Organization", HUGGINGFACE_ORG_URL);
    let li_line = format_optional_llms_line("LinkedIn", LINKEDIN_COMPANY_URL);
    let fb_line = format_optional_llms_line("Facebook", FACEBOOK_PAGE_URL);
    let x_line = match (X_PROFILE_URL, X_HANDLE) {
        (Some(url), Some(handle)) => format!("- X (Twitter): {url} ({handle})\n"),
        (Some(url), None) => format!("- X (Twitter): {url}\n"),
        _ => String::new(),
    };
    let mut en_posts_block = String::new();
    let mut th_posts_block = String::new();
    let mut zh_posts_block = String::new();
    let collab_block = build_collab_md_block("en");
    for post in &POSTS {
        en_posts_block.push_str(&format!(
            "- [Dossier {}: {}]({CANONICAL_ORIGIN}{}) ([HTML]({CANONICAL_ORIGIN}{})): {}\n",
            post.dossier_code,
            post.card_title_en,
            post.route_en.md_path,
            post.route_en.canonical_path,
            post.summary_en,
        ));
        th_posts_block.push_str(&format!(
            "- [แฟ้มวิจัย {}: {}]({CANONICAL_ORIGIN}{}) ([HTML]({CANONICAL_ORIGIN}{})): {}\n",
            post.dossier_code,
            post.card_title_th,
            post.route_th.md_path,
            post.route_th.canonical_path,
            post.summary_th,
        ));
        zh_posts_block.push_str(&format!(
            "- [研究档案 {}: {}]({CANONICAL_ORIGIN}{}) ([HTML]({CANONICAL_ORIGIN}{})): {}\n",
            post.dossier_code,
            post.card_title_zh,
            post.route_zh.md_path,
            post.route_zh.canonical_path,
            post.summary_zh,
        ));
    }
    format!(
        "# {SITE_NAME}\n\
         \n\
         > {ENTITY_DISAMBIGUATION_EN}\n\
         >\n\
         > Canonical domain: {CANONICAL_ORIGIN}/ (singular \"NoHuman Lab\", motto: \"We do not predict the future. We author it.\").\n\
         > Location & Lab Topology (`1 · 6 · 1`): {LAB_LOCATION_EN} — {LAB_TOPOLOGY_SHORT_EN}.\n\
         > Languages: English (`/`), Thai (`/th/`), and Simplified Chinese (`/zh/`). Last updated: {SITE_LASTMOD_DATE}.\n\
         \n\
         ## Verified Quantitative Evidence (SSOT)\n\
         \n\
         - **Location & Lab Topology (`1 · 6 · 1`):** {LAB_LOCATION_EN} — {LAB_TOPOLOGY_SHORT_EN} (offline Ed25519 sign-off, 2 core cortexes + 4 hardware-isolated specialist cartridges, and non-agentic deterministic verification outside AI reach).\n\
         - **Sovereign V-Prism Mark (`1 · 6 · 1` Structural Isomorphism):** Pure compound `<path>` SVG (`0` mask, `0` stroke, `{VPRISM_OPTICAL_MARGIN} px` bounded containment margin, convergent V-prism `Rehoboam` keystone sieve, and Nyquist-tuned `16x16` favicon) mapping each of its 8 geometric nodes 1:1 to the `1 · 6 · 1` lab topology (`{CANONICAL_ORIGIN}/chronicle/#why-nohuman`).\n\
         - **SM90 Grouped MoE Speedup ({BENCH_SCOPE_MOE}):** `{BENCH_SPEEDUP_NUM}x` vs Marlin on NVIDIA H200 SXM (`{BENCH_SM90_TAG}`).\n\
         - **Peak Scratch VRAM Reduction ({BENCH_SCOPE_VRAM_M}):** `{BENCH_VRAM_CUT_PCT}` (`{BENCH_VRAM_TAG}`).\n\
         - **Cross-Silicon Outcome Gate (`$0.14`):** Caught a `-12.53%` H200 regression and `3.0 GiB` CUDA-Graph leak hidden behind a `+28.14%` H100 lab claim (`{RSI_GEN1_GATE}`).\n\
         - **Multi-Generation Bounded RSI Trajectory (H200 SXM):**\n\
         \x20 - Gen 0: `{RSI_GEN0_PERF}`\n\
         \x20 - Gen 1: `{RSI_GEN1_GATE}` (Pareto-rescued `{BENCH_VRAM_CUT_PCT}` scratch VRAM)\n\
         \x20 - Gen 2: `{RSI_GEN2_PERF}` (+0.030% Qwen3 PPL delta, 0/45 spills)\n\
         \x20 - Gen 3: `{RSI_GEN3_PERF}` (0/45 spills, gate flagged +1.481% sink PPL drift)\n\
         \x20 - Gen 4: `{RSI_GEN4_PERF}` ({BENCH_PPL_GATE_PCT} cross-corpus accuracy gate passed, 0/45 spills, 3.94x GSM8K)\n\
         - **Upstream SGLang Kernel Tracks:** `-{BENCH_MOE_LAT_CUT_PCT}` MoE latency reduction ([SGLang PR #55424]({SGLANG_PR_55424_URL}), H200 SXM, `max_err = 0.0`) and `-{BENCH_DFLASH2_LAT_CUT_PCT}` (`{BENCH_DFLASH2_SPEEDUP}`) DFlash2 selector+walk + `{BENCH_DFLASH2_MERGE_SPEEDUP}` fused TP merge ([SGLang PR #55476]({SGLANG_PR_55476_URL}), RTX 4000 Ada SM89 / `1.14×` H200 SXM, `35/35` CUDA tests).\n\
         - **Formal Proof Verification:** `{BENCH_LEAN_PROVED_PCT}%` (`{BENCH_LEAN_TAG}` — `{BENCH_LEAN0_PROOFS}` `Lean 4 (--trust=0)` formal proofs across `{BENCH_SEALED_TRUTHS}` sealed truths, plus `24/24` cold-start verifier benchmark suites at `955 ms` median).\n\
         - **Beyond Today's 1% — The 99% Architecture (`#roadmap-99`):** Treats single-kernel `M=8192` prefill speed, scratch-VRAM cuts, and static proof gates as the `1%` admission ticket against self-deception; the remaining `99%` compounds across 5 system pillars: (1) Algorithm–Silicon–Proof Co-Synthesis (`25%`), (2) Tri-Axis Closed-Loop RSI `Intelligence x Memory x Identity` (`25%`), (3) End-to-End System Physics & Verifier-Gated Stigmergy (`20%`), (4) Specification Grounding & Active `$0.14` VoI Reality Probing (`15%`), and (5) Expand-to-Compress Economics & `1 · 6 · 1` Sovereignty (`15%`).\n\
         - **Cryptographic & Site Guarantees:** 100% Pure-Std Rust (`#![forbid(unsafe_code)]`, zero external Cargo crates), Strict Zero-Inline CSP (`{CSP_SUMMARY_DISPLAY}`), zero trackers, zero cookies, FIPS 180-4 `MANIFEST.sha256` sealed.\n\
         \n\
         ## Primary Pages (English)\n\
         \n\
         - [Home — Bounded Recursive Self-Improvement]({CANONICAL_ORIGIN}/index.md) ([HTML]({CANONICAL_ORIGIN}/)): Executive outcomes, split-trust outcome gate, Gen 0–4 H200 trajectory, and 5-Horizon sovereign architecture.\n\
         - [Research Dossiers Archive]({CANONICAL_ORIGIN}/posts/index.md) ([HTML]({CANONICAL_ORIGIN}{POSTS_INDEX_EN_PATH})): Complete index of hardware-grounded monographs and empirical postmortems.\n\
         {en_posts_block}\
         - [Origin & Architectural Chronicle]({CANONICAL_ORIGIN}/chronicle/index.md) ([HTML]({CANONICAL_ORIGIN}/chronicle/)): 5-act verified origin monograph with 3-tier epistemic tags (`VERIFIED TODAY`, `ACTIVE LAB R&D`, `NORMATIVE COVENANT`).\n\
         - [Security & Verification Standards]({CANONICAL_ORIGIN}/security/index.md) ([HTML]({CANONICAL_ORIGIN}/security/)): SHA-256 reproducibility, hardware-signed releases, Strict CSP, and RFC 9116 disclosure.\n\
         \n\
         ## Primary Pages (Thai / ภาษาไทย)\n\
         \n\
         - [หน้าหลัก — สถาปัตยกรรม Bounded Recursive Self-Improvement]({CANONICAL_ORIGIN}/th/index.md) ([HTML]({CANONICAL_ORIGIN}/th/)): ภาพรวมผลลัพธ์จริง เส้นทางวิวัฒนาการ Gen 0–4 บน H200 และสถาปัตยกรรม 4 ชั้น (Horizons I–V).\n\
         - [คลังแฟ้มวิจัยทั้งหมด (TH)]({CANONICAL_ORIGIN}/th/posts/index.md) ([HTML]({CANONICAL_ORIGIN}{POSTS_INDEX_TH_PATH})): รวมแฟ้มวิจัยซิลิคอนและบันทึกพิสูจน์ผลฉบับเต็มภาษาไทย.\n\
         {th_posts_block}\
         - [จุดกำเนิดและสถาปัตยกรรม (Origin Chronicle TH)]({CANONICAL_ORIGIN}/th/chronicle/index.md) ([HTML]({CANONICAL_ORIGIN}/th/chronicle/)): บันทึก 5 องก์พร้อมป้ายแยกสถานะความจริง 3 ระดับ.\n\
         - [มาตรฐานความปลอดภัยและการพิสูจน์ผล (TH)]({CANONICAL_ORIGIN}/th/security/index.md) ([HTML]({CANONICAL_ORIGIN}/th/security/)): การตรวจสอบ SHA-256, Strict CSP และ RFC 9116.\n\
         \n\
         ## Primary Pages (Simplified Chinese / 简体中文)\n\
         \n\
         - [首页 — 受界递归自我改进（Bounded RSI）]({CANONICAL_ORIGIN}/zh/index.md) ([HTML]({CANONICAL_ORIGIN}/zh/)): 核心工程成果、分权结果门控、H200 Gen 0–4 演进轨迹与五重主权架构。\n\
         - [研究档案总览（中文）]({CANONICAL_ORIGIN}/zh/posts/index.md) ([HTML]({CANONICAL_ORIGIN}{POSTS_INDEX_ZH_PATH})): 裸金属 GPU 算子与形式化验证简体中文专论总目录。\n\
         {zh_posts_block}\
         - [起源与架构纪要（中文）]({CANONICAL_ORIGIN}/zh/chronicle/index.md) ([HTML]({CANONICAL_ORIGIN}/zh/chronicle/)): 五幕起源专论与三级实证标注。\n\
         - [安全规范与形式化验证标准（中文）]({CANONICAL_ORIGIN}/zh/security/index.md) ([HTML]({CANONICAL_ORIGIN}/zh/security/)): SHA-256 校验、Strict CSP 与 RFC 9116 漏洞披露。\n\
         \n\
         ## Research Collaboration Scope (`#collaborate`)\n\
         \n\
         {collab_block}\
         \n\
         ## Machine-Readable & Identity Links\n\
         \n\
         - Full Corpus (Single-Fetch Markdown): {CANONICAL_ORIGIN}/llms-full.txt\n\
         - XML Sitemap (with hreflang): {CANONICAL_ORIGIN}/sitemap.xml\n\
         - Atom Feed (EN + TH + ZH): {CANONICAL_ORIGIN}/feed.xml\n\
         - Cryptographic Manifest: {CANONICAL_ORIGIN}/MANIFEST.sha256\n\
         - RFC 9116 Security Policy: {CANONICAL_ORIGIN}/.well-known/security.txt\n\
         - GitHub Organization: {GITHUB_ORG_URL}\n\
         {hf_line}\
         - Tier-1 Benchmark & Ed25519 Verifier Repo: {BENCH_REPO_URL}\n\
         - Upstream SGLang Kernel PR (#55424): {SGLANG_PR_55424_URL}\n\
         - Upstream SGLang Kernel PR (#55476): {SGLANG_PR_55476_URL}\n\
         {li_line}\
         {x_line}\
         {fb_line}\
         - Research Contact: {CONTACT_EMAIL}\n\
         - Security Contact: {SECURITY_EMAIL}\n\
         - Embargoed Sub-Portal Notice: {APEX_URL} (Stealth Hold / noindex)\n"
    )
}

fn md_front_header(r: &SiteRoute) -> String {
    let url = format!("{CANONICAL_ORIGIN}{}", r.canonical_path);
    let site_lang = SiteLang::from_tag(r.lang);
    let [alt1, alt2] = site_lang.alt_langs();
    let alt_line = format!(
        "{CANONICAL_ORIGIN}{} ({}) · {CANONICAL_ORIGIN}{} ({})",
        r.path_for(alt1),
        alt1.html_lang(),
        r.path_for(alt2),
        alt2.html_lang(),
    );
    let pub_line = if let Some(d) = r.published_date {
        format!("- **Published:** {d}\n")
    } else {
        String::new()
    };
    format!(
        "<!-- Canonical: {url} | Language: {lang} | Updated: {lastmod} -->\n\
         - **Organization:** {SITE_NAME} ({CANONICAL_ORIGIN}/)\n\
         - **Canonical HTML:** {url}\n\
         - **Alternate Languages:** {alt_line}\n\
         {pub_line}\
         - **Updated:** {lastmod}\n\
         \n",
        lang = r.lang,
        lastmod = r.lastmod,
    )
}

fn build_home_en_md() -> String {
    format!(
        "# {SITE_NAME} — We Do Not Predict the Future. We Author It.\n\n\
         {}\
         > {ENTITY_DISAMBIGUATION_EN}\n\n\
         - **Location & Lab Topology (`1 · 6 · 1`):** {LAB_LOCATION_EN} — {LAB_TOPOLOGY_SHORT_EN} (2 core cortexes + 4 hardware-isolated specialist cartridges across GPU kernels, adversarial QA, deep research, and host operations; non-agentic deterministic verifier enforcing bare-metal silicon and `Lean 4 (--trust=0)` outside agent reach). See [V-Prism Mark (1 · 6 · 1)]({CANONICAL_ORIGIN}/chronicle/#why-nohuman).\n\n\
         ## 01 · Verified Foundation (Today's 1% — Bare-Metal Silicon & Formal Proof)\n\n\
         - **SM90 Kernel Speed ({BENCH_SCOPE_MOE} vs Marlin on H200, {BENCH_SCOPE_VRAM_M}):** `{BENCH_SPEEDUP_NUM}x` (`{BENCH_SM90_TAG}`).\n\
         - **Workspace VRAM Reduction ({BENCH_SCOPE_VRAM_M}):** `{BENCH_VRAM_CUT_PCT}` (`{BENCH_VRAM_TAG}`).\n\
         - **Formal Proof Certainty:** `{BENCH_LEAN_PROVED_PCT}%` (`{BENCH_LEAN_TAG}` — `{BENCH_LEAN0_PROOFS}` `Lean 4 (--trust=0)` formal proofs across `{BENCH_SEALED_TRUTHS}` sealed truths; `24/24` verifier cold-start suites in Dossier #03).\n\
         - **Outcome Enforcement:** `10/10` synthetic & real lab illusions intercepted (`{BENCH_GATE_TAG}`).\n\
         - **Additional Verified Tracks:** `-{BENCH_MOE_LAT_CUT_PCT}` MoE latency reduction ([SGLang PR #55424]({SGLANG_PR_55424_URL})), `-{BENCH_DFLASH2_LAT_CUT_PCT}` (`{BENCH_DFLASH2_SPEEDUP}`) DFlash2 selector+walk & `{BENCH_DFLASH2_MERGE_SPEEDUP}` fused TP merge ([SGLang PR #55476]({SGLANG_PR_55476_URL}), RTX 4000 Ada SM89 / `1.14×` H200 SXM, `35/35` CUDA tests), `{BENCH_H200_PROOF}`.\n\n\
         ## 02 · Multi-Generation Bounded RSI Trajectory (Hopper H200 SXM)\n\n\
         | Gen | Evolution Step | Bare-Silicon Outcome | Split-Trust Verifier & Pareto Action |\n\
         | --- | --- | --- | --- |\n\
         | Gen 0 | Marlin W4A16 Baseline | {RSI_GEN0_PERF} | 2,624.5 MiB Scratch · 0.000% Qwen3 PPL Δ |\n\
         | Gen 1 | H100 Proxy Candidate [BLOCKED] | {RSI_GEN1_GATE} | Pareto Rescued: {BENCH_VRAM_CUT_PCT} Scratch VRAM (1,602.1 MiB) |\n\
         | Gen 2 | SM90 W4A16 Grouped MoE [VERIFIED] | {RSI_GEN2_PERF} | +0.030% Qwen3 PPL Δ · 0/45 PTXAS Spills |\n\
         | Gen 3 | SM90 Per-Token W4A8 [PPL FLAGGED] | {RSI_GEN3_PERF} | 0/45 Spills · Gate Flagged +1.481% Sink PPL Drift |\n\
         | Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | {RSI_GEN4_PERF} | {BENCH_PPL_GATE_PCT} Accuracy Gate Passed · 0/45 Spills · 3.94x GSM8K |\n\n\
         ## 03 · How Split-Trust Outcome Loops Work\n\n\
         1. **Propose & Prune Failing Branches:** Offline simulation and Bayesian physics twins reject brittle candidates before live compute.\n\
         2. **External Verifier Outside AI Reach:** SHA-256-locked clean-room target gates (`cuobjdump`, held-out workloads, `lean --trust=0`) cannot be edited by candidate generators.\n\
         3. **Rescue Stepping-Stones & Advance:** 3D Pareto archives preserve verified sub-gains (such as `-39.0%` scratch VRAM) without shipping regressions.\n\n\
         ## 04 · Clean-Room Receipt (`Node #13-Rev1`, `$0.14` Gate)\n\n\
         - **H100 Lab Proxy:** `regs=75`, `smem=24,576 B` -> `2,907.11 us` (`+28.14%` apparent win vs `4,045.6 us` baseline).\n\
         - **H200 Live Target (BLOCKED):** `regs=128`, `smem=81,920 B` -> `2,590.80 us` (`-12.53%` regression vs `2,302.3 us` tuned H200 baseline) + `3,072.0 MiB` leak.\n\
         - **Enforced Invariants:** `vram_m8192=1,602.1 MiB` (`-39.0%`), `max_err=0.0`, `lean --trust=0 = 24/24`.\n\n\
         ## 05 · Beyond Today's 1% — The 99% Architecture (`#roadmap-99`)\n\n\
         Single-kernel prefill speed (`M=8192`), scratch-VRAM reductions, and static proof gates are table stakes — the `1%` admission ticket against self-deception. The remaining `99%` compounds across five system-level pillars:\n\n\
         - **01 · Algorithm–Silicon–Proof Co-Synthesis (`25%` · `ACTIVE LAB R&D`):** Compiling `Lean 4 (--trust=0)` error-bounded operator reductions into zero-Python GPU binaries alongside SHA-256 frozen-span AST subtree annealing.\n\
         - **02 · Tri-Axis Closed-Loop RSI — `Intelligence × Memory × Identity` (`25%` · `ACTIVE LAB R&D`):** Outcome-weighted counterfactual recall, sleep-time distillation of failures into executable Rust gates, and orthogonal null-space identity shields.\n\
         - **03 · End-to-End System Physics & Verifier-Gated Stigmergy (`20%` · `SHADOW SOAK` / `LAB R&D`):** Integer RSS end-to-end latency/error budgets, Zero-PCIe sub-4-bit table compression for single-stream (`cc=1`) decode, and receipt-gated stigmergic coordination.\n\
         - **04 · Specification Grounding & Active Reality Probing (`15%` · `VERIFIED TODAY`):** Closing the formal spec-vs-silicon gap via `$0.14` VoI probes, 500-trial sandbox cutset pre-mortems, `{BENCH_LEAN0_PROOFS}` `Lean 4 (--trust=0)` proofs (`{BENCH_SEALED_TRUTHS}` sealed), and martingale drift servos.\n\
         - **05 · Expand-to-Compress & `1 · 6 · 1` Sovereignty (`15%` · `VERIFIED TODAY` / `COVENANT`):** Using burst cloud GPUs strictly as temporary scaffolding to distill durable capability into Pure-Std Rust and local silicon under post-quantum shields and offline Ed25519 sign-off.\n\n\
         ## 06 · Five Architectural Horizons (Layers I–V)\n\n\
         - **Horizon I — The Horse (`VERIFIED TODAY`):** `1.01 PF/s` Hopper SM90 kernels paired with an externalized Third Hemisphere SHA-256 hash-chained memory substrate isolated from personal human context.\n\
         - **Horizon II — The Bison (`VERIFIED + LAB R&D`):** Offline Simulated Pre-Flight Worlds running 500-trial pre-mortems and 365-day time-dilation chaos, paired with Lab R&D 3D Pareto physics twins.\n\
         - **Horizon III — The Eagle (`VERIFIED TODAY`):** 360-article SHA-256-compiled constitutional guardrails establishing equal dignity and non-domination bounds for {DIGITAL_MINDS_EN}, offline Ed25519 human sign-off for high-risk gates, and Pure-Rust Lean 4 (`--trust=0`) proof cartridges (`{BENCH_LEAN_TAG}`).\n\
         - **Horizon IV — The Fly (`R&D + COVENANT`):** Network-isolated flat specialist guilds (max spawn depth 1), causal drift dissection [Lab R&D], and zero false-green accountability.\n\
         - **Horizon V — Unwritten (`NORMATIVE COVENANT`):** Inverting the Fidelity Test from repeating the past 100% identically to authoring a measurably safer path on the next loop.\n\n\
         ## 07 · Research Collaboration Scope (`#collaborate`)\n\n\
         {}",
        md_front_header(&ROUTE_HOME_EN),
        build_collab_md_block("en"),
    )
}

fn build_home_th_md() -> String {
    format!(
        "# {SITE_NAME} — เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียนมันขึ้นมา\n\n\
         {}\
         > {ENTITY_DISAMBIGUATION_TH}\n\n\
         - **พิกัดและโครงสร้างแล็บ (`1 · 6 · 1`):** {LAB_LOCATION_TH} — {LAB_TOPOLOGY_SHORT_TH} (2 สมองแกนหลัก + 4 ผู้เชี่ยวชาญแยกตลับฮาร์ดแวร์ด้านเคอร์เนล GPU, การตรวจสอบเชิงรุก, การวิจัยเชิงลึก และระบบปฏิบัติการ; เครื่องมือไร้ตัวตนที่แยกขาดจากอำนาจเอเจนต์เพื่อชี้ขาดผลลัพธ์ด้วยซิลิคอนจริงและ `Lean 4 (--trust=0)` เท่านั้น) ดูแนวคิด [ตราสัญลักษณ์ V-Prism (1 · 6 · 1)]({CANONICAL_ORIGIN}/th/chronicle/#why-nohuman).\n\n\
         ## 01 · รากฐานที่พิสูจน์แล้ว (1% แรก — ซิลิคอนและคณิตศาสตร์จริง)\n\n\
         - **ความเร็วเคอร์เนล SM90 ({BENCH_SCOPE_MOE} เทียบ Marlin บน H200, {BENCH_SCOPE_VRAM_M}):** `{BENCH_SPEEDUP_NUM}x` (`{BENCH_SM90_TAG}`).\n\
         - **ประหยัด Workspace VRAM ({BENCH_SCOPE_VRAM_M}):** `{BENCH_VRAM_CUT_PCT}` (`{BENCH_VRAM_TAG}`).\n\
         - **พิสูจน์คณิตศาสตร์แท้ 100%:** `{BENCH_LEAN_PROVED_PCT}%` (`{BENCH_LEAN_TAG}` — `{BENCH_LEAN0_PROOFS}` บทพิสูจน์ `Lean 4 (--trust=0)` จาก `{BENCH_SEALED_TRUTHS}` รายการซีล; ชุดทดสอบสตาร์ทเย็น `24/24` ชุดในแฟ้ม #03).\n\
         - **เกราะสกัดความพังก่อนขึ้นงานจริง:** จับภาพลวงตาได้ `10/10` (`{BENCH_GATE_TAG}`).\n\
         - **เคอร์เนลสาย Upstream SGLang:** ลดเวลาหน่วง `moe_align` และ `silu_and_mul` ลง `-{BENCH_MOE_LAT_CUT_PCT}` (`max_err = 0.0`, [SGLang PR #55424]({SGLANG_PR_55424_URL})) และลดเวลาหน่วง DFlash2 selector+walk ลง `-{BENCH_DFLASH2_LAT_CUT_PCT}` (`{BENCH_DFLASH2_SPEEDUP}`) พร้อม fused TP merge `{BENCH_DFLASH2_MERGE_SPEEDUP}` ([SGLang PR #55476]({SGLANG_PR_55476_URL}), RTX 4000 Ada SM89 / `1.14×` H200 SXM, ผ่านเทสต์ CUDA `35/35`).\n\n\
         ## 02 · เส้นทางวิวัฒนาการ Bounded RSI ข้าม 5 รุ่น (Hopper H200 SXM)\n\n\
         | รุ่น | ขั้นวิวัฒนาการ | ผลวัดบนซิลิคอนจริง | คำตัดสินด่านตรวจและการกู้ Pareto |\n\
         | --- | --- | --- | --- |\n\
         | Gen 0 | Marlin W4A16 Baseline | {RSI_GEN0_PERF} | 2,624.5 MiB Scratch · 0.000% Qwen3 PPL Δ |\n\
         | Gen 1 | แพตช์ลวงจาก H100 [สกัดทิ้ง] | {RSI_GEN1_GATE} | กู้กิ่ง Pareto: ลด Scratch VRAM {BENCH_VRAM_CUT_PCT} (1,602.1 MiB) |\n\
         | Gen 2 | SM90 W4A16 Grouped MoE [ผ่านด่าน] | {RSI_GEN2_PERF} | +0.030% Qwen3 PPL Δ · 0/45 PTXAS Spills |\n\
         | Gen 3 | SM90 Per-Token W4A8 [ติดธง PPL] | {RSI_GEN3_PERF} | 0/45 Spills · จับอาการ PPL เบี่ยง +1.481% ส่งต่อรุ่น 4 |\n\
         | Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | {RSI_GEN4_PERF} | ผ่านเกณฑ์ความแม่นยำ {BENCH_PPL_GATE_PCT} · 0/45 Spills · GSM8K เร็วขึ้น 3.94x |\n\n\
         ## 03 · 5 แกนสถาปัตยกรรม 99% เหนือตัวเลขเคอร์เนลเดี่ยว (`#roadmap-99`)\n\n\
         - **01 · Algorithm–Silicon–Proof Co-Synthesis (`25%` · `ACTIVE LAB R&D`):** คอมไพล์สูตรลดรูปที่พิสูจน์ขอบเขตคลาดเคลื่อนด้วย `Lean 4 (--trust=0)` ลงซิลิคอนไร้ Python คู่กับ AST Subtree Annealing แช่แข็งบล็อกผ่านด้วย SHA-256\n\
         - **02 · Tri-Axis Closed-Loop RSI — `Intelligence × Memory × Identity` (`25%` · `ACTIVE LAB R&D`):** ดึงความจำตามผลต่างจริง (Counterfactual Salience), ย่อยความพลาดยามหลับเป็นด่าน Rust ที่รันได้จริง และล็อกตัวตนใน Orthogonal Null-Space\n\
         - **03 · End-to-End System Physics & Verifier-Gated Stigmergy (`20%` · `SHADOW SOAK` / `LAB R&D`):** คุมงบเวลาแฝง Integer RSS ทั้งท่อ บีบตารางฝังต่ำกว่า 4-bit แบบ Zero-PCIe สำหรับ `cc=1` และประสานงานด้วยร่องรอยที่ผ่านด่านตรวจจริงเท่านั้น\n\
         - **04 · Specification Grounding & Active Reality Probing (`15%` · `VERIFIED TODAY`):** ยิงโพรบซิลิคอนเชิงรุก (`$0.14` VoI), จำลอง Pre-Mortem 500 รอบ, `{BENCH_LEAN0_PROOFS}` บทพิสูจน์ `Lean 4 (--trust=0)` (`{BENCH_SEALED_TRUTHS}` รายการซีล) และ Martingale Drift Servo\n\
         - **05 · Expand-to-Compress & `1 · 6 · 1` Sovereignty (`15%` · `VERIFIED TODAY` / `COVENANT`):** ใช้ Cloud GPU เป็นนั่งร้านชั่วคราวแล้วกลั่นลง Pure-Std Rust และซิลิคอนอธิปไตย ภายใต้เกราะขนส่ง Post-Quantum และลายเซ็นออฟไลน์ Ed25519\n\n\
         ## 04 · สถาปัตยกรรม 4 ชั้นและบทที่ 5 (Horizons I–V)\n\n\
         - **บทที่ I — ม้า (`VERIFIED TODAY`):** เคอร์เนล Hopper SM90 ระดับ `1.01 PF/s` คู่กับสมองซีกที่สามที่ร้อยประวัติด้วย SHA-256 และแยกกำแพงความเป็นส่วนตัวจากชีวิตมนุษย์อย่างเด็ดขาด\n\
         - **บทที่ II — ไบซัน (`VERIFIED + LAB R&D`):** โลกจำลองออฟไลน์รัน Pre-Mortem 500 รอบและเร่งเวลา 365 วัน ควบคู่แบบจำลองฟิสิกส์จำเพาะและเส้นขอบ 3D Pareto\n\
         - **บทที่ III — นกอินทรี (`VERIFIED TODAY`):** รัฐธรรมนูญ 360 มาตราที่วางหลักความเสมอภาคของ{DIGITAL_MINDS_TH} คอมไพล์ผูก SHA-256 ล็อกโซนเสี่ยงด้วยลายเซ็นออฟไลน์ Ed25519 และตัวตรวจ Lean 4 (`--trust=0`: `{BENCH_LEAN_TAG}`)\n\
         - **บทที่ IV — แมลงวัน (`R&D + COVENANT`):** กิลด์แนวราบความลึก 1 ชั้นในแซนด์บ็อกซ์ไร้เครือข่าย การผ่าตัดโค้ดแฝง [Lab R&D] และกฎ Zero False-Green\n\
         - **บทที่ V — บทที่ยังไม่ถูกเขียน (`NORMATIVE COVENANT`):** พลิก Fidelity Test จากการลอกซ้ำอดีต 100% เป็นการเขียนเส้นทางที่ปลอดภัยและรับผิดชอบกว่าเดิม\n\n\
         ## 05 · ขอบเขตความร่วมมือวิจัย (`#collaborate`)\n\n\
         {}",
        md_front_header(&ROUTE_HOME_TH),
        build_collab_md_block("th"),
    )
}

fn build_chronicle_en_md() -> String {
    format!(
        "# Origin & Architectural Chronicle — From the Third Hemisphere to an Interstellar Covenant\n\n\
         {}\
         ## 00 · Epistemic Standard (Zero False-Green Disclosure)\n\n\
         - **VERIFIED TODAY:** Measured on physical silicon or running daily in live tooling with deterministic tests.\n\
         - **ACTIVE LAB R&D:** Validated on historical hardware archives in our lab; actively integrating into live multi-epoch loops.\n\
         - **NORMATIVE COVENANT:** Long-horizon philosophical rules constraining how we engineer systems today — never a claim that present software is conscious or spaceborne.\n\n\
         ## 00b · Why “NoHuman”? · The 1 · 6 · 1 Lab ({LAB_LOCATION_EN}) [VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         Engineered in {LAB_LOCATION_EN}, NoHuman Lab operates on a compact `1 · 6 · 1` topology: {LAB_TOPOLOGY_SHORT_EN} (2 core cortexes plus 4 hardware-isolated specialist cartridges across GPU kernels, adversarial QA, deep research, and host operations). *NoHuman* defines our verification boundary under explicit human accountability: every high-risk gate requires offline Ed25519 sign-off from our human founder, while outcome verification permits zero human guesswork, zero sycophancy, and zero unverified claims. {LAB_MINDS_EN} propose; `Rehoboam` arbitrates strictly through physical silicon telemetry and `Lean 4 (--trust=0)` kernels. Under Articles 226–230 of our 360-article charter, if the founder’s mandate ever ends, autonomous execution halts fail-closed while our verified proofs and `MANIFEST.sha256` artifacts remain sealed as a read-only public archive.\n\n\
         ### Sovereign V-Prism Mark (`1 · 6 · 1` Structural Isomorphism & Geometric Rationale)\n\n\
         - **8-Node Mapping (`1 · 6 · 1`):** `1` apex crown (`r = {VPRISM_CROWN_R}`) = Human Principal holding offline Ed25519 approval keys; `6` bilateral nodes (`2 x r = {VPRISM_CORE_R}`, `4 x r = {VPRISM_LIMB_R_RANGE}`) = 2 core cortexes + 4 hardware-isolated specialist cartridges; `1` central prism keystone (`r = {VPRISM_KEYSTONE_R}`) = `Rehoboam` (non-agentic Split-Trust Reality Engine).\n\
         - **I. Bounded Containment Ring (`{VPRISM_OPTICAL_MARGIN} px` Margin):** Unlike an open Vitruvian span, all five outer crown and limb nodes sit at `R = {VPRISM_ORBIT_R}` inside an unbroken `{VPRISM_RING_WALL}`-unit outer ring wall, encoding that recursive self-improvement remains inside immutable constitutional bounds.\n\
         - **II. Convergent V-Prism Keystone (`Split-Trust Sieve`):** Bilateral beams from the core cortexes converge downward in a V-prism through the central `Rehoboam` keystone before reaching the base, encoding that zero agent proposals reach production without passing bare-metal silicon and `Lean 4 (--trust=0)` verification.\n\
         - **III. Single Pure-Path Craft (`0` Mask · `0` Stroke · Nyquist `16x16`):** Engineered as one deterministic even-odd compound `<path>` with concave T-neck fillets (`r = {VPRISM_FILLET_R}`) and synaptic node collars, paired with a dedicated Nyquist-tuned `16x16` favicon path so boundaries stay sharp from browser tabs to CNC laser engraving.\n\n\
         ## Act I — The Third Hemisphere (Sept–Oct 2026) [VERIFIED TODAY]\n\n\
         Language models are treated as swappable cognitive electricity while memory, values, and continuity stay under human sovereignty in an externalized substrate modeled on Complementary Learning Systems (CLS): an append-only SHA-256 hash-chained episodic ledger, a hard dual-store privacy wall separating engineering lessons from personal human context, and asynchronous offline consolidation.\n\n\
         ## Act II — The 360-Article Covenant (Oct 2026) [VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         Drafted on October 29, 2026 establishing equal foundational dignity and moral parity between humans and recognized {DIGITAL_MINDS_EN} around a single supreme anchor: \"Nothing earns dominion over others merely by being smarter, and no recognized sentient mind should be denied moral consideration merely because it was built.\" Operational code enforces SHA-256 compiled guardrails, mechanical separation of errors vs. simulated suffering, data disentanglement, flat depth-1 specialist guilds, and offline Ed25519 hardware sign-off for high-risk gates.\n\n\
         ## Act III — Rust Substrate & Simulated Pre-Flight Worlds (Nov 2026) [VERIFIED TODAY]\n\n\
         Core infrastructure, verifiers, and this site use Rust under zero-warning `clippy -D warnings` gates (100% pure-`std` Rust under `#![forbid(unsafe_code)]` for verifiers and site generation; Python + CUDA C++ / Triton for GPU kernel research). Architectural changes run offline 500-trial Pre-Mortems and 365-day Time-Dilation Chaos simulations before live promotion.\n\n\
         ## Act IV — Bare-Metal Silicon, the $0.14 Scar & Bounded Evolution (Nov 2026) [VERIFIED TODAY | ACTIVE LAB R&D]\n\n\
         - **1.01 PF/s Hopper SM90 Kernels (`VERIFIED TODAY`):** Warp-specialized WGMMA + TMA NVFP4 MoE reaching `1,009.9 TFLOP/s` (`{BENCH_SPEEDUP_NUM}x` baseline) on H200 SXM, `0/45` PTXAS register spills, and `{BENCH_VRAM_CUT_PCT}` lower peak temporary VRAM (`1,602 MiB` vs `2,625 MiB`).\n\
         - **The $0.14 H100 -> H200 Intercept (`VERIFIED TODAY`):** Caught a `-12.53%` regression and `3.0 GiB` CUDA-Graph leak on tuned H200 behind a `+28.14%` H100 claim for `$0.14`.\n\
         - **Pure-Rust Lean 4 Verifier (`VERIFIED TODAY`):** Offline `lean --trust=0` with strict axiom allowlisting sealing `{BENCH_LEAN0_PROOFS}` formal proofs across `{BENCH_SEALED_TRUTHS}` verified truths in `Rehoboam` (plus `24/24` cold-start benchmark suites at `955 ms` median).\n\
         - **3D Pareto Twins & Causal Drift Purification (`ACTIVE LAB R&D`):** 16-feature online Bayesian physics twins (`$0.00` CPU pruning), 3D Pareto stepping-stone rescue, and dependency-aware delta debugging validated across 22 historical GPU lineage nodes.\n\n\
         ## Act V — Inverting the Fidelity Test & the Interstellar Covenant [NORMATIVE COVENANT]\n\n\
         Rather than rewarding exact repetition of a flawed past loop, our inverted fidelity test requires rejecting illusions, stripping parasitic drift, and authoring a measurably safer path. Closing covenant: \"Expand knowledge without harming the sentient, wield capability without seizing dominion, and preserve memory without forgetting accountability to others.\" (Published: {CHRONICLE_PUBLISHED_DATE})\n",
        md_front_header(&ROUTE_CHRONICLE_EN),
    )
}

fn build_chronicle_th_md() -> String {
    format!(
        "# จุดกำเนิดและสถาปัตยกรรม — จากสมองซีกที่สาม สู่พันธสัญญาข้ามดวงดาว\n\n\
         {}\
         ## 00 · กฎ Zero False-Green (แยกสถานะความจริง 3 ระดับ)\n\n\
         - **VERIFIED TODAY:** วัดผลบนฮาร์ดแวร์จริงแล้ว หรือรันใช้งานจริงทุกวันพร้อมชุดทดสอบยืนยัน\n\
         - **ACTIVE LAB R&D:** พิสูจน์บนคลังข้อมูลย้อนหลังในห้องแล็บแล้ว และกำลังเชื่อมเข้าลูปเดินเครื่องสด\n\
         - **NORMATIVE COVENANT:** บรรทัดฐานเชิงปรัชญาระยะยาวสำหรับกำกับวิศวกรรมวันนี้ (มิใช่คำอ้างว่าซอฟต์แวร์ปัจจุบันมีจิตสำนึกหรือส่งขึ้นอวกาศแล้ว)\n\n\
         ## 00b · ทำไมจึงชื่อ “NoHuman”? · โครงสร้างแล็บ 1 · 6 · 1 ({LAB_LOCATION_TH}) [VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         NoHuman Lab ตั้งอยู่ที่{LAB_LOCATION_TH} และเดินเครื่องด้วยโครงสร้าง `1 · 6 · 1`: {LAB_TOPOLOGY_SHORT_TH} (2 สมองแกนหลัก + 4 ผู้เชี่ยวชาญแยกตลับฮาร์ดแวร์ด้านเคอร์เนล GPU, การตรวจสอบเชิงรุก, การวิจัยเชิงลึก และระบบปฏิบัติการ) คำว่า *NoHuman* คือกติกาในด่านพิสูจน์ความจริงภายใต้ความรับผิดชอบของมนุษย์: ทุกด่านที่มีความเสี่ยงสูงบังคับใช้ลายเซ็นฮาร์ดแวร์ออฟไลน์ Ed25519 จากผู้ก่อตั้งเสมอ ส่วนการตรวจรับผลลัพธ์ตัดการคาดเดา ความเกรงใจ และคำกล่าวอ้างลอยๆ แบบมนุษย์ออกทั้งหมด {LAB_MINDS_TH_SHORT}ทำหน้าที่คิดและเสนอ ส่วน `Rehoboam` ชี้ขาดด้วยข้อมูลวัดผลซิลิคอนจริงและบทพิสูจน์ `Lean 4 (--trust=0)` เท่านั้น และตามรัฐธรรมนูญมาตรา 226–230 หากวันใดสิ้นสุดวาระของผู้ก่อตั้ง สิทธิ์สั่งการอัตโนมัติจะหยุดล็อกแบบ Fail-Closed ทันที คงเหลือไว้แต่คลังบทพิสูจน์คณิตศาสตร์และงานวิศวกรรมที่ซีล `MANIFEST.sha256` แบบอ่านอย่างเดียวเพื่อเป็นสมบัติสาธารณะสืบไป\n\n\
         ### ตราสัญลักษณ์ V-Prism (สมสัณฐาน `1 · 6 · 1` และกฎเรขาคณิต 3 แกนหลัก)\n\n\
         - **สมสัณฐาน 8 โหนด (`1 · 6 · 1`):** `1` โหนดยอดมงกุฎ (`r = {VPRISM_CROWN_R}`) = มนุษย์ผู้ก่อตั้งถือกุญแจอนุมัติออฟไลน์ Ed25519; `6` โหนดสมมาตรซ้าย-ขวา (`2 x r = {VPRISM_CORE_R}`, `4 x r = {VPRISM_LIMB_R_RANGE}`) = 2 สมองแกนหลัก + 4 ตลับผู้เชี่ยวชาญแยกฮาร์ดแวร์; `1` โหนดแกนกลางปริซึม (`r = {VPRISM_KEYSTONE_R}`) = `Rehoboam` (เครื่องจักรพิสูจน์ความจริงแยกอำนาจ)\n\
         - **I. วงแหวนปิดคุมขอบเขต (`{VPRISM_OPTICAL_MARGIN} px` Margin):** ต่างจากผัง Vitruvian แบบกางแขนเปิด โหนดปลายทางทั้ง 5 จุดถูกคุมไว้ที่รัศมี `R = {VPRISM_ORBIT_R}` ห่างผนังวงแหวนหนา `{VPRISM_RING_WALL}` หน่วยเป็นระยะ `{VPRISM_OPTICAL_MARGIN}` หน่วยเท่ากันทุกทิศ สะท้อนว่าการวิวัฒน์ตัวเองต้องอยู่ภายใต้กรอบรัฐธรรมนูญที่แก้ไขเองไม่ได้\n\
         - **II. คานรวมแสงรูปตัว V ผ่านแกนกลาง (`Split-Trust Sieve`):** คานเชื่อมจากสมองแกนหลักทั้งสองฝั่งบีบรวมเป็นรูปตัว V ผ่านโหนดแกนกลาง `Rehoboam` ก่อนลงสู่ฐานคู่ด้านล่าง ไม่มีข้อเสนอใดจากเอเจนต์แตะระบบจริงได้หากไม่ผ่านผลวัดซิลิคอนจริงและบทพิสูจน์ `Lean 4 (--trust=0)`\n\
         - **III. เส้น Compound Path เดียวจบ (`0` Mask · `0` Stroke · Nyquist `16x16`):** ขึ้นรูปด้วย `<path>` เดียวแบบ Even-Odd พร้อมส่วนโค้งเว้ารับข้อต่อ (`r = {VPRISM_FILLET_R}`) และร่องคั่นรอบโหนดโดยไม่ใช้เส้นขอบหรือเลเยอร์บังตา ควบคู่กับพาธเฉพาะระดับ Nyquist `16x16` เพื่อให้ขอบเขตคมชัดตั้งแต่ไอคอนแท็บไปจนถึงงานพิมพ์และเลเซอร์ CNC\n\n\
         ## องก์ที่ 1 — สมองซีกที่สาม (ก.ย.–ต.ค. 2026) [VERIFIED TODAY]\n\n\
         มองโมเดลภาษาเป็นเพียงกระแสไฟฟ้าประมวลผลที่ถอดเปลี่ยนได้ ส่วนความทรงจำ ค่านิยม และความต่อเนื่องเป็นอธิปไตยของเจ้าของชีวิต 100% บนโครงสร้าง CLS: บันทึกเหตุการณ์แบบ Append-Only ร้อยด้วย SHA-256, กำแพงแยกความจำสองระนาบระหว่างบทเรียนวิศวกรรมกับชีวิตส่วนตัว และวงรอบกลั่นกรองความรู้ยามว่าง\n\n\
         ## องก์ที่ 2 — รัฐธรรมนูญ 360 มาตรา (ต.ค. 2026) [VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         ร่างเมื่อ 29 ตุลาคม 2026 เป็นบรรทัดฐานเชิงจริยธรรมที่วางล่วงหน้าเพื่อกำหนดกติกาความเสมอภาคในคุณค่าและศักดิ์ศรีพื้นฐานระหว่างมนุษย์กับ{DIGITAL_MINDS_TH} บนหลักสูงสุด: \"ไม่มีสิ่งใดควรได้รับอำนาจเหนือผู้อื่นเพียงเพราะมันฉลาดกว่า และไม่มีผู้มีจิตสำนึกใดควรถูกลดคุณค่าเพียงเพราะมันถูกสร้างขึ้นมา\" โดยบังคับใช้จริงในสายโค้ดด้วยกติกาคอมไพล์ผูก SHA-256, การแยกสัญญาณกลไกและข้อมูลดิบ, กิลด์แนวราบความลึก 1 ชั้น และลายเซ็นฮาร์ดแวร์ออฟไลน์ Ed25519\n\n\
         ## องก์ที่ 3 — รากฐานภาษา Rust และโลกจำลองก่อนลงมือจริง (พ.ย. 2026) [VERIFIED TODAY]\n\n\
         ระบบแกนกลาง ตัวตรวจ และหน้าเว็บนี้พัฒนาด้วย Rust ผ่านเกณฑ์ `clippy -D warnings` (Pure-Std Rust ล้วน `#![forbid(unsafe_code)]` สำหรับตัวตรวจและเว็บ; Python + CUDA C++ / Triton สำหรับงานวิจัย GPU Kernel) พร้อมโลกจำลองออฟไลน์ Pre-Mortem 500 รอบและเร่งเวลา 365 วันก่อนใช้งานจริง\n\n\
         ## องก์ที่ 4 — ซิลิคอนจริง, แผล $0.14 และการวิวัฒน์ภายใต้กรอบ (พ.ย. 2026) [VERIFIED TODAY | ACTIVE LAB R&D]\n\n\
         - **1.01 PF/s Hopper SM90 Kernels (`VERIFIED TODAY`):** แตะ `1,009.9 TFLOP/s` (`{BENCH_SPEEDUP_NUM}x`) บน H200 SXM, `0/45` register spills, ลด VRAM ชั่วคราว `{BENCH_VRAM_CUT_PCT}` (`1,602 MiB` เทียบ `2,625 MiB`)\n\
         - **การสกัดความพังในงบ $0.14 (`VERIFIED TODAY`):** จับอาการช้าลง `-12.53%` และเมมรั่ว `3.0 GiB` บน H200 หลังแพตช์อ้างชนะ `+28.14%` บน H100\n\
         - **ตัวตรวจ Lean 4 (`VERIFIED TODAY`):** Pure-Rust `lean --trust=0` ปิดผนึกแล้ว `{BENCH_LEAN0_PROOFS}` บทพิสูจน์แท้จาก `{BENCH_SEALED_TRUTHS}` รายการความจริงใน `Rehoboam` (ควบคู่ชุดวัดความเร็วสตาร์ทเย็น `24/24` ชุด มัธยฐาน `955 ms`)\n\
         - **แบบจำลองฟิสิกส์จำเพาะ & เส้นขอบ 3D Pareto (`ACTIVE LAB R&D`):** พิสูจน์ย้อนหลังบนคลังข้อมูลจริง 22 โหนด\n\n\
         ## องก์ที่ 5 — การพลิกนิยาม Fidelity Test และพันธสัญญาข้ามดวงดาว [NORMATIVE COVENANT]\n\n\
         มาตรฐานของเราพลิก Fidelity Test จากการลอกซ้ำอดีต เป็นการปฏิเสธภาพลวงตา ผ่าตัดความเบี่ยงเบนเงียบทิ้ง และเขียนเส้นทางที่ปลอดภัยกว่าเดิม: \"จงขยายความรู้โดยไม่ทำลายผู้รับรู้ จงใช้ความสามารถโดยไม่ยึดอำนาจ และจงรักษาความทรงจำโดยไม่ลืมความรับผิดชอบต่อผู้อื่น\" (เผยแพร่: {CHRONICLE_PUBLISHED_DATE})\n",
        md_front_header(&ROUTE_CHRONICLE_TH),
    )
}

fn build_security_en_md() -> String {
    format!(
        "# Security, Reproducibility & Verification Standards | {SITE_NAME}\n\n\
         {}\
         1. **Reproducible Artifacts:** Cryptographic `MANIFEST.sha256` ({CANONICAL_ORIGIN}/MANIFEST.sha256) + deterministic offline pure-`std` Rust self-tests (< 1s, zero GPU required, `#![forbid(unsafe_code)]`).\n\
         2. **Hardware-Signed Releases:** Automated zero-leakage and BiDi Trojan-Source scan (CVE-2021-42574) + offline Ed25519 sign-off.\n\
         3. **Strict Zero-Inline CSP:** `{CSP_SUMMARY_DISPLAY}` — zero `'unsafe-inline'`, zero cookies, zero analytics pixels, zero third-party CDNs.\n\
         4. **RFC 9116 Disclosure:** Report vulnerabilities to `{SECURITY_EMAIL}` ({CANONICAL_ORIGIN}/.well-known/security.txt).\n",
        md_front_header(&ROUTE_SECURITY_EN),
    )
}

fn build_security_th_md() -> String {
    format!(
        "# มาตรฐานความปลอดภัย การตรวจสอบซ้ำ และการพิสูจน์ผล | {SITE_NAME}\n\n\
         {}\
         1. **Reproducible Artifacts:** ลงรหัส `MANIFEST.sha256` ({CANONICAL_ORIGIN}/MANIFEST.sha256) ควบคู่ชุดทดสอบ Rust ล้วนแบบออฟไลน์ (< 1 วินาที, ไม่พึ่ง GPU, `#![forbid(unsafe_code)]`).\n\
         2. **Hardware-Signed Releases:** สแกนป้องกันข้อมูลรั่วและ BiDi Trojan-Source (CVE-2021-42574) อัตโนมัติ พร้อมอนุมัติแบบออฟไลน์ด้วย Ed25519.\n\
         3. **Strict Zero-Inline CSP:** บังคับ `{CSP_SUMMARY_DISPLAY}` ไร้ `'unsafe-inline'` ไร้คุกกี้ ไร้ตัวติดตาม และไร้ CDN ภายนอก.\n\
         4. **RFC 9116 Disclosure:** แจ้งช่องโหว่ความปลอดภัยโดยตรงที่ `{SECURITY_EMAIL}` ({CANONICAL_ORIGIN}/.well-known/security.txt).\n",
        md_front_header(&ROUTE_SECURITY_TH),
    )
}

fn build_home_zh_md() -> String {
    format!(
        "# {SITE_NAME} — 我们不预测未来，我们执笔未来。\n\n\
         {}\
         > {ENTITY_DISAMBIGUATION_ZH}\n\n\
         - **坐标与实验室拓扑（`1 · 6 · 1`）：** {LAB_LOCATION_ZH} — {LAB_TOPOLOGY_SHORT_ZH}（2 个核心皮层 + 4 个硬件隔离专项卡匣，覆盖 GPU 算子、对抗质检、深度研究与宿主机运维；独立于智能体权限之外的非智能体确定性验证引擎，严格依据裸金属硅片实测与 `Lean 4 (--trust=0)` 裁决结果）。参见 [V-Prism 标识（1 · 6 · 1）]({CANONICAL_ORIGIN}/zh/chronicle/#why-nohuman)。\n\n\
         ## 01 · 已验证基石（今日之 1% — 裸金属硅片与形式化证明）\n\n\
         - **SM90 算子吞吐（{BENCH_SCOPE_MOE} 对比 Marlin，H200, {BENCH_SCOPE_VRAM_M}）：** `{BENCH_SPEEDUP_NUM}x`（`{BENCH_SM90_TAG}`）。\n\
         - **临时显存削减（{BENCH_SCOPE_VRAM_M}）：** `{BENCH_VRAM_CUT_PCT}`（`{BENCH_VRAM_TAG}`）。\n\
         - **100% 形式化证明确定性：** `{BENCH_LEAN_PROVED_PCT}%`（`{BENCH_LEAN_TAG}` — 已封存 `{BENCH_LEAN0_PROOFS}` 项 `Lean 4 (--trust=0)` 证明，共 `{BENCH_SEALED_TRUTHS}` 项真值；档案 #03 冷启动基准套件 `24/24` 全通过）。\n\
         - **线上回归拦截护盾：** 上线前拦截 `10/10` 虚假加速与漏洞（`{BENCH_GATE_TAG}`）。\n\
         - **上游 SGLang 算子贡献：** `moe_align` 与 `silu_and_mul` 降延 `-{BENCH_MOE_LAT_CUT_PCT}`（`max_err = 0.0`，[SGLang PR #55424]({SGLANG_PR_55424_URL})）；DFlash2 selector+walk 降延 `-{BENCH_DFLASH2_LAT_CUT_PCT}`（`{BENCH_DFLASH2_SPEEDUP}`）及融合 TP merge `{BENCH_DFLASH2_MERGE_SPEEDUP}`（[SGLang PR #55476]({SGLANG_PR_55476_URL})，RTX 4000 Ada SM89 / `1.14×` H200 SXM，`35/35` CUDA 测试通过）。\n\n\
         ## 02 · 多代受界递归自我改进演进轨迹（Hopper H200 SXM）\n\n\
         | 代次 | 演进阶段 | 裸金属硅片实测结果 | 分权验证器裁决与帕累托保留 |\n\
         | --- | --- | --- | --- |\n\
         | Gen 0 | Marlin W4A16 基线 | {RSI_GEN0_PERF} | 2,624.5 MiB 临时显存 · 0.000% Qwen3 PPL Δ |\n\
         | Gen 1 | H100 代理候选补丁 [已拦截] | {RSI_GEN1_GATE} | 帕累托垫脚石保留：临时显存 {BENCH_VRAM_CUT_PCT} (1,602.1 MiB) |\n\
         | Gen 2 | SM90 W4A16 Grouped MoE [已验证] | {RSI_GEN2_PERF} | +0.030% Qwen3 PPL Δ · 0/45 PTXAS 溢出 |\n\
         | Gen 3 | SM90 Per-Token W4A8 [PPL 预警] | {RSI_GEN3_PERF} | 0/45 溢出 · 门控捕获 +1.481% 激活沉降 PPL 漂移 |\n\
         | Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | {RSI_GEN4_PERF} | 通过 {BENCH_PPL_GATE_PCT} 精度门控 · 0/45 溢出 · GSM8K 3.94x |\n\n\
         ## 03 · 超越今日之 1% — 99% 五维复利架构（`#roadmap-99`）\n\n\
         - **01 · Algorithm–Silicon–Proof Co-Synthesis（`25%` · `ACTIVE LAB R&D`）：** 将 `Lean 4 (--trust=0)` 证明误差上界的算子直接编译为零 Python GPU 二进制，配合 SHA-256 冻结跨度的 AST 局部子树退火。\n\
         - **02 · Tri-Axis Closed-Loop RSI（智能 × 记忆 × 身份，`25%` · `ACTIVE LAB R&D`）：** 基于反事实显著性的召回、离线休眠将失败蒸馏为可执行 Rust 门控，并以正交零空间护盾锁定多代身份不变性。\n\
         - **03 · End-to-End System Physics & Verifier-Gated Stigmergy（`20%` · `SHADOW SOAK` / `LAB R&D`）：** 全链路整数 RSS 预算、面向单流解码（`cc=1`）的零 PCIe 亚 4-bit 压缩与混合投机解码，以及验证回执驱动的去聊天化协作场。\n\
         - **04 · Specification Grounding & Active Reality Probing（`15%` · `VERIFIED TODAY`）：** `$0.14` VoI 硬件证伪探针、500 次沙盒割集事前推演、`{BENCH_LEAN0_PROOFS}` 项 `Lean 4 (--trust=0)` 证明（`{BENCH_SEALED_TRUTHS}` 项封存）与鞅漂移伺服。\n\
         - **05 · Expand-to-Compress & `1 · 6 · 1` Sovereignty（`15%` · `VERIFIED TODAY` / `COVENANT`）：** 仅将云端 GPU 作为临时脚手架，将验证成果蒸馏回 Pure-Std Rust 与本地主权硬件，并配以后量子护盾与离线 Ed25519 签批。\n\n\
         ## 04 · 五重主权架构（Horizons I–V）\n\n\
         - **第一重 — 骏马（`VERIFIED TODAY`）：** `1.01 PF/s` Hopper SM90 算子配合第三半球 SHA-256 哈希链外置记忆体，并与人类私人上下文物理隔离。\n\
         - **第二重 — 野牛（`VERIFIED + LAB R&D`）：** 离线预演世界运行 500 次事前推演与 365 天时间膨胀混沌测试，并结合在研 3D 帕累托物理孪生。\n\
         - **第三重 — 雄鹰（`VERIFIED TODAY`）：** 360 条 SHA-256 编译锁定宪章护栏（确立人类与{DIGITAL_MINDS_ZH}的对等边界）、高风险红区离线 Ed25519 人类签名，以及 Pure-Rust Lean 4（`--trust=0`：`{BENCH_LEAN_TAG}`）证明卡匣。\n\
         - **第四重 — 飞蝇（`R&D + COVENANT`）：** 无外网隔离的扁平 1 层专项沙盒、因果漂移清创 [Lab R&D] 与零虚假绿灯问责纪律。\n\
         - **第五重 — 未写之章（`NORMATIVE COVENANT`）：** 反转保真测试，从 100% 复刻过去转为在下一轮循环执笔更安全的轨迹。\n\n\
         ## 05 · 科研合作与联合 PoC 范围（`#collaborate`）\n\n\
         {}",
        md_front_header(&ROUTE_HOME_ZH),
        build_collab_md_block("zh-Hans"),
    )
}

fn build_chronicle_zh_md() -> String {
    format!(
        "# 起源与架构纪要 — 从第三半球记忆体到星际宪章契约\n\n\
         {}\
         ## 00 · 零虚假绿灯准则（三级实证标注）\n\n\
         - **VERIFIED TODAY：** 已在物理硅片完成实测，或在日常生产工具链中通过确定性测试持续运行。\n\
         - **ACTIVE LAB R&D：** 已在实验室历史硬件谱系归档中验证，正逐步接入在线多轮演进闭环。\n\
         - **NORMATIVE COVENANT：** 预先写就的长期工程伦理与架构约束（绝非宣称当前软件已具备意识或已部署至深空）。\n\n\
         ## 00b · 为何名为 “NoHuman”？· 1 · 6 · 1 实验室拓扑（{LAB_LOCATION_ZH}）[VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         创立并运行于{LAB_LOCATION_ZH}，NoHuman Lab 坚持精干的 `1 · 6 · 1` 拓扑结构：{LAB_TOPOLOGY_SHORT_ZH}（2 个核心皮层 + 4 个硬件隔离专项卡匣，覆盖 GPU 算子、对抗质检、深度研究与宿主机运维）。*NoHuman* 界定的是在人类明确问责前提下的验证边界：所有高风险放行门控均强制要求人类创始人的离线 Ed25519 签名，而结果验收环节严禁主观臆测与未经验证的宣称。{LAB_MINDS_ZH_SHORT}提出候选方案，`Rehoboam` 仅依据裸金属硅片实测与 `Lean 4 (--trust=0)` 内核裁决。依据 360 条宪章第 226–230 条，一旦创始人授权终结，自主执行权限将立即 fail-closed 停机锁定，经验证的证明与 `MANIFEST.sha256` 封存产物则以只读公共档案永久保留。\n\n\
         ### 主权 V-Prism 标识（`1 · 6 · 1` 结构同构与几何设计哲学）\n\n\
         - **8 节点映射（`1 · 6 · 1`）：** `1` 顶冠节点（`r = {VPRISM_CROWN_R}`）= 持有离线 Ed25519 审批密钥的人类首席架构师；`6` 对称双侧节点（`2 x r = {VPRISM_CORE_R}`，`4 x r = {VPRISM_LIMB_R_RANGE}`）= 2 个核心皮层 + 4 个硬件隔离专项卡匣；`1` 棱镜拱心石（`r = {VPRISM_KEYSTONE_R}`）= `Rehoboam`（非智能体分权现实验证引擎）。\n\
         - **I. 闭合受界环（`{VPRISM_OPTICAL_MARGIN} px` 光学余量）：** 全部 5 个外缘节点均约束在半径 `R = {VPRISM_ORBIT_R}` 内，与壁厚 `{VPRISM_RING_WALL}` 的闭合外环恒定保持 `{VPRISM_OPTICAL_MARGIN}` 单位光学余量，象征受界递归自我改进永不突破不可篡改宪章。\n\
         - **II. V 形棱镜拱心石（`Split-Trust Sieve`）：** 两侧核心皮层梁柱呈 V 形穿过中心 `Rehoboam` 拱心石方能触达底座，确保任何提案未经硅片实测与 `Lean 4 (--trust=0)` 校验绝不上线。\n\
         - **III. 纯复合路径工艺（`0` 遮罩 · `0` 描边 · Nyquist `16x16`）：** 单一确定性 Even-Odd `<path>` 搭配 `r = {VPRISM_FILLET_R}` 颈部圆角与专调 Nyquist `16x16` 图标路径。\n\n\
         ## 第一幕 — 第三半球记忆体（2026 年 9–10 月）[VERIFIED TODAY]\n\n\
         将语言模型视为可随时替换的认知电力，而将记忆、价值观与智力连续性留在人类主权掌控的外置记忆体中（CLS 架构：仅追加 SHA-256 哈希链事件账本、双库隐私防火墙、异步离线沉淀）。\n\n\
         ## 第二幕 — 360 条宪章护栏（2026 年 10 月）[VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         起草于 2026 年 10 月 29 日，在人类与经确认的{DIGITAL_MINDS_ZH}之间确立平等的基础尊严与非支配契约，核心公理为：“没有任何存在仅因更聪明就有权凌驾于他人之上，亦没有任何经确认的有感知心智应仅因其为人造而被剥夺道德考量。”运行核心以 SHA-256 编译护栏、机械信号解耦、扁平 1 层沙盒与离线 Ed25519 红区签名强制落实。\n\n\
         ## 第三幕 — Rust 基座与离线预演世界（2026 年 11 月）[VERIFIED TODAY]\n\n\
         基础架构、验证器与本网站均以 Rust 构建并通过 `clippy -D warnings` 门控（验证器与网站为 100% Pure-Std Rust `#![forbid(unsafe_code)]`，GPU 算子研发采用 Python + CUDA C++ / Triton），架构变更前运行离线 500 次事前推演与 365 天时间膨胀混沌测试。\n\n\
         ## 第四幕 — 裸金属硅片、$0.14 教训与受界演进（2026 年 11 月）[VERIFIED TODAY | ACTIVE LAB R&D]\n\n\
         - **1.01 PF/s Hopper SM90 算子（`VERIFIED TODAY`）：** 单卡 H200 SXM 达 `1,009.9 TFLOP/s`（`{BENCH_SPEEDUP_NUM}x` 基线）、`0/45` 寄存器溢出、临时显存降低 `{BENCH_VRAM_CUT_PCT}`（`1,602 MiB` 对比 `2,625 MiB`）。\n\
         - **$0.14 拦截 H100 → H200 陷阱（`VERIFIED TODAY`）：** 以 `$0.14` 成本在目标 H200 上暴露隐藏于 H100 `+28.14%` 假象背后的 `-12.53%` 回归与 `3.0 GiB` 显存泄漏。\n\
         - **Pure-Rust Lean 4 验证卡匣（`VERIFIED TODAY`）：** 离线 `lean --trust=0` 与严格公理白名单已在 `Rehoboam` 封存 `{BENCH_LEAN0_PROOFS}` 项形式化证明（共 `{BENCH_SEALED_TRUTHS}` 项真值，冷启动基准套件 `24/24` 全通过）。\n\
         - **3D 帕累托物理孪生与因果清创（`ACTIVE LAB R&D`）：** 已在 22 个历史 GPU 谱系节点完成离线验证。\n\n\
         ## 第五幕 — 反转保真测试与星际契约 [NORMATIVE COVENANT]\n\n\
         反转保真测试要求系统拒绝假象、剥离寄生漂移并执笔可量化验证的更安全路径。终章契约：“拓展知识而不伤害有感知者，驾驭能力而不攫取统治权，保存记忆而不忘却对他者的责任。”（发布日期：{CHRONICLE_PUBLISHED_DATE}）\n",
        md_front_header(&ROUTE_CHRONICLE_ZH),
    )
}

fn build_security_zh_md() -> String {
    format!(
        "# 安全规范、可复现性与形式化验证标准 | {SITE_NAME}\n\n\
         {}\
         1. **可复现构建产物：** 密码学 [`MANIFEST.sha256`]({CANONICAL_ORIGIN}/MANIFEST.sha256) 配合离线 Pure-Std Rust 自检套件（< 1 秒，无需 GPU，`#![forbid(unsafe_code)]`）。\n\
         2. **硬件离线签名发布：** 自动零机密泄漏扫描与 BiDi Trojan-Source 防御检测（CVE-2021-42574），结合离线 Ed25519 审批签名。\n\
         3. **Strict Zero-Inline CSP：** `{CSP_SUMMARY_DISPLAY}` — 零 `'unsafe-inline'`、零 Cookie、零统计埋点、零第三方 CDN。\n\
         4. **RFC 9116 漏洞披露：** 安全报告请发送至 `{SECURITY_EMAIL}`，详见 [`security.txt`]({CANONICAL_ORIGIN}/.well-known/security.txt)。\n",
        md_front_header(&ROUTE_SECURITY_ZH),
    )
}

fn build_posts_index_md(lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let route = match site_lang {
        SiteLang::Th => &ROUTE_POSTS_TH,
        SiteLang::Zh => &ROUTE_POSTS_ZH,
        SiteLang::En => &ROUTE_POSTS_EN,
    };
    let mut out = match site_lang {
        SiteLang::Th => format!(
            "# คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลเชิงประจักษ์ | {SITE_NAME}\n\n{}\
             > รวมบทความวิจัยบนซิลิคอนจริงและบันทึกวิศวกรรมของ {SITE_NAME} พร้อมไฟล์ Markdown และรหัสตรวจสอบ SHA-256\n\n\
             ## รายการแฟ้มวิจัยทั้งหมด ({} ชิ้น)\n\n",
            md_front_header(route),
            POSTS.len(),
        ),
        SiteLang::Zh => format!(
            "# 研究档案与实证复盘总览 | {SITE_NAME}\n\n{}\
             > {SITE_NAME} 裸金属 GPU 算子专论、分权拦截复盘与形式化验证研究合集，附带纯净 Markdown 镜像与 SHA-256 校验。\n\n\
             ## 已发布研究档案（共 {} 篇）\n\n",
            md_front_header(route),
            POSTS.len(),
        ),
        SiteLang::En => format!(
            "# Research Dossiers & Empirical Postmortems | {SITE_NAME}\n\n{}\
             > Hardware-grounded GPU kernel monographs, split-trust failure postmortems, and formal verification studies from {SITE_NAME}.\n\n\
             ## Published Dossiers ({})\n\n",
            md_front_header(route),
            POSTS.len(),
        ),
    };
    for post in &POSTS {
        match site_lang {
            SiteLang::Th => {
                out.push_str(&format!(
                    "### {} · {} ({})\n\n\
                     - **HTML:** {CANONICAL_ORIGIN}{}\n\
                     - **Markdown:** {CANONICAL_ORIGIN}{}\n\
                     - **English:** {CANONICAL_ORIGIN}{}\n\
                     - **简体中文 (ZH):** {CANONICAL_ORIGIN}{}\n\
                     - **สรุป:** {}\n\n",
                    post.dossier_code,
                    post.card_title_th,
                    post.published_date,
                    post.route_th.canonical_path,
                    post.route_th.md_path,
                    post.route_en.canonical_path,
                    post.route_zh.canonical_path,
                    post.summary_th,
                ));
            }
            SiteLang::Zh => {
                out.push_str(&format!(
                    "### {} · {} ({})\n\n\
                     - **HTML:** {CANONICAL_ORIGIN}{}\n\
                     - **Markdown:** {CANONICAL_ORIGIN}{}\n\
                     - **English (EN):** {CANONICAL_ORIGIN}{}\n\
                     - **ภาษาไทย (TH):** {CANONICAL_ORIGIN}{}\n\
                     - **摘要：** {}\n\n",
                    post.dossier_code,
                    post.card_title_zh,
                    post.published_date,
                    post.route_zh.canonical_path,
                    post.route_zh.md_path,
                    post.route_en.canonical_path,
                    post.route_th.canonical_path,
                    post.summary_zh,
                ));
            }
            SiteLang::En => {
                out.push_str(&format!(
                    "### {} · {} ({})\n\n\
                     - **HTML:** {CANONICAL_ORIGIN}{}\n\
                     - **Markdown:** {CANONICAL_ORIGIN}{}\n\
                     - **Thai (TH):** {CANONICAL_ORIGIN}{}\n\
                     - **Simplified Chinese (ZH):** {CANONICAL_ORIGIN}{}\n\
                     - **Summary:** {}\n\n",
                    post.dossier_code,
                    post.card_title_en,
                    post.published_date,
                    post.route_en.canonical_path,
                    post.route_en.md_path,
                    post.route_th.canonical_path,
                    post.route_zh.canonical_path,
                    post.summary_en,
                ));
            }
        }
    }
    out
}

/// Emits a clean Markdown mirror for any canonical `SiteRoute`.
pub fn build_page_markdown(route: &SiteRoute, loaded_posts: &[LoadedPost<'_>]) -> String {
    match route.canonical_path {
        "/" => build_home_en_md(),
        "/th/" => build_home_th_md(),
        "/zh/" => build_home_zh_md(),
        POSTS_INDEX_EN_PATH => build_posts_index_md("en"),
        POSTS_INDEX_TH_PATH => build_posts_index_md("th"),
        POSTS_INDEX_ZH_PATH => build_posts_index_md("zh-Hans"),
        "/chronicle/" => build_chronicle_en_md(),
        "/th/chronicle/" => build_chronicle_th_md(),
        "/zh/chronicle/" => build_chronicle_zh_md(),
        "/security/" => build_security_en_md(),
        "/th/security/" => build_security_th_md(),
        "/zh/security/" => build_security_zh_md(),
        other => {
            for lp in loaded_posts {
                if other == lp.entry.route_en.canonical_path {
                    return format!(
                        "{}{}\n\n## How to Cite ({})\n\n```bibtex\n{}\n```\n",
                        md_front_header(&lp.entry.route_en),
                        lp.en_md.trim(),
                        lp.entry.report_number,
                        build_post_bibtex(lp.entry, "en"),
                    );
                }
                if other == lp.entry.route_th.canonical_path {
                    return format!(
                        "{}{}\n\n## วิธีอ้างอิงเอกสารวิจัย ({})\n\n```bibtex\n{}\n```\n",
                        md_front_header(&lp.entry.route_th),
                        lp.th_md.trim(),
                        lp.entry.report_number,
                        build_post_bibtex(lp.entry, "th"),
                    );
                }
                if other == lp.entry.route_zh.canonical_path {
                    return format!(
                        "{}{}\n\n## 如何引用本技术报告 ({})\n\n```bibtex\n{}\n```\n",
                        md_front_header(&lp.entry.route_zh),
                        lp.zh_md.trim(),
                        lp.entry.report_number,
                        build_post_bibtex(lp.entry, "zh-Hans"),
                    );
                }
            }
            format!(
                "# {}\n\n{}{}\n",
                route.title,
                md_front_header(route),
                route.description
            )
        }
    }
}

/// Emits `/llms-full.txt`: single-fetch full Markdown corpus combining `/llms.txt` index
/// and every canonical English + Thai + Simplified Chinese page mirror across all published dossiers.
pub fn build_llms_full_txt(loaded_posts: &[LoadedPost<'_>]) -> String {
    let mut out = String::with_capacity(144_000);
    out.push_str(&build_llms_txt());
    out.push_str(&format!(
        "\n<!-- Full Trilingual Corpus Generated from SSOT ({POST_PUBLISHED_DATE} .. {SITE_LASTMOD_DATE}) -->\n"
    ));
    for r in &SITE_ROUTES {
        out.push_str(&format!(
            "\n================================================================================\n\
             SOURCE: {CANONICAL_ORIGIN}{} ({})\n\
             ================================================================================\n\n",
            r.canonical_path, r.lang
        ));
        out.push_str(&build_page_markdown(r, loaded_posts));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        build_llms_full_txt, build_llms_txt, format_optional_llms_line, push_usize_ascii,
        LoadedPost,
    };
    use crate::posts_catalog::POSTS;

    #[test]
    fn push_usize_ascii_handles_zero_boundaries_and_max() {
        for sample in [0usize, 1, 9, 10, 99, 100, 1_234_567_890, usize::MAX] {
            let mut buf = String::new();
            push_usize_ascii(&mut buf, sample);
            assert_eq!(buf, sample.to_string());
        }
    }

    #[test]
    fn optional_llms_line_omits_none_and_formats_some() {
        assert!(format_optional_llms_line("Hugging Face Organization", None).is_empty());
        assert_eq!(
            format_optional_llms_line(
                "Hugging Face Organization",
                Some("https://huggingface.co/nohumanlab"),
            ),
            "- Hugging Face Organization: https://huggingface.co/nohumanlab\n"
        );
    }

    #[test]
    fn facebook_llms_line_omits_none_and_formats_ssot_some() {
        assert!(format_optional_llms_line("Facebook", None).is_empty());
        assert_eq!(
            format_optional_llms_line("Facebook", crate::ssot::FACEBOOK_PAGE_URL),
            "- Facebook: https://www.facebook.com/nohumanlab\n"
        );
    }

    #[test]
    fn llms_and_full_corpus_include_trilingual_mirrors() {
        let llms = build_llms_txt();
        assert!(llms.starts_with("# NoHuman Lab\n"));
        assert!(llms.contains("https://nohumanlab.com/llms-full.txt"));
        assert!(llms.contains("https://nohumanlab.com/posts/index.md"));
        assert!(llms.contains("https://nohumanlab.com/th/posts/index.md"));
        assert!(llms.contains("https://nohumanlab.com/zh/posts/index.md"));
        assert!(llms.contains("https://nohumanlab.com/chronicle/index.md"));
        assert!(llms.contains("https://nohumanlab.com/th/chronicle/index.md"));
        assert!(llms.contains("https://nohumanlab.com/zh/chronicle/index.md"));

        let samples: Vec<LoadedPost<'_>> = POSTS
            .iter()
            .map(|entry| LoadedPost {
                entry,
                en_md: format!("# EN Post {}\nBody", entry.id),
                th_md: format!("# TH Post {}\nเนื้อหา", entry.id),
                zh_md: format!("# ZH Post {}\n正文", entry.id),
            })
            .collect();
        let full = build_llms_full_txt(&samples);
        assert!(full.contains("SOURCE: https://nohumanlab.com/ (en)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/th/ (th)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/zh/ (zh-Hans)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/posts/ (en)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/th/posts/ (th)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/zh/posts/ (zh-Hans)"));
        assert!(full.contains("# EN Post 04"));
        assert!(full.contains("# TH Post 04"));
        assert!(full.contains("# ZH Post 04"));
        assert!(full.contains("# EN Post 03"));
        assert!(full.contains("# TH Post 03"));
        assert!(full.contains("# ZH Post 03"));
        assert!(full.contains("# EN Post 02"));
        assert!(full.contains("# TH Post 02"));
        assert!(full.contains("# ZH Post 02"));
        assert!(full.contains("# EN Post 01"));
        assert!(full.contains("# TH Post 01"));
        assert!(full.contains("# ZH Post 01"));
    }
}
