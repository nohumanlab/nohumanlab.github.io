// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Multi-Post SSOT registry (`POSTS`), figure slots, and bilingual Research Index (`/posts/`, `/th/posts/`)
//! plus Home `#research` dossier cards. Adding a future post requires one `PostEntry` and two Markdown files.

pub use crate::citations::{
    bibtex_escape, bibtex_month_macro, build_post_bibtex, build_post_cite_html,
    post_citation_title,
};
use crate::markdown::html_escape;
use crate::ssot::{
    SiteLang, SiteRoute, BENCH_H200_PROOF, BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_PCT,
    SITE_LASTMOD_DATE,
};

pub const POSTS_INDEX_EN_PATH: &str = "/posts/";
pub const POSTS_INDEX_TH_PATH: &str = "/th/posts/";
pub const POSTS_INDEX_ZH_PATH: &str = "/zh/posts/";

pub const POST_01_PUBLISHED_DATE: &str = "2026-11-24";
pub const POST_01_EN_PATH: &str = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/";
pub const POST_01_TH_PATH: &str = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/";
pub const POST_01_ZH_PATH: &str = "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/";

pub const POST_02_PUBLISHED_DATE: &str = "2026-12-03";
pub const POST_02_EN_PATH: &str = "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/";
pub const POST_02_TH_PATH: &str = "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/";
pub const POST_02_ZH_PATH: &str = "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/";

pub const POST_03_PUBLISHED_DATE: &str = "2026-12-03";
pub const POST_03_EN_PATH: &str = "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/";
pub const POST_03_TH_PATH: &str = "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/";
pub const POST_03_ZH_PATH: &str = "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/";

pub const POST_04_PUBLISHED_DATE: &str = "2026-12-14";
pub const POST_04_EN_PATH: &str = "/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/";
pub const POST_04_TH_PATH: &str = "/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/";
pub const POST_04_ZH_PATH: &str = "/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/";

#[derive(Clone, Copy)]
pub struct FigureSlot {
    pub after_h2: usize,
    pub light_src: &'static str,
    pub dark_src: &'static str,
    pub width: u32,
    pub height: u32,
    pub caption_en: &'static str,
    pub caption_th: &'static str,
    pub caption_zh: &'static str,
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
    pub zh_slug: &'static str,
    pub content_en_file: &'static str,
    pub content_th_file: &'static str,
    pub content_zh_file: &'static str,
    pub route_en: SiteRoute,
    pub route_th: SiteRoute,
    pub route_zh: SiteRoute,
    pub banner_title_en: &'static str,
    pub banner_title_th: &'static str,
    pub banner_title_zh: &'static str,
    pub banner_right: &'static str,
    pub toc_meta_lines: &'static [&'static str],
    pub card_title_en: &'static str,
    pub card_title_th: &'static str,
    pub card_title_zh: &'static str,
    pub summary_en: &'static str,
    pub summary_th: &'static str,
    pub summary_zh: &'static str,
    pub badge_primary_en: &'static str,
    pub badge_primary_th: &'static str,
    pub badge_primary_zh: &'static str,
    pub badge_primary_is_alert: bool,
    pub badge_secondary_en: &'static str,
    pub badge_secondary_th: &'static str,
    pub badge_secondary_zh: &'static str,
    pub read_time_en: &'static str,
    pub read_time_th: &'static str,
    pub read_time_zh: &'static str,
    pub figures: &'static [FigureSlot],
}

impl PostEntry {
    pub const fn route_for(&self, lang: SiteLang) -> &SiteRoute {
        match lang {
            SiteLang::En => &self.route_en,
            SiteLang::Th => &self.route_th,
            SiteLang::Zh => &self.route_zh,
        }
    }
}

