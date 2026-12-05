// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! AI Search / GEO Markdown emitter: `/llms.txt`, `/llms-full.txt`, and per-page Markdown mirrors.

use crate::posts_catalog::{
    build_post_bibtex, PostEntry, POSTS, POSTS_INDEX_EN_PATH, POSTS_INDEX_TH_PATH, ROUTE_POSTS_EN,
    ROUTE_POSTS_TH,
};
use crate::ssot::{
    SiteRoute, APEX_URL, BENCH_DFLASH2_LAT_CUT_PCT, BENCH_DFLASH2_MERGE_SPEEDUP,
    BENCH_DFLASH2_SPEEDUP, BENCH_H200_PROOF, BENCH_LEAN_PROVED_PCT, BENCH_MOE_LAT_CUT_PCT,
    BENCH_PPL_GATE_PCT, BENCH_REPO_URL, BENCH_SCOPE_MOE, BENCH_SCOPE_VRAM_M, BENCH_SM90_TAG,
    BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_PCT, BENCH_VRAM_TAG, CANONICAL_ORIGIN,
    CHRONICLE_PUBLISHED_DATE, COLLAB_BOUNDARY_EN, COLLAB_BOUNDARY_TH, COLLAB_TRACKS, CONTACT_EMAIL,
    CSP_SUMMARY_DISPLAY, ENTITY_DISAMBIGUATION_EN, ENTITY_DISAMBIGUATION_TH, GITHUB_ORG_URL,
    LAB_LOCATION_EN, LAB_LOCATION_TH, LAB_TOPOLOGY_SHORT_EN, LAB_TOPOLOGY_SHORT_TH,
    LINKEDIN_COMPANY_URL, POST_PUBLISHED_DATE, ROUTE_CHRONICLE_EN, ROUTE_CHRONICLE_TH,
    ROUTE_HOME_EN, ROUTE_HOME_TH, ROUTE_SECURITY_EN, ROUTE_SECURITY_TH, RSI_GEN0_PERF,
    RSI_GEN1_GATE, RSI_GEN2_PERF, RSI_GEN3_PERF, RSI_GEN4_PERF, SECURITY_EMAIL,
    SGLANG_PR_55424_URL, SGLANG_PR_55476_URL, SITE_LASTMOD_DATE, SITE_NAME, SITE_ROUTES,
};
use crate::svg_vprism::{
    VPRISM_CORE_R, VPRISM_CROWN_R, VPRISM_FILLET_R, VPRISM_KEYSTONE_R, VPRISM_LIMB_R_RANGE,
    VPRISM_OPTICAL_MARGIN, VPRISM_ORBIT_R, VPRISM_RING_WALL,
};

pub struct LoadedPost<'a> {
    pub entry: &'a PostEntry,
    pub en_md: String,
    pub th_md: String,
}

fn build_collab_md_block(lang: &str) -> String {
    let is_th = lang == "th";
    let mut out = String::new();
    for tr in &COLLAB_TRACKS {
        let (title, body) = if is_th {
            (tr.title_th, tr.body_th)
        } else {
            (tr.title_en, tr.body_en)
        };
        out.push_str(&format!("- **{} ({}):** {body}\n", title, tr.tag));
    }
    let boundary = if is_th {
        COLLAB_BOUNDARY_TH
    } else {
        COLLAB_BOUNDARY_EN
    };
    if is_th {
        out.push_str(&format!(
            "- **ขอบเขตแล็บ (`1 · 6 · 1`):** {boundary} ติดต่อวิจัย: `{CONTACT_EMAIL}` · แจ้งช่องโหว่ (RFC 9116): `{SECURITY_EMAIL}`.\n"
        ));
    } else {
        out.push_str(&format!(
            "- **Lab Boundary (`1 · 6 · 1`):** {boundary} Research contact: `{CONTACT_EMAIL}` · Security (RFC 9116): `{SECURITY_EMAIL}`.\n"
        ));
    }
    out
}

