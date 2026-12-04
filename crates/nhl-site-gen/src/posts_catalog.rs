// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Multi-Post SSOT registry (`POSTS`), figure slots, and bilingual Research Index (`/posts/`, `/th/posts/`)
//! plus Home `#research` dossier cards. Adding a future post requires one `PostEntry` and two Markdown files.

pub use crate::citations::{
    bibtex_escape, bibtex_month_macro, build_post_bibtex, build_post_cite_html,
    post_citation_title,
};
use crate::markdown::html_escape;
use crate::ssot::{
    SiteRoute, BENCH_H200_PROOF, BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_PCT, SITE_LASTMOD_DATE,
};

pub const POSTS_INDEX_EN_PATH: &str = "/posts/";
pub const POSTS_INDEX_TH_PATH: &str = "/th/posts/";

pub const POST_01_PUBLISHED_DATE: &str = "2026-11-24";
pub const POST_01_EN_PATH: &str = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/";
pub const POST_01_TH_PATH: &str = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/";

pub const POST_02_PUBLISHED_DATE: &str = "2026-12-03";
pub const POST_02_EN_PATH: &str = "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/";
pub const POST_02_TH_PATH: &str = "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/";

pub const POST_03_PUBLISHED_DATE: &str = "2026-12-03";
pub const POST_03_EN_PATH: &str = "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/";
pub const POST_03_TH_PATH: &str = "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/";

#[derive(Clone, Copy)]
pub struct FigureSlot {
    pub after_h2: usize,
    pub light_src: &'static str,
    pub dark_src: &'static str,
    pub width: u32,
    pub height: u32,
    pub caption_en: &'static str,
    pub caption_th: &'static str,
}

#[derive(Clone, Copy)]
pub struct PostEntry {
    pub id: &'static str,
    pub dossier_code: &'static str,
    pub report_number: &'static str,
    pub bibtex_key: &'static str,
    pub published_date: &'static str,
    pub en_slug: &'static str,
    pub th_slug: &'static str,
    pub content_en_file: &'static str,
    pub content_th_file: &'static str,
    pub route_en: SiteRoute,
    pub route_th: SiteRoute,
    pub banner_title_en: &'static str,
    pub banner_title_th: &'static str,
    pub banner_right: &'static str,
    pub toc_meta_lines: &'static [&'static str],
    pub card_title_en: &'static str,
    pub card_title_th: &'static str,
    pub summary_en: &'static str,
    pub summary_th: &'static str,
    pub badge_primary_en: &'static str,
    pub badge_primary_th: &'static str,
    pub badge_primary_is_alert: bool,
    pub badge_secondary_en: &'static str,
    pub badge_secondary_th: &'static str,
    pub read_time_en: &'static str,
    pub read_time_th: &'static str,
    pub figures: &'static [FigureSlot],
}

pub const ROUTE_POSTS_EN: SiteRoute = SiteRoute {
    canonical_path: POSTS_INDEX_EN_PATH,
    en_path: POSTS_INDEX_EN_PATH,
    th_path: POSTS_INDEX_TH_PATH,
    md_path: "/posts/index.md",
    lang: "en",
    alt_lang_href: POSTS_INDEX_TH_PATH,
    alt_lang_label: "TH ภาษาไทย",
    title: "Research Dossiers & Empirical Postmortems | NoHuman Lab",
    description: "Verified NoHuman Lab technical dossiers: 1.01 PF/s Hopper SM90 NVFP4 MoE kernels, $0.14 H100-to-H200 regression gates, and Lean 4 (--trust=0) proofs.",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "Research Dossiers",
    include_rehoboam_js: false,
    preload_serif: true,
};

pub const ROUTE_POSTS_TH: SiteRoute = SiteRoute {
    canonical_path: POSTS_INDEX_TH_PATH,
    en_path: POSTS_INDEX_EN_PATH,
    th_path: POSTS_INDEX_TH_PATH,
    md_path: "/th/posts/index.md",
    lang: "th",
    alt_lang_href: POSTS_INDEX_EN_PATH,
    alt_lang_label: "EN English",
    title: "คลังแฟ้มวิจัยและบันทึกพิสูจน์ผล | NoHuman Lab",
    description: "รวมแฟ้มวิจัยและบันทึกพิสูจน์ผลจริงของ NoHuman Lab: เคอร์เนล 1.01 PF/s Hopper SM90 NVFP4 MoE, ด่านสกัด H100→H200 ($0.14) และบทพิสูจน์ Lean 4 (--trust=0)",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "คลังแฟ้มวิจัย",
    include_rehoboam_js: false,
    preload_serif: false,
};