pub const ROUTE_POSTS_EN: SiteRoute = SiteRoute {
    canonical_path: POSTS_INDEX_EN_PATH,
    en_path: POSTS_INDEX_EN_PATH,
    th_path: POSTS_INDEX_TH_PATH,
    zh_path: POSTS_INDEX_ZH_PATH,
    md_path: "/posts/index.md",
    lang: "en",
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
    zh_path: POSTS_INDEX_ZH_PATH,
    md_path: "/th/posts/index.md",
    lang: "th",
    title: "คลังแฟ้มวิจัยและบันทึกพิสูจน์ผล | NoHuman Lab",
    description: "รวมแฟ้มวิจัยและบันทึกพิสูจน์ผลจริงของ NoHuman Lab: เคอร์เนล 1.01 PF/s Hopper SM90 NVFP4 MoE, ด่านสกัด H100→H200 ($0.14) และบทพิสูจน์ Lean 4 (--trust=0)",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "คลังแฟ้มวิจัย",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_POSTS_ZH: SiteRoute = SiteRoute {
    canonical_path: POSTS_INDEX_ZH_PATH,
    en_path: POSTS_INDEX_EN_PATH,
    th_path: POSTS_INDEX_TH_PATH,
    zh_path: POSTS_INDEX_ZH_PATH,
    md_path: "/zh/posts/index.md",
    lang: "zh-Hans",
    title: "研究档案与实证复盘 | NoHuman Lab",
    description: "NoHuman Lab 硅片实证研究档案总览：1.01 PF/s Hopper SM90 NVFP4 MoE 算子、$0.14 H100→H200 回归拦截复盘与 7 阶段 Lean 4 (--trust=0) 验证器。",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "研究档案",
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
        caption_zh: "图 1 — 四支柱受界结果控制架构。",
    },
    FigureSlot {
        after_h2: 5,
        light_src: "/assets/h100-vs-h200-inversion.svg",
        dark_src: "/assets/h100-vs-h200-inversion-dark.svg",
        width: 820,
        height: 292,
        caption_en: "Figure 2 — Cross-Silicon Inversion & Graph VRAM Containment.",
        caption_th: "รูปที่ 2 — ผลสกัดจับความเพี้ยนข้ามซิลิคอนและเพดาน Graph VRAM",
        caption_zh: "图 2 — 跨硅片性能反转实测与 CUDA Graph 临时显存收敛。",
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
        caption_zh: "图 1 — 单卡 H200 SXM 上 Hopper SM90 NVFP4 MoE 帕累托前沿：有效 TFLOP/s 对比 Qwen3-30B-A3B-NVFP4 真实权重 PPL 漂移。",
    },
    FigureSlot {
        after_h2: 4,
        light_src: "/assets/nvfp4-sm90-roofline.svg",
        dark_src: "/assets/nvfp4-sm90-roofline-dark.svg",
        width: 820,
        height: 330,
        caption_en: "Figure 2 — Sustained Effective TFLOP/s Across EP=8 & EP=1 Batch Regimes on H200 SXM (0/45 PTXAS Register Spills), Surpassing H200 Dense BF16 Peak (989.4 TF).",
        caption_th: "รูปที่ 2 — ประสิทธิภาพ TFLOP/s จริงข้ามช่วงแบตช์ EP=8 และ EP=1 บน H200 SXM (0/45 Register Spills) ทะลุเพดาน BF16 Dense Peak ของ H200 ที่ 989.4 TF",
        caption_zh: "图 2 — H200 SXM 上跨 EP=8 与 EP=1 批量区间的持续有效 TFLOP/s（0/45 PTXAS 寄存器溢出），突破 H200 稠密 BF16 峰值（989.4 TF）。",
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
        caption_zh: "图 1 — 七阶段 Fail-Closed Pure-Rust Lean 4.36.0 (--trust=0) 验证流水线与 10 类红队漏洞实测拦截漏斗。",
    },
    FigureSlot {
        after_h2: 4,
        light_src: "/assets/lean4-redteam-latency.svg",
        dark_src: "/assets/lean4-redteam-latency-dark.svg",
        width: 820,
        height: 330,
        caption_en: "Figure 2 — Live Lean 4.36.0 Telemetry: 10/10 Red-Team Interception by Stage (7 in <1 ms) and 24/24 Cold-Start --trust=0 Suite Latency (839–1,092 ms, Median 955 ms).",
        caption_th: "รูปที่ 2 — ผลวัดจริงบน Lean 4.36.0: การสกัด 10/10 ช่องโหว่แยกตามด่าน (7 ข้อใน <1 ms) และความหน่วงสตาร์ทเย็นครบ 24/24 ชุด (839–1,092 ms, มัธยฐาน 955 ms)",
        caption_zh: "图 2 — Lean 4.36.0 实测遥测：按阶段分布的 10/10 红队拦截（7 项 <1 ms）与 24/24 冷启动 --trust=0 套件耗时（839–1,092 ms，中位数 955 ms）。",
    },
];