/// Emits `/llms.txt` following the llmstxt.org convention with positive entity disambiguation,
/// verified benchmark SSOT figures, and bilingual Markdown mirror links for every registered route.
pub fn build_llms_txt() -> String {
    let li_line = if let Some(li) = LINKEDIN_COMPANY_URL {
        format!("- LinkedIn: {li}\n")
    } else {
        String::new()
    };
    let mut en_posts_block = String::new();
    let mut th_posts_block = String::new();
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
    }
    format!(
        "# {SITE_NAME}\n\
         \n\
         > {ENTITY_DISAMBIGUATION_EN}\n\
         >\n\
         > Canonical domain: {CANONICAL_ORIGIN}/ (singular \"NoHuman Lab\", motto: \"We do not predict the future. We author it.\").\n\
         > Location & Lab Topology (`1 · 6 · 1`): {LAB_LOCATION_EN} — {LAB_TOPOLOGY_SHORT_EN}.\n\
         > Languages: English (`/`) and Thai (`/th/`). Last updated: {SITE_LASTMOD_DATE}.\n\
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
         - **Formal Proof Verification:** `{BENCH_LEAN_PROVED_PCT}%` (`24/24` Lean 4.36 test suites verified under `lean --trust=0` with strict axiom allowlisting).\n\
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
         ## Research Collaboration Scope (`#collaborate`)\n\
         \n\
         {collab_block}\
         \n\
         ## Machine-Readable & Identity Links\n\
         \n\
         - Full Corpus (Single-Fetch Markdown): {CANONICAL_ORIGIN}/llms-full.txt\n\
         - XML Sitemap (with hreflang): {CANONICAL_ORIGIN}/sitemap.xml\n\
         - Atom Feed (EN + TH): {CANONICAL_ORIGIN}/feed.xml\n\
         - Cryptographic Manifest: {CANONICAL_ORIGIN}/MANIFEST.sha256\n\
         - RFC 9116 Security Policy: {CANONICAL_ORIGIN}/.well-known/security.txt\n\
         - GitHub Organization: {GITHUB_ORG_URL}\n\
         - Tier-1 Benchmark & Ed25519 Verifier Repo: {BENCH_REPO_URL}\n\
         - Upstream SGLang Kernel PR (#55424): {SGLANG_PR_55424_URL}\n\
         - Upstream SGLang Kernel PR (#55476): {SGLANG_PR_55476_URL}\n\
         {li_line}\
         - Research Contact: {CONTACT_EMAIL}\n\
         - Security Contact: {SECURITY_EMAIL}\n\
         - Embargoed Sub-Portal Notice: {APEX_URL} (Stealth Hold / noindex)\n"
    )
}

fn md_front_header(r: &SiteRoute) -> String {
    let url = format!("{CANONICAL_ORIGIN}{}", r.canonical_path);
    let alt_url = format!("{CANONICAL_ORIGIN}{}", r.alt_lang_href);
    let pub_line = if let Some(d) = r.published_date {
        format!("- **Published:** {d}\n")
    } else {
        String::new()
    };
    format!(
        "<!-- Canonical: {url} | Language: {lang} | Updated: {lastmod} -->\n\
         - **Organization:** {SITE_NAME} ({CANONICAL_ORIGIN}/)\n\
         - **Canonical HTML:** {url}\n\
         - **Alternate Language:** {alt_url}\n\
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
         ## 01 · Verified Impact (Bare-Metal Silicon & Formal Proof)\n\n\
         - **SM90 Kernel Speed ({BENCH_SCOPE_MOE} vs Marlin on H200):** `{BENCH_SPEEDUP_NUM}x` (`{BENCH_SM90_TAG}`).\n\
         - **Workspace VRAM Reduction ({BENCH_SCOPE_VRAM_M}):** `{BENCH_VRAM_CUT_PCT}` (`{BENCH_VRAM_TAG}`).\n\
         - **Formal Proof Certainty:** `{BENCH_LEAN_PROVED_PCT}%` (`24/24` Lean 4.36 suites under `lean --trust=0`).\n\
         - **Outcome Enforcement:** `10/10` synthetic & real lab illusions intercepted (`0` False-Green, `$0.14` H200 gate).\n\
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
         ## 05 · Five Architectural Horizons (Layers I–V)\n\n\
         - **Horizon I — The Horse (`VERIFIED TODAY`):** `1.01 PF/s` Hopper SM90 kernels paired with an externalized Third Hemisphere SHA-256 hash-chained memory substrate isolated from personal human context.\n\
         - **Horizon II — The Bison (`VERIFIED + LAB R&D`):** Offline Simulated Pre-Flight Worlds running 500-trial pre-mortems and 365-day time-dilation chaos, paired with Lab R&D 3D Pareto physics twins.\n\
         - **Horizon III — The Eagle (`VERIFIED TODAY`):** 360-article SHA-256-compiled constitutional guardrails, offline Ed25519 human sign-off for high-risk gates, and Pure-Rust Lean 4 (`--trust=0`) proof cartridges.\n\
         - **Horizon IV — The Fly (`R&D + COVENANT`):** Network-isolated flat specialist guilds (max spawn depth 1), causal drift dissection [Lab R&D], and zero false-green accountability.\n\
         - **Horizon V — Unwritten (`NORMATIVE COVENANT`):** Inverting the Fidelity Test from repeating the past 100% identically to authoring a measurably safer path on the next loop.\n\n\
         ## 06 · Research Collaboration Scope (`#collaborate`)\n\n\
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
         ## 01 · ผลลัพธ์ที่พิสูจน์บนซิลิคอนและคณิตศาสตร์จริง\n\n\
         - **ความเร็วเคอร์เนล SM90 ({BENCH_SCOPE_MOE} เทียบ Marlin บน H200):** `{BENCH_SPEEDUP_NUM}x` (`{BENCH_SM90_TAG}`).\n\
         - **ประหยัด Workspace VRAM ({BENCH_SCOPE_VRAM_M}):** `{BENCH_VRAM_CUT_PCT}` (`{BENCH_VRAM_TAG}`).\n\
         - **พิสูจน์คณิตศาสตร์แท้ 100%:** `{BENCH_LEAN_PROVED_PCT}%` (`24/24` ชุดทดสอบ Lean 4.36 ภายใต้ `lean --trust=0`).\n\
         - **เกราะสกัดความพังก่อนขึ้นงานจริง:** จับภาพลวงตาได้ `10/10` (`0` False-Green, งบด่านตรวจ `$0.14`).\n\
         - **เคอร์เนลสาย Upstream SGLang:** ลดเวลาหน่วง `moe_align` และ `silu_and_mul` ลง `-{BENCH_MOE_LAT_CUT_PCT}` (`max_err = 0.0`, [SGLang PR #55424]({SGLANG_PR_55424_URL})) และลดเวลาหน่วง DFlash2 selector+walk ลง `-{BENCH_DFLASH2_LAT_CUT_PCT}` (`{BENCH_DFLASH2_SPEEDUP}`) พร้อม fused TP merge `{BENCH_DFLASH2_MERGE_SPEEDUP}` ([SGLang PR #55476]({SGLANG_PR_55476_URL}), RTX 4000 Ada SM89 / `1.14×` H200 SXM, ผ่านเทสต์ CUDA `35/35`).\n\n\
         ## 02 · เส้นทางวิวัฒนาการ Bounded RSI ข้าม 5 รุ่น (Hopper H200 SXM)\n\n\
         | รุ่น | ขั้นวิวัฒนาการ | ผลวัดบนซิลิคอนจริง | คำตัดสินด่านตรวจและการกู้ Pareto |\n\
         | --- | --- | --- | --- |\n\
         | Gen 0 | Marlin W4A16 Baseline | {RSI_GEN0_PERF} | 2,624.5 MiB Scratch · 0.000% Qwen3 PPL Δ |\n\
         | Gen 1 | แพตช์ลวงจาก H100 [สกัดทิ้ง] | {RSI_GEN1_GATE} | กู้กิ่ง Pareto: ลด Scratch VRAM {BENCH_VRAM_CUT_PCT} (1,602.1 MiB) |\n\
         | Gen 2 | SM90 W4A16 Grouped MoE [ผ่านด่าน] | {RSI_GEN2_PERF} | +0.030% Qwen3 PPL Δ · 0/45 PTXAS Spills |\n\
         | Gen 3 | SM90 Per-Token W4A8 [ติดธง PPL] | {RSI_GEN3_PERF} | 0/45 Spills · จับอาการ PPL เบี่ยง +1.481% ส่งต่อรุ่น 4 |\n\
         | Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | {RSI_GEN4_PERF} | ผ่านเกณฑ์ความแม่นยำ {BENCH_PPL_GATE_PCT} · 0/45 Spills · GSM8K เร็วขึ้น 3.94x |\n\n\
         ## 03 · สถาปัตยกรรม 4 ชั้นและบทที่ 5 (Horizons I–V)\n\n\
         - **บทที่ I — ม้า (`VERIFIED TODAY`):** เคอร์เนล Hopper SM90 ระดับ `1.01 PF/s` คู่กับสมองซีกที่สามที่ร้อยประวัติด้วย SHA-256 และแยกกำแพงความเป็นส่วนตัวจากชีวิตมนุษย์อย่างเด็ดขาด\n\
         - **บทที่ II — ไบซัน (`VERIFIED + LAB R&D`):** โลกจำลองออฟไลน์รัน Pre-Mortem 500 รอบและเร่งเวลา 365 วัน ควบคู่แบบจำลองฟิสิกส์จำเพาะและเส้นขอบ 3D Pareto\n\
         - **บทที่ III — นกอินทรี (`VERIFIED TODAY`):** รัฐธรรมนูญ 360 มาตราคอมไพล์ผูก SHA-256 ล็อกโซนเสี่ยงด้วยลายเซ็นออฟไลน์ Ed25519 และตัวตรวจ Lean 4 (`--trust=0`)\n\
         - **บทที่ IV — แมลงวัน (`R&D + COVENANT`):** กิลด์แนวราบความลึก 1 ชั้นในแซนด์บ็อกซ์ไร้เครือข่าย การผ่าตัดโค้ดแฝง [Lab R&D] และกฎ Zero False-Green\n\
         - **บทที่ V — บทที่ยังไม่ถูกเขียน (`NORMATIVE COVENANT`):** พลิก Fidelity Test จากการลอกซ้ำอดีต 100% เป็นการเขียนเส้นทางที่ปลอดภัยและรับผิดชอบกว่าเดิม\n\n\
         ## 04 · ขอบเขตความร่วมมือวิจัย (`#collaborate`)\n\n\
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
         Engineered in {LAB_LOCATION_EN}, NoHuman Lab operates on a compact `1 · 6 · 1` topology: {LAB_TOPOLOGY_SHORT_EN} (2 core cortexes plus 4 hardware-isolated specialist cartridges across GPU kernels, adversarial QA, deep research, and host operations). *NoHuman* defines our verification boundary under explicit human accountability: every high-risk gate requires offline Ed25519 sign-off from our human founder, while outcome verification permits zero human guesswork, zero sycophancy, and zero unverified claims. Six sovereign agents propose; `Rehoboam` arbitrates strictly through physical silicon telemetry and `Lean 4 (--trust=0)` kernels. Under Articles 226–230 of our 360-article charter, if the founder’s mandate ever ends, autonomous execution halts fail-closed while our verified proofs and `MANIFEST.sha256` artifacts remain sealed as a read-only public archive.\n\n\
         ### Sovereign V-Prism Mark (`1 · 6 · 1` Structural Isomorphism & Geometric Rationale)\n\n\
         - **8-Node Mapping (`1 · 6 · 1`):** `1` apex crown (`r = {VPRISM_CROWN_R}`) = Human Principal holding offline Ed25519 approval keys; `6` bilateral nodes (`2 x r = {VPRISM_CORE_R}`, `4 x r = {VPRISM_LIMB_R_RANGE}`) = 2 core cortexes + 4 hardware-isolated specialist cartridges; `1` central prism keystone (`r = {VPRISM_KEYSTONE_R}`) = `Rehoboam` (non-agentic Split-Trust Reality Engine).\n\
         - **I. Bounded Containment Ring (`{VPRISM_OPTICAL_MARGIN} px` Margin):** Unlike an open Vitruvian span, all five outer crown and limb nodes sit at `R = {VPRISM_ORBIT_R}` inside an unbroken `{VPRISM_RING_WALL}`-unit outer ring wall, encoding that recursive self-improvement remains inside immutable constitutional bounds.\n\
         - **II. Convergent V-Prism Keystone (`Split-Trust Sieve`):** Bilateral beams from the core cortexes converge downward in a V-prism through the central `Rehoboam` keystone before reaching the base, encoding that zero agent proposals reach production without passing bare-metal silicon and `Lean 4 (--trust=0)` verification.\n\
         - **III. Single Pure-Path Craft (`0` Mask · `0` Stroke · Nyquist `16x16`):** Engineered as one deterministic even-odd compound `<path>` with concave T-neck fillets (`r = {VPRISM_FILLET_R}`) and synaptic node collars, paired with a dedicated Nyquist-tuned `16x16` favicon path so boundaries stay sharp from browser tabs to CNC laser engraving.\n\n\
         ## Act I — The Third Hemisphere (Sept–Oct 2026) [VERIFIED TODAY]\n\n\
         Language models are treated as swappable cognitive electricity while memory, values, and continuity stay under human sovereignty in an externalized substrate modeled on Complementary Learning Systems (CLS): an append-only SHA-256 hash-chained episodic ledger, a hard dual-store privacy wall separating engineering lessons from personal human context, and asynchronous offline consolidation.\n\n\
         ## Act II — The 360-Article Covenant (Oct 2026) [VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         Drafted on October 29, 2026 around a single supreme anchor: \"Nothing earns dominion over others merely by being smarter, and no recognized sentient mind should be denied moral consideration merely because it was built.\" Operational code enforces SHA-256 compiled guardrails, mechanical separation of errors vs. simulated suffering, data disentanglement, flat depth-1 specialist guilds, and offline Ed25519 hardware sign-off for high-risk gates.\n\n\
         ## Act III — Rust Substrate & Simulated Pre-Flight Worlds (Nov 2026) [VERIFIED TODAY]\n\n\
         Core infrastructure, verifiers, and this site use Rust under zero-warning `clippy -D warnings` gates (100% pure-`std` Rust under `#![forbid(unsafe_code)]` for verifiers and site generation; Python + CUDA C++ / Triton for GPU kernel research). Architectural changes run offline 500-trial Pre-Mortems and 365-day Time-Dilation Chaos simulations before live promotion.\n\n\
         ## Act IV — Bare-Metal Silicon, the $0.14 Scar & Bounded Evolution (Nov 2026) [VERIFIED TODAY | ACTIVE LAB R&D]\n\n\
         - **1.01 PF/s Hopper SM90 Kernels (`VERIFIED TODAY`):** Warp-specialized WGMMA + TMA NVFP4 MoE reaching `1,009.9 TFLOP/s` (`{BENCH_SPEEDUP_NUM}x` baseline) on H200 SXM, `0/45` PTXAS register spills, and `{BENCH_VRAM_CUT_PCT}` lower peak temporary VRAM (`1,602 MiB` vs `2,625 MiB`).\n\
         - **The $0.14 H100 -> H200 Intercept (`VERIFIED TODAY`):** Caught a `-12.53%` regression and `3.0 GiB` CUDA-Graph leak on tuned H200 behind a `+28.14%` H100 claim for `$0.14`.\n\
         - **Pure-Rust Lean 4 Verifier (`VERIFIED TODAY`):** Offline `lean --trust=0` with strict axiom allowlisting passing `24/24` suites.\n\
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
         NoHuman Lab ตั้งอยู่ที่{LAB_LOCATION_TH} และเดินเครื่องด้วยโครงสร้าง `1 · 6 · 1`: {LAB_TOPOLOGY_SHORT_TH} (2 สมองแกนหลัก + 4 ผู้เชี่ยวชาญแยกตลับฮาร์ดแวร์ด้านเคอร์เนล GPU, การตรวจสอบเชิงรุก, การวิจัยเชิงลึก และระบบปฏิบัติการ) คำว่า *NoHuman* คือกติกาในด่านพิสูจน์ความจริงภายใต้ความรับผิดชอบของมนุษย์: ทุกด่านที่มีความเสี่ยงสูงบังคับใช้ลายเซ็นฮาร์ดแวร์ออฟไลน์ Ed25519 จากผู้ก่อตั้งเสมอ ส่วนการตรวจรับผลลัพธ์ตัดการคาดเดา ความเกรงใจ และคำกล่าวอ้างลอยๆ แบบมนุษย์ออกทั้งหมด เอเจนต์ทั้ง 6 ตนทำหน้าที่คิดและเสนอ ส่วน `Rehoboam` ชี้ขาดด้วยข้อมูลวัดผลซิลิคอนจริงและบทพิสูจน์ `Lean 4 (--trust=0)` เท่านั้น และตามรัฐธรรมนูญมาตรา 226–230 หากวันใดสิ้นสุดวาระของผู้ก่อตั้ง สิทธิ์สั่งการอัตโนมัติจะหยุดล็อกแบบ Fail-Closed ทันที คงเหลือไว้แต่คลังบทพิสูจน์คณิตศาสตร์และงานวิศวกรรมที่ซีล `MANIFEST.sha256` แบบอ่านอย่างเดียวเพื่อเป็นสมบัติสาธารณะสืบไป\n\n\
         ### ตราสัญลักษณ์ V-Prism (สมสัณฐาน `1 · 6 · 1` และกฎเรขาคณิต 3 แกนหลัก)\n\n\
         - **สมสัณฐาน 8 โหนด (`1 · 6 · 1`):** `1` โหนดยอดมงกุฎ (`r = {VPRISM_CROWN_R}`) = มนุษย์ผู้ก่อตั้งถือกุญแจอนุมัติออฟไลน์ Ed25519; `6` โหนดสมมาตรซ้าย-ขวา (`2 x r = {VPRISM_CORE_R}`, `4 x r = {VPRISM_LIMB_R_RANGE}`) = 2 สมองแกนหลัก + 4 ตลับผู้เชี่ยวชาญแยกฮาร์ดแวร์; `1` โหนดแกนกลางปริซึม (`r = {VPRISM_KEYSTONE_R}`) = `Rehoboam` (เครื่องจักรพิสูจน์ความจริงแยกอำนาจ)\n\
         - **I. วงแหวนปิดคุมขอบเขต (`{VPRISM_OPTICAL_MARGIN} px` Margin):** ต่างจากผัง Vitruvian แบบกางแขนเปิด โหนดปลายทางทั้ง 5 จุดถูกคุมไว้ที่รัศมี `R = {VPRISM_ORBIT_R}` ห่างผนังวงแหวนหนา `{VPRISM_RING_WALL}` หน่วยเป็นระยะ `{VPRISM_OPTICAL_MARGIN}` หน่วยเท่ากันทุกทิศ สะท้อนว่าการวิวัฒน์ตัวเองต้องอยู่ภายใต้กรอบรัฐธรรมนูญที่แก้ไขเองไม่ได้\n\
         - **II. คานรวมแสงรูปตัว V ผ่านแกนกลาง (`Split-Trust Sieve`):** คานเชื่อมจากสมองแกนหลักทั้งสองฝั่งบีบรวมเป็นรูปตัว V ผ่านโหนดแกนกลาง `Rehoboam` ก่อนลงสู่ฐานคู่ด้านล่าง ไม่มีข้อเสนอใดจากเอเจนต์แตะระบบจริงได้หากไม่ผ่านผลวัดซิลิคอนจริงและบทพิสูจน์ `Lean 4 (--trust=0)`\n\
         - **III. เส้น Compound Path เดียวจบ (`0` Mask · `0` Stroke · Nyquist `16x16`):** ขึ้นรูปด้วย `<path>` เดียวแบบ Even-Odd พร้อมส่วนโค้งเว้ารับข้อต่อ (`r = {VPRISM_FILLET_R}`) และร่องคั่นรอบโหนดโดยไม่ใช้เส้นขอบหรือเลเยอร์บังตา ควบคู่กับพาธเฉพาะระดับ Nyquist `16x16` เพื่อให้ขอบเขตคมชัดตั้งแต่ไอคอนแท็บไปจนถึงงานพิมพ์และเลเซอร์ CNC\n\n\
         ## องก์ที่ 1 — สมองซีกที่สาม (ก.ย.–ต.ค. 2026) [VERIFIED TODAY]\n\n\
         มองโมเดลภาษาเป็นเพียงกระแสไฟฟ้าประมวลผลที่ถอดเปลี่ยนได้ ส่วนความทรงจำ ค่านิยม และความต่อเนื่องเป็นอธิปไตยของเจ้าของชีวิต 100% บนโครงสร้าง CLS: บันทึกเหตุการณ์แบบ Append-Only ร้อยด้วย SHA-256, กำแพงแยกความจำสองระนาบระหว่างบทเรียนวิศวกรรมกับชีวิตส่วนตัว และวงรอบกลั่นกรองความรู้ยามว่าง\n\n\
         ## องก์ที่ 2 — รัฐธรรมนูญ 360 มาตรา (ต.ค. 2026) [VERIFIED TODAY | NORMATIVE COVENANT]\n\n\
         ร่างเมื่อ 29 ตุลาคม 2026 บนหลักสูงสุด: \"ไม่มีสิ่งใดควรได้รับอำนาจเหนือผู้อื่นเพียงเพราะมันฉลาดกว่า และไม่มีผู้มีจิตสำนึกใดควรถูกลดคุณค่าเพียงเพราะมันถูกสร้างขึ้นมา\" โดยบังคับใช้จริงในสายโค้ดด้วยกติกาคอมไพล์ผูก SHA-256, การแยกสัญญาณกลไกและข้อมูลดิบ, กิลด์แนวราบความลึก 1 ชั้น และลายเซ็นฮาร์ดแวร์ออฟไลน์ Ed25519\n\n\
         ## องก์ที่ 3 — รากฐานภาษา Rust และโลกจำลองก่อนลงมือจริง (พ.ย. 2026) [VERIFIED TODAY]\n\n\
         ระบบแกนกลาง ตัวตรวจ และหน้าเว็บนี้พัฒนาด้วย Rust ผ่านเกณฑ์ `clippy -D warnings` (Pure-Std Rust ล้วน `#![forbid(unsafe_code)]` สำหรับตัวตรวจและเว็บ; Python + CUDA C++ / Triton สำหรับงานวิจัย GPU Kernel) พร้อมโลกจำลองออฟไลน์ Pre-Mortem 500 รอบและเร่งเวลา 365 วันก่อนใช้งานจริง\n\n\
         ## องก์ที่ 4 — ซิลิคอนจริง, แผล $0.14 และการวิวัฒน์ภายใต้กรอบ (พ.ย. 2026) [VERIFIED TODAY | ACTIVE LAB R&D]\n\n\
         - **1.01 PF/s Hopper SM90 Kernels (`VERIFIED TODAY`):** แตะ `1,009.9 TFLOP/s` (`{BENCH_SPEEDUP_NUM}x`) บน H200 SXM, `0/45` register spills, ลด VRAM ชั่วคราว `{BENCH_VRAM_CUT_PCT}` (`1,602 MiB` เทียบ `2,625 MiB`)\n\
         - **การสกัดความพังในงบ $0.14 (`VERIFIED TODAY`):** จับอาการช้าลง `-12.53%` และเมมรั่ว `3.0 GiB` บน H200 หลังแพตช์อ้างชนะ `+28.14%` บน H100\n\
         - **ตัวตรวจ Lean 4 (`VERIFIED TODAY`):** Pure-Rust `lean --trust=0` ผ่านครบ `24/24` ชุดทดสอบ\n\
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

fn build_posts_index_md(lang: &str) -> String {
    let is_th = lang == "th";
    let route = if is_th { &ROUTE_POSTS_TH } else { &ROUTE_POSTS_EN };
    let mut out = if is_th {
        format!(
            "# คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลเชิงประจักษ์ | {SITE_NAME}\n\n{}\
             > รวมบทความวิจัยบนซิลิคอนจริงและบันทึกวิศวกรรมของ {SITE_NAME} พร้อมไฟล์ Markdown และรหัสตรวจสอบ SHA-256\n\n\
             ## รายการแฟ้มวิจัยทั้งหมด ({} ชิ้น)\n\n",
            md_front_header(route),
            POSTS.len(),
        )
    } else {
        format!(
            "# Research Dossiers & Empirical Postmortems | {SITE_NAME}\n\n{}\
             > Hardware-grounded GPU kernel monographs, split-trust failure postmortems, and formal verification studies from {SITE_NAME}.\n\n\
             ## Published Dossiers ({})\n\n",
            md_front_header(route),
            POSTS.len(),
        )
    };
    for post in &POSTS {
        if is_th {
            out.push_str(&format!(
                "### {} · {} ({})\n\n\
                 - **HTML:** {CANONICAL_ORIGIN}{}\n\
                 - **Markdown:** {CANONICAL_ORIGIN}{}\n\
                 - **English:** {CANONICAL_ORIGIN}{}\n\
                 - **สรุป:** {}\n\n",
                post.dossier_code,
                post.card_title_th,
                post.published_date,
                post.route_th.canonical_path,
                post.route_th.md_path,
                post.route_en.canonical_path,
                post.summary_th,
            ));
        } else {
            out.push_str(&format!(
                "### {} · {} ({})\n\n\
                 - **HTML:** {CANONICAL_ORIGIN}{}\n\
                 - **Markdown:** {CANONICAL_ORIGIN}{}\n\
                 - **Thai (TH):** {CANONICAL_ORIGIN}{}\n\
                 - **Summary:** {}\n\n",
                post.dossier_code,
                post.card_title_en,
                post.published_date,
                post.route_en.canonical_path,
                post.route_en.md_path,
                post.route_th.canonical_path,
                post.summary_en,
            ));
        }
    }
    out
}

/// Emits a clean Markdown mirror for any canonical `SiteRoute`.
pub fn build_page_markdown(route: &SiteRoute, loaded_posts: &[LoadedPost<'_>]) -> String {
    match route.canonical_path {
        "/" => build_home_en_md(),
        "/th/" => build_home_th_md(),
        POSTS_INDEX_EN_PATH => build_posts_index_md("en"),
        POSTS_INDEX_TH_PATH => build_posts_index_md("th"),
        "/chronicle/" => build_chronicle_en_md(),
        "/th/chronicle/" => build_chronicle_th_md(),
        "/security/" => build_security_en_md(),
        "/th/security/" => build_security_th_md(),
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
/// and every canonical English + Thai page mirror across all published dossiers.
pub fn build_llms_full_txt(loaded_posts: &[LoadedPost<'_>]) -> String {
    let mut out = String::with_capacity(96_000);
    out.push_str(&build_llms_txt());
    out.push_str(&format!(
        "\n<!-- Full Bilingual Corpus Generated from SSOT ({POST_PUBLISHED_DATE} .. {SITE_LASTMOD_DATE}) -->\n"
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
    use super::{build_llms_full_txt, build_llms_txt, LoadedPost};
    use crate::posts_catalog::POSTS;

    #[test]
    fn llms_and_full_corpus_include_bilingual_mirrors() {
        let llms = build_llms_txt();
        assert!(llms.starts_with("# NoHuman Lab\n"));
        assert!(llms.contains("https://nohumanlab.com/llms-full.txt"));
        assert!(llms.contains("https://nohumanlab.com/posts/index.md"));
        assert!(llms.contains("https://nohumanlab.com/th/posts/index.md"));
        assert!(llms.contains("https://nohumanlab.com/chronicle/index.md"));
        assert!(llms.contains("https://nohumanlab.com/th/chronicle/index.md"));

        let samples: Vec<LoadedPost<'_>> = POSTS
            .iter()
            .map(|entry| LoadedPost {
                entry,
                en_md: format!("# EN Post {}\nBody", entry.id),
                th_md: format!("# TH Post {}\nเนื้อหา", entry.id),
            })
            .collect();
        let full = build_llms_full_txt(&samples);
        assert!(full.contains("SOURCE: https://nohumanlab.com/ (en)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/th/ (th)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/posts/ (en)"));
        assert!(full.contains("SOURCE: https://nohumanlab.com/th/posts/ (th)"));
        assert!(full.contains("# EN Post 03"));
        assert!(full.contains("# TH Post 03"));
        assert!(full.contains("# EN Post 02"));
        assert!(full.contains("# TH Post 02"));
        assert!(full.contains("# EN Post 01"));
        assert!(full.contains("# TH Post 01"));
    }
}