const POST_01_FIGURES: [FigureSlot; 2] = [
    FigureSlot {
        after_h2: 1,
        light_src: "/assets/rsi-4pillar-architecture.svg",
        dark_src: "/assets/rsi-4pillar-architecture-dark.svg",
        width: 820,
        height: 284,
        caption_en: "Figure 1 — Four-Pillar Bounded Outcome Architecture.",
        caption_th: "รูปที่ 1 — สถาปัตยกรรมควบคุมผลลัพธ์ 4 เสาหลัก",
    },
    FigureSlot {
        after_h2: 5,
        light_src: "/assets/h100-vs-h200-inversion.svg",
        dark_src: "/assets/h100-vs-h200-inversion-dark.svg",
        width: 820,
        height: 292,
        caption_en: "Figure 2 — Cross-Silicon Inversion & Graph VRAM Containment.",
        caption_th: "รูปที่ 2 — ผลสกัดจับความเพี้ยนข้ามซิลิคอนและเพดาน Graph VRAM",
    },
];

const POST_02_FIGURES: [FigureSlot; 2] = [
    FigureSlot {
        after_h2: 2,
        light_src: "/assets/nvfp4-sm90-pareto.svg",
        dark_src: "/assets/nvfp4-sm90-pareto-dark.svg",
        width: 820,
        height: 340,
        caption_en: "Figure 1 — Hopper SM90 NVFP4 MoE Pareto Frontier (1× H200 SXM): Effective TFLOP/s vs. Real-Weight Qwen3-30B-A3B-NVFP4 PPL Delta.",
        caption_th: "รูปที่ 1 — เส้นขอบ Pareto ของเคอร์เนล Hopper SM90 NVFP4 MoE บน 1× H200 SXM: เทียบความเร็ว TFLOP/s กับความคลาดเคลื่อน PPL บนโมเดล Qwen3-30B-A3B-NVFP4 จริง",
    },
    FigureSlot {
        after_h2: 4,
        light_src: "/assets/nvfp4-sm90-roofline.svg",
        dark_src: "/assets/nvfp4-sm90-roofline-dark.svg",
        width: 820,
        height: 330,
        caption_en: "Figure 2 — Sustained Effective TFLOP/s Across EP=8 & EP=1 Batch Regimes on H200 SXM (0/45 PTXAS Register Spills), Surpassing H200 Dense BF16 Peak (989.4 TF).",
        caption_th: "รูปที่ 2 — ประสิทธิภาพ TFLOP/s จริงข้ามช่วงแบตช์ EP=8 และ EP=1 บน H200 SXM (0/45 Register Spills) ทะลุเพดาน BF16 Dense Peak ของ H200 ที่ 989.4 TF",
    },
];

const POST_03_FIGURES: [FigureSlot; 2] = [
    FigureSlot {
        after_h2: 2,
        light_src: "/assets/lean4-7stage-pipeline.svg",
        dark_src: "/assets/lean4-7stage-pipeline-dark.svg",
        width: 820,
        height: 340,
        caption_en: "Figure 1 — Seven-Stage Fail-Closed Pure-Rust Lean 4.36.0 (--trust=0) Pipeline and Live 10-Vector Exploit Interception Funnel.",
        caption_th: "รูปที่ 1 — ท่อตรวจ Pure-Rust Lean 4.36.0 (--trust=0) แบบ Fail-Closed 7 ด่าน และจุดสกัดช่องโหว่ Red-Team ครบทั้ง 10 เวกเตอร์",
    },
    FigureSlot {
        after_h2: 4,
        light_src: "/assets/lean4-redteam-latency.svg",
        dark_src: "/assets/lean4-redteam-latency-dark.svg",
        width: 820,
        height: 330,
        caption_en: "Figure 2 — Live Lean 4.36.0 Telemetry: 10/10 Red-Team Interception by Stage (7 in <1 ms) and 24/24 Cold-Start --trust=0 Suite Latency (839–1,092 ms, Median 955 ms).",
        caption_th: "รูปที่ 2 — ผลวัดจริงบน Lean 4.36.0: การสกัด 10/10 ช่องโหว่แยกตามด่าน (7 ข้อใน <1 ms) และความหน่วงสตาร์ทเย็นครบ 24/24 ชุด (839–1,092 ms, มัธยฐาน 955 ms)",
    },
];