const POST_04_FIGURES: [FigureSlot; 2] = [
    FigureSlot {
        after_h2: 3,
        light_src: "/assets/rtx5090-sm120-sub7ms-pipeline.svg",
        dark_src: "/assets/rtx5090-sm120-sub7ms-pipeline-dark.svg",
        width: 820,
        height: 340,
        caption_en: "Figure 1 — v16.6 Sub-7ms RTX 5090 Speculative Execution Pipeline (Pod #65855015), Draft CPU Planning Gap Elimination (676 µs -> 9–15 µs, -98.2%), and Cross-Host Step Latency (9.180 -> 6.985 ms/step).",
        caption_th: "รูปที่ 1 — ท่อรัน Speculative Decoding ต่ำกว่า 7 ms บน RTX 5090 (v16.6 · Pod #65855015), การตัดช่องว่าง CPU ฝั่ง Draft (676 µs -> 9–15 µs, -98.2%) และเทียบ Step Wall ข้ามโฮสต์ (9.180 -> 6.985 ms/step)",
        caption_zh: "图 1 — RTX 5090 上 v16.6 亚 7ms 投机解码流水线（Pod #65855015）、草稿 CPU 规划间隙消除（676 µs -> 9–15 µs，-98.2%）及跨节点每步延迟（9.180 -> 6.985 ms/step）。",
    },
    FigureSlot {
        after_h2: 6,
        light_src: "/assets/rtx5090-sm120-cupti-roadmap.svg",
        dark_src: "/assets/rtx5090-sm120-cupti-roadmap-dark.svg",
        width: 820,
        height: 340,
        caption_en: "Figure 2 — CUPTI Target Verify Device Dissection (8.017 ms/step total; dense_proj_gemm 33.3%, moe_nvfp4 24.2%, hc4_norm_residual 22.0%) and Two-Tier v17–v19 Roofline Roadmap.",
        caption_th: "รูปที่ 2 — การผ่าตัดเวลาเคอร์เนล Target Verify ด้วย CUPTI (รวม 8.017 ms/step; dense_proj_gemm 33.3%, moe_nvfp4 24.2%, hc4_norm_residual 22.0%) และแผนงาน Two-Tier Roofline ระยะ v17–v19",
        caption_zh: "图 2 — CUPTI 目标验证算子耗时剖析（设备总和 8.017 ms/step；dense_proj_gemm 33.3%、moe_nvfp4 24.2%、hc4_norm_residual 22.0%）与 v17–v19 双层屋顶线演进路线。",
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
    zh_slug: "2026-11-24-bounded-rsi-h100-to-h200-trap-zh",
    content_en_file: "2026-11-24-bounded-rsi-h100-to-h200-trap.md",
    content_th_file: "2026-11-24-bounded-rsi-h100-to-h200-trap-th.md",
    content_zh_file: "2026-11-24-bounded-rsi-h100-to-h200-trap-zh.md",
    route_en: SiteRoute {
        canonical_path: POST_01_EN_PATH,
        en_path: POST_01_EN_PATH,
        th_path: POST_01_TH_PATH,
        zh_path: POST_01_ZH_PATH,
        md_path: "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.md",
        lang: "en",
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
        zh_path: POST_01_ZH_PATH,
        md_path: "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/index.md",
        lang: "th",
        title: "จับโป๊ะแพตช์ GPU +28% H100 ที่พัง -12.5% บน H200 ($0.14) | NoHuman Lab",
        description: "บันทึกวิศวกรรม Bounded RSI: ด่านตรวจอิสระสกัดแพตช์ GPU +28% บน H100 หลังพบอาการช้าลง -12.5% และเมมรั่ว 3 GiB บน H200 ด้วยงบตรวจเพียง $0.14",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_01_PUBLISHED_DATE),
        breadcrumb_label: "แฟ้มพิสูจน์ผล H100 -> H200 ($0.14)",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    route_zh: SiteRoute {
        canonical_path: POST_01_ZH_PATH,
        en_path: POST_01_EN_PATH,
        th_path: POST_01_TH_PATH,
        zh_path: POST_01_ZH_PATH,
        md_path: "/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/index.md",
        lang: "zh-Hans",
        title: "以 $0.14 识破 +28% H100 到 -12.5% H200 陷阱 | NoHuman Lab",
        description: "受界递归自我改进实证复盘：分权验证器如何以 $0.14 成本在 H200 实测中截获隐藏于 H100 +28% 假象背后的 -12.5% 回归与 3 GiB 显存泄漏。",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_01_PUBLISHED_DATE),
        breadcrumb_label: "H100 -> H200 实证复盘（$0.14）",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // EMPIRICAL POSTMORTEM #2026-01",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มบันทึกพิสูจน์ผลเชิงประจักษ์ #2026-01",
    banner_title_zh: "+ DOSSIER CLASSIFICATION // 硅片实证复盘档案 #2026-01",
    banner_right: "[ SHA-256 IMMUTABLE PLANE · HARDWARE & LEAN 4 VERIFIED ]",
    toc_meta_lines: &[
        "SILICON: H100 & H200 SXM",
        "AXIOM KERNEL: LEAN 4.36 (--trust=0)",
    ],
    card_title_en: "How Our Outcome Gate Caught a +28% H100 → -12.5% H200 Trap for $0.14",
    card_title_th: "เบื้องหลังด่านบังคับผลลัพธ์สกัดแพตช์ +28% H100 ที่พัง -12.5% บน H200 ($0.14)",
    card_title_zh: "结果门控如何以 $0.14 识破 H100 +28% → H200 -12.5% 跨卡陷阱",
    summary_en: "Empirical postmortem of Bounded RSI: cuobjdump resource forensics, -39% graph-pool VRAM recovery, and why target-silicon gates prevent silent regressions.",
    summary_th: "ผ่าตัดหลักฐาน cuobjdump ข้ามซิลิคอน H100→H200 การลด Graph VRAM -39% และเหตุผลที่ด่านตรวจซิลิคอนจริงคุ้มค่าตั้งแต่วันแรก",
    summary_zh: "通过 cuobjdump 取证拆解 H100→H200 跨硅片反转、-39% CUDA Graph 临时显存收敛，以及目标硅片门控为何能杜绝静默回归。",
    badge_primary_en: "Prevented -12.5% Loss",
    badge_primary_th: "สกัดความพัง -12.5%",
    badge_primary_zh: "拦截 -12.5% 回归",
    badge_primary_is_alert: true,
    badge_secondary_en: "Audit Cost: $0.14",
    badge_secondary_th: "งบตรวจ $0.14",
    badge_secondary_zh: "审计成本 $0.14",
    read_time_en: "6 min read",
    read_time_th: "อ่าน 6 นาที",
    read_time_zh: "阅读 6 分钟",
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
    zh_slug: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh",
    content_en_file: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs.md",
    content_th_file: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th.md",
    content_zh_file: "2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh.md",
    route_en: SiteRoute {
        canonical_path: POST_02_EN_PATH,
        en_path: POST_02_EN_PATH,
        th_path: POST_02_TH_PATH,
        zh_path: POST_02_ZH_PATH,
        md_path: "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md",
        lang: "en",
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
        zh_path: POST_02_ZH_PATH,
        md_path: "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.md",
        lang: "th",
        title: "ทะลุ 1.01 PF/s Hopper SM90 NVFP4 MoE & ฟิสิกส์ E4M3FN | NoHuman Lab",
        description: "เบื้องหลังสถาปัตยกรรม Hopper SM90 NVFP4 MoE ที่แตะ 1,009.9 TFLOP/s (0/45 spills) บน H200 และการสกัดอาการเพี้ยน E4M3FN sink drift ภายใต้กรอบความแม่นยำ",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_02_PUBLISHED_DATE),
        breadcrumb_label: "เคอร์เนล 1.01 PF/s Hopper SM90 NVFP4",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    route_zh: SiteRoute {
        canonical_path: POST_02_ZH_PATH,
        en_path: POST_02_EN_PATH,
        th_path: POST_02_TH_PATH,
        zh_path: POST_02_ZH_PATH,
        md_path: "/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/index.md",
        lang: "zh-Hans",
        title: "1.01 PF/s Hopper SM90 NVFP4 MoE 与 E4M3FN 沉降物理 | NoHuman Lab",
        description: "解析 Hopper SM90 NVFP4 MoE 在 H200 突破 1,009.9 TFLOP/s（0/45 溢出）的工程机制，以及子行级 W4A8 缩放如何消除 E4M3FN 激活沉降漂移。",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_02_PUBLISHED_DATE),
        breadcrumb_label: "1.01 PF/s Hopper SM90 NVFP4 MoE",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // SILICON MONOGRAPH #2026-02",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มวิจัยซิลิคอน #2026-02",
    banner_title_zh: "+ DOSSIER CLASSIFICATION // 硅片算子专论 #2026-02",
    banner_right: "[ 1× H200 SXM · 1,009.9 TFLOP/s · 0/45 PTXAS SPILLS ]",
    toc_meta_lines: &[
        "SILICON: 1× NVIDIA H200 SXM (SM90a)",
        "PTXAS AUDIT: 0/45 SPILLS · 0 WARNINGS",
        "CHECKPOINT: Qwen3-30B-A3B-NVFP4 (6,144 Experts)",
    ],
    card_title_en: "Breaking 1.01 PF/s on Hopper SM90 NVFP4 MoE — and Fixing E4M3FN Massive-Activation Crushing",
    card_title_th: "ทะลุ 1.01 PF/s บน Hopper SM90 NVFP4 MoE — ถอดรหัสฟิสิกส์ E4M3FN Subnormal Crushing บน H200",
    card_title_zh: "在 Hopper SM90 NVFP4 MoE 上突破 1.01 PF/s —— 并破解 E4M3FN 巨幅激活沉降挤压",
    summary_en: "Why Hopper's FP8 WGMMA breaks past H200's 989.4 TF BF16 ceiling (3.95× Marlin, 0/45 spills), why per-token W4A8 drifts +1.481% PPL under 8192× sinks, and how bounded sub-row scaling passes <=1.25% cross-corpus PPL.",
    summary_th: "เจาะลึกการปลดล็อก FP8 WGMMA ทะลุเพดาน BF16 ของ H200 (1,009.9 TF · เร็วกว่า Marlin 3.95× · 0/45 spills) เหตุผลที่ Per-Token W4A8 เพี้ยน +1.481% PPL และการคุมความแม่นยำด้วย Sub-Row Blockwise",
    summary_zh: "深入剖析 Hopper FP8 WGMMA 如何超越 H200 989.4 TF BF16 峰值（3.95× Marlin，0/45 溢出），逐 Token W4A8 在 8192× 沉降下为何引发 +1.481% PPL 漂移，以及子行级缩放如何通过 <=1.25% 跨语料精度门控。",
    badge_primary_en: "1,009.9 TF · 3.95× Marlin",
    badge_primary_th: "1,009.9 TF · เร็วขึ้น 3.95×",
    badge_primary_zh: "1,009.9 TF · 3.95× Marlin",
    badge_primary_is_alert: false,
    badge_secondary_en: "0/45 PTXAS Spills",
    badge_secondary_th: "0/45 Register Spills",
    badge_secondary_zh: "0/45 寄存器溢出",
    read_time_en: "8 min read",
    read_time_th: "อ่าน 8 นาที",
    read_time_zh: "阅读 8 分钟",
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
    zh_slug: "2026-12-03-lean4-trust-zero-7-stage-verifier-zh",
    content_en_file: "2026-12-03-lean4-trust-zero-7-stage-verifier.md",
    content_th_file: "2026-12-03-lean4-trust-zero-7-stage-verifier-th.md",
    content_zh_file: "2026-12-03-lean4-trust-zero-7-stage-verifier-zh.md",
    route_en: SiteRoute {
        canonical_path: POST_03_EN_PATH,
        en_path: POST_03_EN_PATH,
        th_path: POST_03_TH_PATH,
        zh_path: POST_03_ZH_PATH,
        md_path: "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md",
        lang: "en",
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
        zh_path: POST_03_ZH_PATH,
        md_path: "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.md",
        lang: "th",
        title: "หยุด AI โกงบทพิสูจน์: ตัวตรวจ Lean 4 (--trust=0) 7 ด่าน | NoHuman Lab",
        description: "ผ่าสถาปัตยกรรมตัวตรวจ Pure-Rust Lean 4.36 (--trust=0) 7 ด่าน สกัด 10/10 ช่องโหว่โกงบทพิสูจน์ และรับรองผลครบ 24/24 ชุดเฉลี่ย 955 ms",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_03_PUBLISHED_DATE),
        breadcrumb_label: "ตัวตรวจ Lean 4 (--trust=0) 7 ด่าน",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    route_zh: SiteRoute {
        canonical_path: POST_03_ZH_PATH,
        en_path: POST_03_EN_PATH,
        th_path: POST_03_TH_PATH,
        zh_path: POST_03_ZH_PATH,
        md_path: "/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/index.md",
        lang: "zh-Hans",
        title: "封堵 Lean 4 证明作弊：7 阶段 --trust=0 验证器 | NoHuman Lab",
        description: "拆解 7 阶段 Pure-Rust Lean 4.36 (--trust=0) 验证器如何拦截 10/10 红队证明作弊，并以 955 ms 中位耗时验证全部 24/24 形式化套件。",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_03_PUBLISHED_DATE),
        breadcrumb_label: "7 阶段 Lean 4 (--trust=0) 验证器",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // FORMAL VERIFICATION MONOGRAPH #2026-03",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มวิจัยการพิสูจน์ผล #2026-03",
    banner_title_zh: "+ DOSSIER CLASSIFICATION // 形式化验证专论 #2026-03",
    banner_right: "[ PURE-RUST #![forbid(unsafe_code)] · LEAN 4.36 (--trust=0) · 10/10 BLOCKED ]",
    toc_meta_lines: &[
        "KERNEL: LEAN 4.36.0 (--trust=0)",
        "RED-TEAM: 10/10 BLOCKED · 0 LEAKED",
        "SUITE: 24/24 PASS (955 ms MEDIAN)",
    ],
    card_title_en: "Stopping Lean 4 Proof Hacking: Inside Our 7-Stage Pure-Rust --trust=0 Verifier",
    card_title_th: "หยุด AI โกงบทพิสูจน์: ผ่าตัวตรวจ Pure-Rust Lean 4 (--trust=0) แบบ Fail-Closed 7 ด่าน",
    card_title_zh: "封堵 Lean 4 证明作弊：深入 7 阶段 Fail-Closed Pure-Rust --trust=0 验证器",
    summary_en: "Why Lean exit code 0 is not a proof, how 7 fail-closed stages (O_NOFOLLOW, lexer, i128 falsifier, prlimit, 128-bit nonce harness, --trust=0) block 10/10 exploits, and 24/24 live telemetry.",
    summary_th: "เหตุผลที่ exit code 0 ของ Lean ยังโกงได้, การสกัดช่องโหว่ครบ 10/10 ด้วยท่อ Pure-Rust 7 ด่าน (O_NOFOLLOW, Lexer, i128, prlimit, Nonce Harness, --trust=0) และผลรันจริง 24/24 ชุด",
    summary_zh: "剖析为何 Lean 退出码 0 绝不等于真实证明，7 阶段 Fail-Closed 流水线（O_NOFOLLOW、词法分析器、i128 证伪器、prlimit、128 位随机测试壳、--trust=0）如何拦截 10/10 漏洞，以及 24/24 实测遥测。",
    badge_primary_en: "24/24 (--trust=0)",
    badge_primary_th: "24/24 พิสูจน์แท้",
    badge_primary_zh: "24/24 (--trust=0)",
    badge_primary_is_alert: false,
    badge_secondary_en: "10/10 Exploits Blocked",
    badge_secondary_th: "สกัด 10/10 ช่องโหว่",
    badge_secondary_zh: "10/10 红队拦截",
    read_time_en: "8 min read",
    read_time_th: "อ่าน 8 นาที",
    read_time_zh: "阅读 8 分钟",
    figures: &POST_03_FIGURES,
};

pub const POST_04: PostEntry = PostEntry {
    id: "04",
    dossier_code: "#2026-04",
    report_number: "NHL-TR-2026-04",
    bibtex_key: "nohumanlab2026rtx5090_sub7ms_qwen4",
    published_date: POST_04_PUBLISHED_DATE,
    en_slug: "2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b",
    th_slug: "2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th",
    zh_slug: "2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh",
    content_en_file: "2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b.md",
    content_th_file: "2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th.md",
    content_zh_file: "2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh.md",
    route_en: SiteRoute {
        canonical_path: POST_04_EN_PATH,
        en_path: POST_04_EN_PATH,
        th_path: POST_04_TH_PATH,
        zh_path: POST_04_ZH_PATH,
        md_path: "/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.md",
        lang: "en",
        title: "Sub-7ms Qwen4-35B-A3B on RTX 5090: Silicon & v17–v19 | NoHuman Lab",
        description: "How v16.6 hits 6.985 ms/step (639.57 tok/s code, -754 MiB VRAM) on 1× RTX 5090 by cutting a 676 µs FlashInfer CPU gap by 98.2% ($0.28).",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_04_PUBLISHED_DATE),
        breadcrumb_label: "Sub-7ms RTX 5090 Qwen4-35B",
        include_rehoboam_js: false,
        preload_serif: true,
    },
    route_th: SiteRoute {
        canonical_path: POST_04_TH_PATH,
        en_path: POST_04_EN_PATH,
        th_path: POST_04_TH_PATH,
        zh_path: POST_04_ZH_PATH,
        md_path: "/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/index.md",
        lang: "th",
        title: "ทะลุต่ำกว่า 7ms Qwen4-35B-A3B บน RTX 5090 & แผน v17–v19 | NoHuman Lab",
        description: "เบื้องหลัง v16.6 กด Qwen4-35B เหลือ 6.985 ms/step (โค้ด 639.57 tok/s, ลด VRAM -754 MiB) บน RTX 5090 หลังตัดช่องว่าง CPU 676 µs ลง 98.2%",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_04_PUBLISHED_DATE),
        breadcrumb_label: "Qwen4-35B ต่ำกว่า 7ms บน RTX 5090",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    route_zh: SiteRoute {
        canonical_path: POST_04_ZH_PATH,
        en_path: POST_04_EN_PATH,
        th_path: POST_04_TH_PATH,
        zh_path: POST_04_ZH_PATH,
        md_path: "/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/index.md",
        lang: "zh-Hans",
        title: "单卡 RTX 5090 亚 7ms Qwen4-35B-A3B 与 v17–v19 路线图 | NoHuman Lab",
        description: "解析 v16.6 如何将 RTX 5090 上 Qwen4-35B 步长压入 6.985 ms（代码 639.57 tok/s，显存 -754 MiB），并消除 98.2% 的 676 µs CPU 规划间隙。",
        lastmod: SITE_LASTMOD_DATE,
        published_date: Some(POST_04_PUBLISHED_DATE),
        breadcrumb_label: "RTX 5090 亚 7ms Qwen4-35B",
        include_rehoboam_js: false,
        preload_serif: false,
    },
    banner_title_en: "+ DOSSIER CLASSIFICATION // BLACKWELL SM120 MONOGRAPH #2026-04",
    banner_title_th: "+ DOSSIER CLASSIFICATION // แฟ้มวิจัยซิลิคอน BLACKWELL SM120 #2026-04",
    banner_title_zh: "+ DOSSIER CLASSIFICATION // BLACKWELL SM120 硅片专论 #2026-04",
    banner_right: "[ 1× RTX 5090 (SM120) · 6.985 ms/step · 15/15 STEP WINS ]",
    toc_meta_lines: &[
        "SILICON: 1× RTX 5090 32GB (SM120)",
        "STEP WALL: 6.985 ms/step (1.314×)",
        "DRAFT GAP: 676 µs -> 12 µs (-98.2%)",
    ],
    card_title_en: "Sub-7ms Speculative Decoding for Qwen4-35B-A3B on a Single RTX 5090: Silicon Dissection & v17–v19 Roadmap",
    card_title_th: "ทะลุต่ำกว่า 7 ms/step สำหรับ Qwen4-35B-A3B บน RTX 5090 ใบเดียว: ผ่าซิลิคอนและแผนงาน v17–v19",
    card_title_zh: "单卡 RTX 5090 上 Qwen4-35B-A3B 突破亚 7ms 投机解码：硅片剖析与 v17–v19 路线图",
    summary_en: "Same-GPU paired A/B cuts step wall to 6.985 ms/step (1.314×, 639.57 tok/s agentic code, -754 to -926 MiB VRAM) by eliminating a 676 µs FlashInfer CPU planning gap (-98.2% across 4 hosts), plus H200 NO_GO lessons and CUPTI v17–v19 roadmap.",
    summary_th: "ทดสอบ Paired A/B บน RTX 5090 ใบเดียวกดเวลาสเต็ปเหลือ 6.985 ms/step (1.314×, โค้ด 639.57 tok/s, ลด VRAM -754 ถึง -926 MiB) หลังตัดช่องว่าง CPU 676 µs ลง -98.2% ซ้ำครบ 4 โฮสต์ พร้อมบทเรียน H200 NO_GO และแผน v17–v19",
    summary_zh: "单卡 RTX 5090 同卡配对 A/B 将每步墙钟压至 6.985 ms/step（1.314×，代码 639.57 tok/s，显存 -754 至 -926 MiB），在四台独立节点复现消除 676 µs FlashInfer CPU 间隙（-98.2%），并附 H200 NO_GO 教训与 CUPTI v17–v19 路线图。",
    badge_primary_en: "6.985 ms/step · 640 tok/s",
    badge_primary_th: "6.985 ms/step · โค้ด 640 t/s",
    badge_primary_zh: "6.985 ms/step · 代码 640 t/s",
    badge_primary_is_alert: false,
    badge_secondary_en: "-98.2% CPU Gap · $0.28",
    badge_secondary_th: "ลดช่องว่าง CPU 98.2% · $0.28",
    badge_secondary_zh: "CPU 间隙 -98.2% · $0.28",
    read_time_en: "10 min read",
    read_time_th: "อ่าน 10 นาที",
    read_time_zh: "阅读 10 分钟",
    figures: &POST_04_FIGURES,
};