pub const POST_01: PostEntry = PostEntry {
    id: "01",
    dossier_code: "#2026-01",
    report_number: "NHL-TR-2026-01",
    bibtex_key: "nohumanlab2026bounded_rsi_h200",
    published_date: POST_01_PUBLISHED_DATE,
    en_slug: "2026-11-24-bounded-rsi-h100-to-h200-trap",
    th_slug: "2026-11-24-bounded-rsi-h100-to-h200-trap-th",
    content_en_file: "2026-11-24-bounded-rsi-h100-to-h200-trap.md",
    content_th_file: "2026-11-24-bounded-rsi-h100-to-h200-trap-th.md",
    route_en: SiteRoute {
        canonical_path: POST_01_EN_PATH,
        en_path: POST_01_EN_PATH,
        th_path: POST_01_TH_PATH,
        md_path: "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.md",
        lang: "en",
        alt_lang_href: POST_01_TH_PATH,
        alt_lang_label: "TH ภาษาไทย",
        title: "Catching a +28% H100 to -12.5% H200 Trap for $0.14 | NoHuman Lab",
        description: "Empirical postmortem of Bounded RSI: how our split-trust verifier caught a -12.5% H200 regression and 3 GiB leak behind a +28% H100 claim ($0.14).",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_01_PUBLISHED_DATE),
        breadcrumb_label: "H100 -> H200 Empirical Postmortem",
        include_rehoboam_js: false,
        preload_serif: true,
    },
    route_th: SiteRoute {
        canonical_path: POST_01_TH_PATH,
        en_path: POST_01_EN_PATH,
        th_path: POST_01_TH_PATH,
        md_path: "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/index.md",
        lang: "th",
        alt_lang_href: POST_01_EN_PATH,
        alt_lang_label: "EN English",
        title: "จับโป๊ะแพตช์ GPU +28% H100 ที่พัง -12.5% บน H200 ($0.14) | NoHuman Lab",
        description: "บันทึกวิศวกรรม Bounded RSI: ด่านตรวจอิสระสกัดแพตช์ GPU +28% บน H100 หลังพบอาการช้าลง -12.5% และเมมรั่ว 3 GiB บน H200 ด้วยงบตรวจเพียง $0.14",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_01_PUBLISHED_DATE),
        breadcrumb_label: "แฟ้มพิสูจน์ผล H100 -> H200 ($0.14)",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // EMPIRICAL POSTMORTEM #2026-01",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มบันทึกพิสูจน์ผลเชิงประจักษ์ #2026-01",
    banner_right: "[ SHA-256 IMMUTABLE PLANE · HARDWARE & LEAN 4 VERIFIED ]",
    toc_meta_lines: &[
        "SILICON: H100 & H200 SXM",
        "AXIOM KERNEL: LEAN 4.36 (--trust=0)",
    ],
    card_title_en: "How Our Outcome Gate Caught a +28% H100 → -12.5% H200 Trap for $0.14",
    card_title_th: "เบื้องหลังด่านบังคับผลลัพธ์สกัดแพตช์ +28% H100 ที่พัง -12.5% บน H200 ($0.14)",
    summary_en: "Empirical postmortem of Bounded RSI: cuobjdump resource forensics, -39% graph-pool VRAM recovery, and why target-silicon gates prevent silent regressions.",
    summary_th: "ผ่าตัดหลักฐาน cuobjdump ข้ามซิลิคอน H100→H200 การลด Graph VRAM -39% และเหตุผลที่ด่านตรวจซิลิคอนจริงคุ้มค่าตั้งแต่วันแรก",
    badge_primary_en: "Prevented -12.5% Loss",
    badge_primary_th: "สกัดความพัง -12.5%",
    badge_primary_is_alert: true,
    badge_secondary_en: "Audit Cost: $0.14",
    badge_secondary_th: "งบตรวจ $0.14",
    read_time_en: "6 min read",
    read_time_th: "อ่าน 6 นาที",
    figures: &POST_01_FIGURES,
};

pub const POST_02: PostEntry = PostEntry {
    id: "02",
    dossier_code: "#2026-02",
    report_number: "NHL-TR-2026-02",
    bibtex_key: "nohumanlab2026hopper_nvfp4_moe",
    published_date: POST_02_PUBLISHED_DATE,
    en_slug: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs",
    th_slug: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th",
    content_en_file: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs.md",
    content_th_file: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th.md",
    route_en: SiteRoute {
        canonical_path: POST_02_EN_PATH,
        en_path: POST_02_EN_PATH,
        th_path: POST_02_TH_PATH,
        md_path: "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md",
        lang: "en",
        alt_lang_href: POST_02_TH_PATH,
        alt_lang_label: "TH ภาษาไทย",
        title: "1.01 PF/s Hopper SM90 NVFP4 MoE & E4M3FN Sink Physics | NoHuman Lab",
        description: "How our Hopper SM90 NVFP4 MoE architecture hit 1,009.9 TFLOP/s (0/45 spills) on H200 and why bounded sub-row W4A8 scaling resolves E4M3FN sink drift.",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_02_PUBLISHED_DATE),
        breadcrumb_label: "1.01 PF/s Hopper SM90 NVFP4 MoE",
        include_rehoboam_js: false,
        preload_serif: true,
    },
    route_th: SiteRoute {
        canonical_path: POST_02_TH_PATH,
        en_path: POST_02_EN_PATH,
        th_path: POST_02_TH_PATH,
        md_path: "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.md",
        lang: "th",
        alt_lang_href: POST_02_EN_PATH,
        alt_lang_label: "EN English",
        title: "ทะลุ 1.01 PF/s Hopper SM90 NVFP4 MoE & ฟิสิกส์ E4M3FN | NoHuman Lab",
        description: "เบื้องหลังสถาปัตยกรรม Hopper SM90 NVFP4 MoE ที่แตะ 1,009.9 TFLOP/s (0/45 spills) บน H200 และการสกัดอาการเพี้ยน E4M3FN sink drift ภายใต้กรอบความแม่นยำ",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_02_PUBLISHED_DATE),
        breadcrumb_label: "เคอร์เนล 1.01 PF/s Hopper SM90 NVFP4",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // SILICON MONOGRAPH #2026-02",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มวิจัยซิลิคอน #2026-02",
    banner_right: "[ 1× H200 SXM · 1,009.9 TFLOP/s · 0/45 PTXAS SPILLS ]",
    toc_meta_lines: &[
        "SILICON: 1× NVIDIA H200 SXM (SM90a)",
        "PTXAS AUDIT: 0/45 SPILLS · 0 WARNINGS",
        "CHECKPOINT: Qwen3-30B-A3B-NVFP4 (6,144 Experts)",
    ],
    card_title_en: "Breaking 1.01 PF/s on Hopper SM90 NVFP4 MoE — and Fixing E4M3FN Massive-Activation Crushing",
    card_title_th: "ทะลุ 1.01 PF/s บน Hopper SM90 NVFP4 MoE — ถอดรหัสฟิสิกส์ E4M3FN Subnormal Crushing บน H200",
    summary_en: "Why Hopper's FP8 WGMMA breaks past H200's 989.4 TF BF16 ceiling (3.95× Marlin, 0/45 spills), why per-token W4A8 drifts +1.481% PPL under 8192× sinks, and how bounded sub-row scaling passes <=1.25% cross-corpus PPL.",
    summary_th: "เจาะลึกการปลดล็อก FP8 WGMMA ทะลุเพดาน BF16 ของ H200 (1,009.9 TF · เร็วกว่า Marlin 3.95× · 0/45 spills) เหตุผลที่ Per-Token W4A8 เพี้ยน +1.481% PPL และการคุมความแม่นยำด้วย Sub-Row Blockwise",
    badge_primary_en: "1,009.9 TF · 3.95× Marlin",
    badge_primary_th: "1,009.9 TF · เร็วขึ้น 3.95×",
    badge_primary_is_alert: false,
    badge_secondary_en: "0/45 PTXAS Spills",
    badge_secondary_th: "0/45 Register Spills",
    read_time_en: "8 min read",
    read_time_th: "อ่าน 8 นาที",
    figures: &POST_02_FIGURES,
};