/// Canonical trilingual dossier catalog ordered newest-first for `/posts/`, `feed.xml`, and `llms.txt`.
pub const POSTS: [PostEntry; 4] = [POST_04, POST_03, POST_02, POST_01];

/// Finds a registered dossier by its English, Thai, or Simplified Chinese canonical path.
pub fn find_post_by_path(canonical_path: &str) -> Option<&'static PostEntry> {
    POSTS.iter().find(|p| {
        p.route_en.canonical_path == canonical_path
            || p.route_th.canonical_path == canonical_path
            || p.route_zh.canonical_path == canonical_path
    })
}

fn render_dossier_card(post: &PostEntry, lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let route = post.route_for(site_lang);
    let href = route.canonical_path;
    let md_href = route.md_path;
    let (title_raw, summary_raw, badge1_raw, badge2_raw, read_raw, cta) = match site_lang {
        SiteLang::Th => (
            post.card_title_th,
            post.summary_th,
            post.badge_primary_th,
            post.badge_secondary_th,
            post.read_time_th,
            "อ่านแฟ้มวิจัยฉบับเต็ม →",
        ),
        SiteLang::Zh => (
            post.card_title_zh,
            post.summary_zh,
            post.badge_primary_zh,
            post.badge_secondary_zh,
            post.read_time_zh,
            "阅读完整研究档案 →",
        ),
        SiteLang::En => (
            post.card_title_en,
            post.summary_en,
            post.badge_primary_en,
            post.badge_secondary_en,
            post.read_time_en,
            "Read Full Dossier →",
        ),
    };
    let title = html_escape(title_raw);
    let summary = html_escape(summary_raw);
    let badge1 = html_escape(badge1_raw);
    let badge1_cls = if post.badge_primary_is_alert {
        "badge-intercept"
    } else {
        "badge-sealed"
    };
    let badge2 = html_escape(badge2_raw);
    let read_time = html_escape(read_raw);
    let mut alt_buttons = String::new();
    for alt in site_lang.alt_langs() {
        let alt_href = post.route_for(alt).canonical_path;
        let alt_lbl = match alt {
            SiteLang::En => "EN →",
            SiteLang::Th => "TH →",
            SiteLang::Zh => "中文 →",
        };
        alt_buttons.push_str(&format!(
            "\n          <a class=\"btn-secondary\" href=\"{alt_href}\">{alt_lbl}</a>"
        ));
    }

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
          <a class="btn-primary" href="{href}">{cta}</a>{alt_buttons}
          <a class="pill-btn" href="{md_href}">Markdown</a>
        </div>
      </article>"##,
        code = post.dossier_code,
        date = post.published_date,
    )
}