pub const POST_03: PostEntry = PostEntry {
    id: "03",
    dossier_code: "#2026-03",
    report_number: "NHL-TR-2026-03",
    bibtex_key: "nohumanlab2026lean4_trust_zero",
    published_date: POST_03_PUBLISHED_DATE,
    en_slug: "2026-12-03-lean4-trust-zero-7-stage-verifier",
    th_slug: "2026-12-03-lean4-trust-zero-7-stage-verifier-th",
    content_en_file: "2026-12-03-lean4-trust-zero-7-stage-verifier.md",
    content_th_file: "2026-12-03-lean4-trust-zero-7-stage-verifier-th.md",
    route_en: SiteRoute {
        canonical_path: POST_03_EN_PATH,
        en_path: POST_03_EN_PATH,
        th_path: POST_03_TH_PATH,
        md_path: "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md",
        lang: "en",
        alt_lang_href: POST_03_TH_PATH,
        alt_lang_label: "TH ภาษาไทย",
        title: "Stopping Lean 4 Proof Hacking: 7-Stage --trust=0 Verifier | NoHuman Lab",
        description: "How our 7-stage pure-Rust Lean 4.36 (--trust=0) verifier blocks 10/10 proof-hacking exploits and certifies 24/24 formal suites in ~955 ms.",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_03_PUBLISHED_DATE),
        breadcrumb_label: "7-Stage Lean 4 (--trust=0) Verifier",
        include_rehoboam_js: false,
        preload_serif: true,
    },
    route_th: SiteRoute {
        canonical_path: POST_03_TH_PATH,
        en_path: POST_03_EN_PATH,
        th_path: POST_03_TH_PATH,
        md_path: "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.md",
        lang: "th",
        alt_lang_href: POST_03_EN_PATH,
        alt_lang_label: "EN English",
        title: "หยุด AI โกงบทพิสูจน์: ตัวตรวจ Lean 4 (--trust=0) 7 ด่าน | NoHuman Lab",
        description: "ผ่าสถาปัตยกรรมตัวตรวจ Pure-Rust Lean 4.36 (--trust=0) 7 ด่าน สกัด 10/10 ช่องโหว่โกงบทพิสูจน์ และรับรองผลครบ 24/24 ชุดเฉลี่ย 955 ms",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_03_PUBLISHED_DATE),
        breadcrumb_label: "ตัวตรวจ Lean 4 (--trust=0) 7 ด่าน",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // FORMAL VERIFICATION MONOGRAPH #2026-03",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มวิจัยการพิสูจน์ผล #2026-03",
    banner_right: "[ PURE-RUST #![forbid(unsafe_code)] · LEAN 4.36 (--trust=0) · 10/10 BLOCKED ]",
    toc_meta_lines: &[
        "KERNEL: LEAN 4.36.0 (--trust=0)",
        "RED-TEAM: 10/10 BLOCKED · 0 LEAKED",
        "SUITE: 24/24 PASS (955 ms MEDIAN)",
    ],
    card_title_en: "Stopping Lean 4 Proof Hacking: Inside Our 7-Stage Pure-Rust --trust=0 Verifier",
    card_title_th: "หยุด AI โกงบทพิสูจน์: ผ่าตัวตรวจ Pure-Rust Lean 4 (--trust=0) แบบ Fail-Closed 7 ด่าน",
    summary_en: "Why Lean exit code 0 is not a proof, how 7 fail-closed stages (O_NOFOLLOW, lexer, i128 falsifier, prlimit, 128-bit nonce harness, --trust=0) block 10/10 exploits, and 24/24 live telemetry.",
    summary_th: "เหตุผลที่ exit code 0 ของ Lean ยังโกงได้, การสกัดช่องโหว่ครบ 10/10 ด้วยท่อ Pure-Rust 7 ด่าน (O_NOFOLLOW, Lexer, i128, prlimit, Nonce Harness, --trust=0) และผลรันจริง 24/24 ชุด",
    badge_primary_en: "24/24 (--trust=0)",
    badge_primary_th: "24/24 พิสูจน์แท้",
    badge_primary_is_alert: false,
    badge_secondary_en: "10/10 Exploits Blocked",
    badge_secondary_th: "สกัด 10/10 ช่องโหว่",
    read_time_en: "8 min read",
    read_time_th: "อ่าน 8 นาที",
    figures: &POST_03_FIGURES,
};

/// Canonical bilingual dossier catalog ordered newest-first for `/posts/`, `feed.xml`, and `llms.txt`.
pub const POSTS: [PostEntry; 3] = [POST_03, POST_02, POST_01];

/// Finds a registered dossier by either its English or Thai canonical path.
pub fn find_post_by_path(canonical_path: &str) -> Option<&'static PostEntry> {
    POSTS.iter().find(|p| {
        p.route_en.canonical_path == canonical_path || p.route_th.canonical_path == canonical_path
    })
}

fn render_dossier_card(post: &PostEntry, lang: &str) -> String {
    let is_th = lang == "th";
    let href = if is_th {
        post.route_th.canonical_path
    } else {
        post.route_en.canonical_path
    };
    let alt_href = if is_th {
        post.route_en.canonical_path
    } else {
        post.route_th.canonical_path
    };
    let md_href = if is_th {
        post.route_th.md_path
    } else {
        post.route_en.md_path
    };
    let title = html_escape(if is_th {
        post.card_title_th
    } else {
        post.card_title_en
    });
    let summary = html_escape(if is_th {
        post.summary_th
    } else {
        post.summary_en
    });
    let badge1 = html_escape(if is_th {
        post.badge_primary_th
    } else {
        post.badge_primary_en
    });
    let badge1_cls = if post.badge_primary_is_alert {
        "badge-intercept"
    } else {
        "badge-sealed"
    };
    let badge2 = html_escape(if is_th {
        post.badge_secondary_th
    } else {
        post.badge_secondary_en
    });
    let read_time = html_escape(if is_th {
        post.read_time_th
    } else {
        post.read_time_en
    });
    let cta = if is_th {
        "อ่านแฟ้มวิจัยฉบับเต็ม →"
    } else {
        "Read Full Dossier →"
    };
    let alt_lbl = if is_th { "English →" } else { "ภาษาไทย →" };

    format!(
        r##"      <article class="dossier-card" data-reveal>
        <div class="post-meta">
          <span>{code}</span>
          <span><time datetime="{date}">{date}</time></span>
          <span>{read_time}</span>
          <span class="{badge1_cls}">{badge1}</span>
          <span class="badge-sealed">{badge2}</span>
        </div>
        <h3><a href="{href}">{title}</a></h3>
        <p class="dossier-exec-note">{summary}</p>
        <div class="dossier-actions">
          <a class="btn-primary" href="{href}">{cta}</a>
          <a class="btn-secondary" href="{alt_href}">{alt_lbl}</a>
          <a class="pill-btn" href="{md_href}">Markdown</a>
        </div>
      </article>"##,
        code = post.dossier_code,
        date = post.published_date,
    )
}

/// Renders the Research Dossiers catalog strip embedded under Home `#research`.
pub fn build_home_dossier_strip(lang: &str) -> String {
    let is_th = lang == "th";
    let count = POSTS.len();
    let heading = if is_th {
        format!("คลังแฟ้มวิจัยล่าสุด ({count} ชิ้น · EN / TH)")
    } else {
        format!("Published Research Dossiers ({count} · EN / TH)")
    };
    let all_href = if is_th {
        POSTS_INDEX_TH_PATH
    } else {
        POSTS_INDEX_EN_PATH
    };
    let all_lbl = if is_th {
        "เปิดคลังแฟ้มวิจัยทั้งหมด →"
    } else {
        "Browse All Dossiers →"
    };
    let mut cards = String::new();
    for post in &POSTS {
        cards.push_str(&render_dossier_card(post, lang));
        cards.push('\n');
    }
    format!(
        r##"      <div class="dossier-catalog-head" data-reveal>
        <span class="audit-receipt-kicker">{heading}</span>
        <a class="pill-btn" href="{all_href}">{all_lbl}</a>
      </div>
      <div class="dossier-catalog-grid">
{cards}      </div>"##
    )
}