/// Renders the Research Dossiers catalog strip embedded under Home `#research`.
pub fn build_home_dossier_strip(lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let count = POSTS.len();
    let (heading, all_href, all_lbl) = match site_lang {
        SiteLang::Th => (
            format!("คลังแฟ้มวิจัยล่าสุด ({count} ชิ้น · EN / TH / 中文)"),
            POSTS_INDEX_TH_PATH,
            "เปิดคลังแฟ้มวิจัยทั้งหมด →",
        ),
        SiteLang::Zh => (
            format!("已发布研究档案（共 {count} 篇 · EN / TH / 中文）"),
            POSTS_INDEX_ZH_PATH,
            "浏览全部研究档案 →",
        ),
        SiteLang::En => (
            format!("Published Research Dossiers ({count} · EN / TH / 中文)"),
            POSTS_INDEX_EN_PATH,
            "Browse All Dossiers →",
        ),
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

/// Renders the dedicated trilingual Research Index pages (`/posts/`, `/th/posts/`, `/zh/posts/`).
pub fn build_posts_index_main(lang: &str) -> String {
    let mut cards = String::new();
    for post in &POSTS {
        cards.push_str(&render_dossier_card(post, lang));
        cards.push('\n');
    }
    match SiteLang::from_tag(lang) {
        SiteLang::Th => format!(
            r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB ARCHIVE // คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลจริง</span>
    <span>VERIFIED SILICON · LEAN 4 (--trust=0) · SHA-256 SEALED</span>
  </div>
  <main id="main-content" class="container security-main posts-index-main">
    <div data-reveal>
      <div class="eyebrow">+ RESEARCH DOSSIERS · TRILINGUAL EN / TH / 中文</div>
      <h1 class="security-title">คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลเชิงประจักษ์</h1>
      <p class="chronicle-lead">ทุกบทความสร้างจากข้อมูลวัดผลบนซิลิคอนจริงและบทพิสูจน์ทางคณิตศาสตร์ที่ตรวจย้อนกลับได้ — พร้อมไฟล์ Markdown สะอาดและรหัสตรวจสอบ SHA-256 ({BENCH_SPEEDUP_NUM}× SM90 · {BENCH_VRAM_CUT_PCT} VRAM · {BENCH_H200_PROOF})</p>
    </div>
    <div class="dossier-catalog-grid">
{cards}    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/th/chronicle/">อ่านบันทึกจุดกำเนิดและสถาปัตยกรรม →</a>
      <a class="btn-secondary" href="/feed.xml">ติดตาม Atom Feed (EN+TH+ZH) →</a>
      <a class="btn-secondary" href="/th/">กลับหน้าหลักแบบโต้ตอบ →</a>
    </div>
  </main>"##
        ),
        SiteLang::Zh => format!(
            r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB ARCHIVE // 硅片实证与形式化验证研究档案</span>
    <span>VERIFIED SILICON · LEAN 4 (--trust=0) · SHA-256 SEALED</span>
  </div>
  <main id="main-content" class="container security-main posts-index-main">
    <div data-reveal>
      <div class="eyebrow">+ RESEARCH DOSSIERS · TRILINGUAL EN / TH / 中文</div>
      <h1 class="security-title">研究档案与实证复盘总览</h1>
      <p class="chronicle-lead">全部专论均立足裸金属硅片实测与可审计的数学证明——同步提供纯净 Markdown 镜像与 FIPS 180-4 SHA-256 校验清单（{BENCH_SPEEDUP_NUM}× SM90 · {BENCH_VRAM_CUT_PCT} VRAM · {BENCH_H200_PROOF}）。</p>
    </div>
    <div class="dossier-catalog-grid">
{cards}    </div>
    <div class="chronicle-actions reveal-d2" data-reveal>
      <a class="btn-primary" href="/zh/chronicle/">阅读实验室起源与架构纪要 →</a>
      <a class="btn-secondary" href="/feed.xml">订阅 Atom Feed（EN+TH+ZH） →</a>
      <a class="btn-secondary" href="/zh/">返回交互式首页 →</a>
    </div>
  </main>"##
        ),
        SiteLang::En => format!(
            r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB ARCHIVE // EMPIRICAL RESEARCH DOSSIERS</span>
    <span>VERIFIED SILICON · LEAN 4 (--trust=0) · SHA-256 SEALED</span>
  </div>
  <main id="main-content" class="container security-main posts-index-main">
    <div data-reveal>
      <div class="eyebrow">+ RESEARCH DOSSIERS · TRILINGUAL EN / TH / 中文</div>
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
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{
        build_posts_index_main, find_post_by_path, POSTS, POST_01_EN_PATH, POST_02_TH_PATH,
        POST_03_EN_PATH, POST_03_ZH_PATH, POST_04_EN_PATH, POST_04_TH_PATH, POST_04_ZH_PATH,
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
        assert_eq!(find_post_by_path(POST_03_ZH_PATH).map(|p| p.id), Some("03"));
        assert_eq!(find_post_by_path(POST_04_EN_PATH).map(|p| p.id), Some("04"));
        assert_eq!(find_post_by_path(POST_04_TH_PATH).map(|p| p.id), Some("04"));
        assert_eq!(find_post_by_path(POST_04_ZH_PATH).map(|p| p.id), Some("04"));
        assert!(find_post_by_path("/nonexistent/").is_none());
        assert_eq!(POSTS.len(), 4);
    }

    #[test]
    fn posts_index_renders_all_three_languages_with_all_dossiers() {
        let en = build_posts_index_main("en");
        let th = build_posts_index_main("th");
        let zh = build_posts_index_main("zh-Hans");
        assert!(en.contains("#2026-04") && en.contains("#2026-03") && en.contains("#2026-02") && en.contains("#2026-01"));
        assert!(th.contains("#2026-04") && th.contains("#2026-03") && th.contains("#2026-02") && th.contains("#2026-01"));
        assert!(zh.contains("#2026-04") && zh.contains("#2026-03") && zh.contains("#2026-02") && zh.contains("#2026-01"));
        assert!(en.contains("/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.md"));
        assert!(th.contains("/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/index.md"));
        assert!(zh.contains("/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/index.md"));
        assert!(en.contains("/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md"));
        assert!(th.contains("/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.md"));
        assert!(zh.contains("/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/index.md"));
        assert!(en.contains("/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md"));
        assert!(th.contains("/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.md"));
        assert!(zh.contains("/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/index.md"));
    }
}