/// Renders the dedicated bilingual Research Index pages (`/posts/` and `/th/posts/`).
pub fn build_posts_index_main(lang: &str) -> String {
    let is_th = lang == "th";
    let mut cards = String::new();
    for post in &POSTS {
        cards.push_str(&render_dossier_card(post, lang));
        cards.push('\n');
    }
    if is_th {
        return format!(
            r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB ARCHIVE // คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลจริง</span>
    <span>VERIFIED SILICON · LEAN 4 (--trust=0) · SHA-256 SEALED</span>
  </div>
  <main id="main-content" class="container security-main posts-index-main">
    <div data-reveal>
      <div class="eyebrow">+ RESEARCH DOSSIERS · BILINGUAL EN / TH</div>
      <h1 class="security-title">คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลเชิงประจักษ์</h1>
      <p class="chronicle-lead">ทุกบทความสร้างจากข้อมูลวัดผลบนซิลิคอนจริงและบทพิสูจน์ทางคณิตศาสตร์ที่ตรวจย้อนกลับได้ — พร้อมไฟล์ Markdown สะอาดและรหัสตรวจสอบ SHA-256 ({BENCH_SPEEDUP_NUM}× SM90 · {BENCH_VRAM_CUT_PCT} VRAM · {BENCH_H200_PROOF})</p>
    </div>
    <div class="dossier-catalog-grid">
{cards}    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/th/chronicle/">อ่านบันทึกจุดกำเนิดและสถาปัตยกรรม →</a>
      <a class="btn-secondary" href="/feed.xml">ติดตาม Atom Feed (EN+TH) →</a>
      <a class="btn-secondary" href="/th/">กลับหน้าหลักแบบโต้ตอบ →</a>
    </div>
  </main>"##
        );
    }

    format!(
        r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB ARCHIVE // EMPIRICAL RESEARCH DOSSIERS</span>
    <span>VERIFIED SILICON · LEAN 4 (--trust=0) · SHA-256 SEALED</span>
  </div>
  <main id="main-content" class="container security-main posts-index-main">
    <div data-reveal>
      <div class="eyebrow">+ RESEARCH DOSSIERS · BILINGUAL EN / TH</div>
      <h1 class="security-title">Research Dossiers &amp; Empirical Postmortems</h1>
      <p class="chronicle-lead">Hardware-grounded kernel monographs, split-trust failure postmortems, and formal verification engineering — published with clean Markdown mirrors and FIPS 180-4 SHA-256 manifests ({BENCH_SPEEDUP_NUM}× SM90 · {BENCH_VRAM_CUT_PCT} VRAM · {BENCH_H200_PROOF}).</p>
    </div>
    <div class="dossier-catalog-grid">
{cards}    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/chronicle/">Read Origin Chronicle →</a>
      <a class="btn-secondary" href="/feed.xml">Subscribe via Atom Feed →</a>
      <a class="btn-secondary" href="/">Return to Interactive Home →</a>
    </div>
  </main>"##
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{
        build_posts_index_main, find_post_by_path, POSTS, POST_01_EN_PATH, POST_02_TH_PATH,
        POST_03_EN_PATH,
    };
    use crate::ssot::SITE_ROUTES;

    #[test]
    fn posts_registry_has_unique_paths_and_lookup_works() {
        let mut seen_paths = HashSet::new();
        let mut seen_mds = HashSet::new();
        for r in &SITE_ROUTES {
            assert!(seen_paths.insert(r.canonical_path), "Duplicate route: {}", r.canonical_path);
            assert!(seen_mds.insert(r.md_path), "Duplicate md_path: {}", r.md_path);
        }
        assert_eq!(find_post_by_path(POST_01_EN_PATH).map(|p| p.id), Some("01"));
        assert_eq!(find_post_by_path(POST_02_TH_PATH).map(|p| p.id), Some("02"));
        assert_eq!(find_post_by_path(POST_03_EN_PATH).map(|p| p.id), Some("03"));
        assert!(find_post_by_path("/nonexistent/").is_none());
        assert_eq!(POSTS.len(), 3);
    }

    #[test]
    fn posts_index_renders_both_languages_with_all_dossiers() {
        let en = build_posts_index_main("en");
        let th = build_posts_index_main("th");
        assert!(en.contains("#2026-03") && en.contains("#2026-02") && en.contains("#2026-01"));
        assert!(th.contains("#2026-03") && th.contains("#2026-02") && th.contains("#2026-01"));
        assert!(en.contains("/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md"));
        assert!(th.contains("/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.md"));
        assert!(en.contains("/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md"));
        assert!(th.contains("/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.md"));
    }
}
