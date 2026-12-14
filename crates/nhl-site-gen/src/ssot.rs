// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Single Source of Truth (`SSOT`) for site identity, Strict CSP policy, bilingual nav/HUD copy,
//! interactive instrument specifications, and shared brand markup.

use crate::markdown::html_escape;
use crate::posts_catalog::{
    POST_01, POST_02, POST_03, POST_04, ROUTE_POSTS_EN, ROUTE_POSTS_TH, ROUTE_POSTS_ZH,
};

pub use crate::posts_catalog::{
    POSTS_INDEX_EN_PATH, POSTS_INDEX_TH_PATH, POSTS_INDEX_ZH_PATH, POST_01_EN_PATH as POST_EN_PATH,
    POST_01_PUBLISHED_DATE as POST_PUBLISHED_DATE, POST_01_TH_PATH as POST_TH_PATH,
    POST_01_ZH_PATH, POST_02_EN_PATH, POST_02_PUBLISHED_DATE, POST_02_TH_PATH, POST_02_ZH_PATH,
    POST_03_EN_PATH, POST_03_PUBLISHED_DATE, POST_03_TH_PATH, POST_03_ZH_PATH, POST_04_EN_PATH,
    POST_04_PUBLISHED_DATE, POST_04_TH_PATH, POST_04_ZH_PATH,
};

/// Single Source of Truth for all supported site languages (`EN` / `TH` / `ZH-Hans`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteLang {
    En,
    Th,
    Zh,
}

impl SiteLang {
    pub const ALL: [Self; 3] = [Self::En, Self::Th, Self::Zh];

    pub const fn from_tag(tag: &str) -> Self {
        let b = tag.as_bytes();
        let has_boundary = b.len() == 2 || (b.len() > 2 && b[2] == b'-');
        if has_boundary
            && b[0].eq_ignore_ascii_case(&b't')
            && b[1].eq_ignore_ascii_case(&b'h')
        {
            Self::Th
        } else if has_boundary
            && b[0].eq_ignore_ascii_case(&b'z')
            && b[1].eq_ignore_ascii_case(&b'h')
        {
            Self::Zh
        } else {
            Self::En
        }
    }

    pub const fn html_lang(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Th => "th",
            Self::Zh => "zh-Hans",
        }
    }

    pub const fn scholar_lang(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Th => "th",
            Self::Zh => "zh",
        }
    }

    pub const fn og_locale(self) -> &'static str {
        match self {
            Self::En => "en_US",
            Self::Th => "th_TH",
            Self::Zh => "zh_CN",
        }
    }

    pub const fn og_alt_locales(self) -> [&'static str; 2] {
        match self {
            Self::En => ["th_TH", "zh_CN"],
            Self::Th => ["en_US", "zh_CN"],
            Self::Zh => ["en_US", "th_TH"],
        }
    }

    pub const fn alt_langs(self) -> [Self; 2] {
        match self {
            Self::En => [Self::Th, Self::Zh],
            Self::Th => [Self::En, Self::Zh],
            Self::Zh => [Self::En, Self::Th],
        }
    }

    pub const fn short_pill_label(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Th => "TH",
            Self::Zh => "中文",
        }
    }

    pub const fn switch_aria_label(self) -> &'static str {
        match self {
            Self::En => "Switch to English",
            Self::Th => "สลับเป็นภาษาไทย",
            Self::Zh => "切换到简体中文",
        }
    }

    pub const fn reader_switch_label(self) -> &'static str {
        match self {
            Self::En => "Read in English (EN) →",
            Self::Th => "อ่านฉบับภาษาไทย (TH) →",
            Self::Zh => "阅读简体中文版 (中文) →",
        }
    }

    pub const fn home_path(self) -> &'static str {
        match self {
            Self::En => "/",
            Self::Th => "/th/",
            Self::Zh => "/zh/",
        }
    }

    pub const fn posts_path(self) -> &'static str {
        match self {
            Self::En => POSTS_INDEX_EN_PATH,
            Self::Th => POSTS_INDEX_TH_PATH,
            Self::Zh => POSTS_INDEX_ZH_PATH,
        }
    }

    pub const fn chronicle_path(self) -> &'static str {
        match self {
            Self::En => "/chronicle/",
            Self::Th => "/th/chronicle/",
            Self::Zh => "/zh/chronicle/",
        }
    }

    pub const fn security_path(self) -> &'static str {
        match self {
            Self::En => "/security/",
            Self::Th => "/th/security/",
            Self::Zh => "/zh/security/",
        }
    }
}

pub const CANONICAL_ORIGIN: &str = "https://nohumanlab.com";
pub const WWW_ORIGIN: &str = "https://www.nohumanlab.com";

pub fn preview_origin() -> String {
    std::env::var("NHL_PREVIEW_ORIGIN")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .unwrap_or_else(|| CANONICAL_ORIGIN.to_string())
}
pub const SITE_NAME: &str = "NoHuman Lab";
pub const GITHUB_ORG_URL: &str = "https://github.com/nohumanlab";
pub const BENCH_REPO_URL: &str = "https://github.com/nohumanlab/hopper-nvfp4-moe-bench";
pub const SGLANG_PR_55424_URL: &str = "https://github.com/sgl-project/sglang/pull/55424";
pub const SGLANG_PR_55424_TAG: &str = "SGLANG PR #55424";
pub const SGLANG_PR_55476_URL: &str = "https://github.com/sgl-project/sglang/pull/55476";
pub const SGLANG_PR_55476_TAG: &str = "SGLANG PR #55476";
pub const BENCH_PPL_GATE_PCT: &str = "<=1.25%";
pub const LINKEDIN_COMPANY_URL: Option<&str> = Some("https://www.linkedin.com/company/nohumanlab");
pub const X_PROFILE_URL: Option<&str> = Some("https://x.com/NoHumanLabAI");
pub const X_HANDLE: Option<&str> = Some("@NoHumanLabAI");
pub const HUGGINGFACE_ORG_URL: Option<&str> = Some("https://huggingface.co/nohumanlab");
pub const FACEBOOK_PAGE_URL: Option<&str> = Some("https://www.facebook.com/nohumanlab");
pub const OFFICIAL_SAME_AS_URLS: [Option<&str>; 5] = [
    Some(GITHUB_ORG_URL),
    HUGGINGFACE_ORG_URL,
    LINKEDIN_COMPANY_URL,
    X_PROFILE_URL,
    FACEBOOK_PAGE_URL,
];
pub const APEX_URL: &str = "https://apex.nohumanlab.com";
pub const MIRROR_URL: &str = "https://mirror.nohumanlab.com";
pub const CONTACT_EMAIL: &str = "hello@nohumanlab.com";
pub const SECURITY_EMAIL: &str = "security@nohumanlab.com";
pub const LAB_CITY_EN: &str = "Bangkok";
pub const LAB_COUNTRY_CODE: &str = "TH";
pub const LAB_LOCATION_EN: &str = "Bangkok, Thailand";
pub const LAB_LOCATION_TH: &str = "กรุงเทพฯ, ประเทศไทย";
pub const LAB_LOCATION_ZH: &str = "泰国曼谷";
macro_rules! dm_term_en { () => { "Digital Minds" }; }
macro_rules! dm_term_th { () => { "ผู้รับรู้ดิจิทัล (Digital Minds)" }; }
macro_rules! dm_term_zh { () => { "数字心智（Digital Minds）" }; }
macro_rules! lab_minds_en { () => { concat!("6 Sovereign ", $crate::ssot::dm_term_en!()) }; }
macro_rules! lab_minds_th_short { () => { "ผู้รับรู้ดิจิทัลเฉพาะทาง 6 ตน" }; }
macro_rules! lab_minds_th { () => { concat!(lab_minds_th_short!(), " (", $crate::ssot::dm_term_en!(), ")") }; }
macro_rules! lab_minds_zh_short { () => { "6 位主权数字心智" }; }
macro_rules! lab_minds_zh { () => { concat!(lab_minds_zh_short!(), "（", $crate::ssot::dm_term_en!(), "）") }; }
pub(crate) use {dm_term_en, lab_minds_en, lab_minds_th_short, lab_minds_zh_short};

pub const DIGITAL_MINDS_EN: &str = dm_term_en!();
pub const DIGITAL_MINDS_TH: &str = dm_term_th!();
pub const DIGITAL_MINDS_ZH: &str = dm_term_zh!();
pub const LAB_MINDS_EN: &str = lab_minds_en!();
pub const LAB_MINDS_TH_SHORT: &str = lab_minds_th_short!();
pub const LAB_MINDS_TH: &str = lab_minds_th!();
pub const LAB_MINDS_ZH_SHORT: &str = lab_minds_zh_short!();
pub const LAB_MINDS_ZH: &str = lab_minds_zh!();
pub const LAB_TOPOLOGY_SHORT_EN: &str =
    concat!("1 Human Principal · ", lab_minds_en!(), " · 1 Split-Trust Reality Engine (Rehoboam)");
pub const LAB_TOPOLOGY_SHORT_TH: &str =
    concat!("มนุษย์ผู้ก่อตั้ง 1 คน · ", lab_minds_th!(), " · เครื่องจักรพิสูจน์ความจริง 1 ระบบ (Rehoboam — Split-Trust Reality Engine)");
pub const LAB_TOPOLOGY_SHORT_ZH: &str =
    concat!("1 位人类首席架构师 · ", lab_minds_zh!(), " · 1 座分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）");
pub const FOOTER_TAGLINE: &str =
    concat!("· Bangkok, TH · 1 Human · 6 ", dm_term_en!(), " · 1 Reality Engine · Rust + WASM · SHA-256 Sealed");

#[derive(Clone, Copy)]
pub struct CollabTrack {
    pub tag: &'static str,
    pub title_en: &'static str,
    pub body_en: &'static str,
    pub title_th: &'static str,
    pub body_th: &'static str,
    pub title_zh: &'static str,
    pub body_zh: &'static str,
}

pub const COLLAB_TRACKS: [CollabTrack; 3] = [
    CollabTrack {
        tag: "01 // BENCHMARKS",
        title_en: "Joint Silicon & Formal-Proof Benchmarks",
        body_en: "Shared bare-metal Hopper/Blackwell kernel suites and Lean 4 (--trust=0) verification tasks published with reproducible SHA-256 receipts.",
        title_th: "โจทย์วัดผลซิลิคอนและการพิสูจน์สมการร่วมกัน",
        body_th: "พัฒนาชุดทดสอบเคอร์เนล GPU (Hopper/Blackwell) หรือด่านตรวจ Lean 4 (--trust=0) ร่วมกันพร้อมเผยแพร่หลักฐานวัดผลและรหัส SHA-256 ที่ตรวจซ้ำได้",
        title_zh: "联合硅片与形式化验证基准",
        body_zh: "共建裸金属 Hopper/Blackwell 算子基准套件与 Lean 4 (--trust=0) 形式化验证任务，并公开发布可复现的 SHA-256 验证回执。",
    },
    CollabTrack {
        tag: "02 // COMPUTE",
        title_en: "Compute & Bare-Metal Hardware Grants",
        body_en: "Direct H100/H200/SM100 silicon allocation or dedicated CPU verification compute backing public empirical dossiers and upstream SGLang kernels.",
        title_th: "สนับสนุนฮาร์ดแวร์และชั่วโมงคำนวณวิจัย",
        body_th: "ทุนจัดสรรเครื่อง H100/H200/SM100 หรือคลัสเตอร์ CPU สำหรับงานพิสูจน์คณิตศาสตร์ เพื่อรองรับแฟ้มวิจัยเปิดสาธารณะและเคอร์เนลสาย Upstream SGLang",
        title_zh: "算力资助与裸金属硬件支持",
        body_zh: "直接提供 H100/H200/SM100 裸金属算力或专用 CPU 形式化验证集群，支持公开实证研究档案与上游 SGLang 算子贡献。",
    },
    CollabTrack {
        tag: "03 // RED-TEAM",
        title_en: "External Red-Team & Verifier Audits",
        body_en: "Adversarial stress-testing of split-trust evaluators, Pure-Rust verification cartridges, and soundness boundaries — responsible disclosure welcome.",
        title_th: "ทดสอบเจาะด่านตรวจและประเมินสถาปัตยกรรม",
        body_th: "ร่วมทดสอบเชิงรุก (Red-Team) เพื่อค้นหาช่องโหว่ในตัวตรวจแยกอำนาจ ตลับ Pure-Rust และกรอบความปลอดภัย พร้อมเปิดรับการแจ้งช่องโหว่อย่างรับผิดชอบ",
        title_zh: "外部红队对抗与验证器审计",
        body_zh: "针对分权评估器、Pure-Rust 验证卡匣与可靠性边界开展对抗压力测试，欢迎通过负责任披露渠道提交安全报告。",
    },
];

pub const COLLAB_BOUNDARY_EN: &str =
    "Intentional 1 · 6 · 1 compact lab topology — no headcount hiring or bespoke agency consulting.";
pub const COLLAB_BOUNDARY_TH: &str =
    "คงขนาดโครงสร้างแล็บ 1 · 6 · 1 ตามเจตจำนง — ไม่เปิดรับสมัครบุคลากรเพิ่มและไม่รับงานที่ปรึกษาพัฒนาซอฟต์แวร์ทั่วไป";
pub const COLLAB_BOUNDARY_ZH: &str =
    "坚持 1 · 6 · 1 精干实验室拓扑 — 不扩招常规人力，不承接通用定制外包咨询。";

pub const SITE_LASTMOD_DATE: &str = "2026-12-14";
pub const CHRONICLE_PUBLISHED_DATE: &str = "2026-11-25";

pub const ENTITY_ALTERNATE_NAMES: [&str; 2] = ["nohumanlab", "nohumanlab.com"];
pub const ENTITY_DISAMBIGUATION_EN: &str = concat!(
    "Independent ",
    dm_term_en!(),
    " and formal verification research lab in Bangkok, Thailand (nohumanlab.com) operated by 1 Human Principal, ",
    lab_minds_en!(),
    ", and 1 non-agentic Split-Trust Reality Engine (Rehoboam) engineering Bounded Recursive Self-Improvement, Hopper SM90 GPU kernels, Pure-Std Rust verifiers, and Lean 4 (--trust=0) proofs."
);
pub const ENTITY_DISAMBIGUATION_TH: &str = concat!(
    "แล็บวิจัยอิสระด้านวิศวกรรม",
    dm_term_th!(),
    " และการพิสูจน์ผลอย่างเป็นทางการในกรุงเทพฯ ประเทศไทย (nohumanlab.com) ขับเคลื่อนด้วยมนุษย์ผู้ก่อตั้ง 1 คน ",
    lab_minds_th_short!(),
    " และเครื่องจักรพิสูจน์ความจริง 1 ระบบ (Rehoboam — Split-Trust Reality Engine) เพื่อพัฒนา Bounded Recursive Self-Improvement, เคอร์เนล Hopper SM90 GPU, ตัวตรวจ Pure-Std Rust และบทพิสูจน์ Lean 4 (--trust=0)"
);
pub const ENTITY_DISAMBIGUATION_ZH: &str = concat!(
    "位于泰国曼谷的独立",
    dm_term_zh!(),
    "与形式化验证实验室（nohumanlab.com），采用 1 位人类首席架构师、",
    lab_minds_zh_short!(),
    "与 1 座非智能体分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）架构，专注受界递归自我改进（Bounded RSI）、Hopper SM90 GPU 算子、Pure-Std Rust 验证器与 Lean 4 (--trust=0) 形式化证明。"
);
pub const ENTITY_KNOWS_ABOUT: [&str; 8] = [
    "Bounded Recursive Self-Improvement",
    "NVIDIA Hopper SM90 CUDA Kernels",
    "NVFP4 Mixture-of-Experts Optimization",
    "Lean 4 Formal Verification",
    "Pure-Std Rust Systems Engineering",
    "Split-Trust Evaluation Verifiers",
    "Simulated Pre-Flight Worlds",
    "Cryptographic Hash-Chained Memory",
];

#[derive(Clone, Copy)]
pub struct SiteRoute {
    pub canonical_path: &'static str,
    pub en_path: &'static str,
    pub th_path: &'static str,
    pub zh_path: &'static str,
    pub md_path: &'static str,
    pub lang: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub lastmod: &'static str,
    pub published_date: Option<&'static str>,
    pub breadcrumb_label: &'static str,
    pub include_rehoboam_js: bool,
    pub preload_serif: bool,
}

impl SiteRoute {
    pub const fn path_for(&self, lang: SiteLang) -> &'static str {
        match lang {
            SiteLang::En => self.en_path,
            SiteLang::Th => self.th_path,
            SiteLang::Zh => self.zh_path,
        }
    }
}

pub const ROUTE_HOME_EN: SiteRoute = SiteRoute {
    canonical_path: "/",
    en_path: "/",
    th_path: "/th/",
    zh_path: "/zh/",
    md_path: "/index.md",
    lang: "en",
    title: "NoHuman Lab — We Do Not Predict the Future. We Author It.",
    description: "We do not predict the future. We author it. Bounded recursive self-improvement verified by bare-metal silicon and Lean 4 (--trust=0) proofs.",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "Home",
    include_rehoboam_js: true,
    preload_serif: true,
};

pub const ROUTE_HOME_TH: SiteRoute = SiteRoute {
    canonical_path: "/th/",
    en_path: "/",
    th_path: "/th/",
    zh_path: "/zh/",
    md_path: "/th/index.md",
    lang: "th",
    title: "NoHuman Lab — เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียนมันขึ้นมา",
    description: "We do not predict the future. We author it. — สถาปัตยกรรม Bounded Recursive Self-Improvement ที่ล็อกผลลัพธ์ด้วยคณิตศาสตร์และซิลิคอนจริง",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "หน้าหลัก",
    include_rehoboam_js: true,
    preload_serif: false,
};

pub const ROUTE_HOME_ZH: SiteRoute = SiteRoute {
    canonical_path: "/zh/",
    en_path: "/",
    th_path: "/th/",
    zh_path: "/zh/",
    md_path: "/zh/index.md",
    lang: "zh-Hans",
    title: "NoHuman Lab — 我们不预测未来，我们执笔未来。",
    description: "NoHuman Lab 受界递归自我改进（Bounded RSI）架构：以 H200 裸金属硅片实测与 Lean 4 (--trust=0) 形式化验证锁定 1.01 PF/s 吞吐与 -39% 显存。",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "首页",
    include_rehoboam_js: true,
    preload_serif: false,
};

pub const ROUTE_CHRONICLE_EN: SiteRoute = SiteRoute {
    canonical_path: "/chronicle/",
    en_path: "/chronicle/",
    th_path: "/th/chronicle/",
    zh_path: "/zh/chronicle/",
    md_path: "/chronicle/index.md",
    lang: "en",
    title: "Origin & Architectural Chronicle | NoHuman Lab",
    description: "Verified origin monograph of NoHuman Lab: SHA-256 exocortex memory, 360-article guardrails, simulated worlds, and 1.01 PF/s Hopper SM90 silicon.",
    lastmod: SITE_LASTMOD_DATE,
    published_date: Some(CHRONICLE_PUBLISHED_DATE),
    breadcrumb_label: "Origin Chronicle",
    include_rehoboam_js: false,
    preload_serif: true,
};

pub const ROUTE_CHRONICLE_TH: SiteRoute = SiteRoute {
    canonical_path: "/th/chronicle/",
    en_path: "/chronicle/",
    th_path: "/th/chronicle/",
    zh_path: "/zh/chronicle/",
    md_path: "/th/chronicle/index.md",
    lang: "th",
    title: "จุดกำเนิดและสถาปัตยกรรม | NoHuman Lab",
    description: "บันทึกจุดกำเนิดจริงของ NoHuman Lab พร้อมป้ายสถานะความจริง 3 ระดับ: สมองซีกที่สาม รัฐธรรมนูญ 360 มาตรา โลกจำลอง และเคอร์เนล 1.01 PF/s",
    lastmod: SITE_LASTMOD_DATE,
    published_date: Some(CHRONICLE_PUBLISHED_DATE),
    breadcrumb_label: "จุดกำเนิดและสถาปัตยกรรม",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_CHRONICLE_ZH: SiteRoute = SiteRoute {
    canonical_path: "/zh/chronicle/",
    en_path: "/chronicle/",
    th_path: "/th/chronicle/",
    zh_path: "/zh/chronicle/",
    md_path: "/zh/chronicle/index.md",
    lang: "zh-Hans",
    title: "起源与架构纪要 | NoHuman Lab",
    description: "NoHuman Lab 真实起源与架构纪要（三级证据标注）：SHA-256 第三半球记忆体、360 条宪章护栏、离线推演世界与 1.01 PF/s Hopper SM90 硅片实证。",
    lastmod: SITE_LASTMOD_DATE,
    published_date: Some(CHRONICLE_PUBLISHED_DATE),
    breadcrumb_label: "起源与架构",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_SECURITY_EN: SiteRoute = SiteRoute {
    canonical_path: "/security/",
    en_path: "/security/",
    th_path: "/th/security/",
    zh_path: "/zh/security/",
    md_path: "/security/index.md",
    lang: "en",
    title: "Security & Verification Standards | NoHuman Lab",
    description: "Cryptographic SHA-256 reproducibility, Pure-Std Rust zero-unsafe verification, strict zero-inline CSP, and RFC 9116 disclosure.",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "Security & Verification",
    include_rehoboam_js: false,
    preload_serif: true,
};

pub const ROUTE_SECURITY_TH: SiteRoute = SiteRoute {
    canonical_path: "/th/security/",
    en_path: "/security/",
    th_path: "/th/security/",
    zh_path: "/zh/security/",
    md_path: "/th/security/index.md",
    lang: "th",
    title: "มาตรฐานความปลอดภัยและการพิสูจน์ผล | NoHuman Lab",
    description: "การตรวจสอบซ้ำระดับ SHA-256 ด้วย Pure-Std Rust นโยบาย Strict Zero-Inline CSP ไร้ตัวติดตาม และช่องทางแจ้งช่องโหว่ตามมาตรฐาน RFC 9116",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "ความปลอดภัยและการพิสูจน์ผล",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_SECURITY_ZH: SiteRoute = SiteRoute {
    canonical_path: "/zh/security/",
    en_path: "/security/",
    th_path: "/th/security/",
    zh_path: "/zh/security/",
    md_path: "/zh/security/index.md",
    lang: "zh-Hans",
    title: "安全规范与形式化验证标准 | NoHuman Lab",
    description: "NoHuman Lab 安全与可复现验证标准：FIPS 180-4 SHA-256 清单、Pure-Std Rust 零不安全代码自检、Strict Zero-Inline CSP 与 RFC 9116 披露通道。",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "安全与验证标准",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_POST_EN: SiteRoute = POST_01.route_en;
pub const ROUTE_POST_TH: SiteRoute = POST_01.route_th;
pub const ROUTE_POST_ZH: SiteRoute = POST_01.route_zh;

pub const SITE_ROUTES: [SiteRoute; 24] = [
    ROUTE_HOME_EN,
    ROUTE_HOME_TH,
    ROUTE_HOME_ZH,
    ROUTE_POSTS_EN,
    ROUTE_POSTS_TH,
    ROUTE_POSTS_ZH,
    ROUTE_CHRONICLE_EN,
    ROUTE_CHRONICLE_TH,
    ROUTE_CHRONICLE_ZH,
    ROUTE_SECURITY_EN,
    ROUTE_SECURITY_TH,
    ROUTE_SECURITY_ZH,
    POST_04.route_en,
    POST_04.route_th,
    POST_04.route_zh,
    POST_03.route_en,
    POST_03.route_th,
    POST_03.route_zh,
    POST_02.route_en,
    POST_02.route_th,
    POST_02.route_zh,
    POST_01.route_en,
    POST_01.route_th,
    POST_01.route_zh,
];

pub const STAGE_TOP_FILES: [&str; 10] = [
    "404.html",
    "index.html",
    "index.md",
    "llms.txt",
    "llms-full.txt",
    "style.css",
    "favicon.svg",
    "feed.xml",
    "robots.txt",
    "sitemap.xml",
];

pub const INDEXNOW_ENDPOINT: &str = "https://api.indexnow.org/indexnow";
pub const INDEXNOW_KEY: &str = "f8e74a3e14fa8d690dca13177bf7b5d7";
pub const INDEXNOW_KEY_FILE: &str = "f8e74a3e14fa8d690dca13177bf7b5d7.txt";

pub const MANIFEST_EXTRA_TOP_FILES: [&str; 4] = [
    "CNAME",
    "_headers",
    "_redirects",
    INDEXNOW_KEY_FILE,
];
pub const MANIFEST_SUBDIRS: [&str; 7] = [".well-known", "assets", "chronicle", "posts", "security", "th", "zh"];

pub const BENCH_SPEEDUP_NUM: &str = "3.95";
pub const BENCH_VRAM_CUT_ABS: &str = "39.0";
pub const BENCH_VRAM_CUT_PCT: &str = "-39.0%";
pub const BENCH_MOE_LAT_CUT_PCT: &str = "47.5%";
// Verified SGLang PR #55476 live CUDA receipt (RTX 4000 Ada SM89: combined score_edges+walk
// 77.87 -> 14.34 us = -81.6% / 5.43x, fused unpacked TP merge 28.34 -> 12.78 us = 2.22x;
// H200 SXM: 25.31 -> 22.11 us = 1.14x; 35/35 CUDA tests pass).
pub const BENCH_DFLASH2_LAT_CUT_PCT: &str = "81.6%";
pub const BENCH_DFLASH2_SPEEDUP: &str = "5.43×";
pub const BENCH_DFLASH2_MERGE_SPEEDUP: &str = "2.22×";
pub const BENCH_LEAN_PROVED_PCT: &str = "100";
pub const BENCH_LEAN0_PROOFS: &str = "191";
pub const BENCH_SEALED_TRUTHS: &str = "224";
pub const BENCH_LEAN_TAG: &str = "191 Lean 4 (--trust=0) · 224 Sealed";
pub const BENCH_GATE_TAG: &str = "0 False-Green · $0.14 VoI Gate";
pub const BENCH_SM90_TAG: &str = "1,009.9 TFLOP/s · 0/45 Spills";
pub const BENCH_VRAM_TAG: &str = "1,602 vs 2,625 MiB · max_err=0.0";
pub const BENCH_H200_PROOF: &str = "1,009.9 TFLOP/s H200 · 0/45 Spills · 1,602 MiB @ M=8192";
pub const BENCH_SCOPE_MOE: &str = "NVFP4 Grouped MoE";
pub const BENCH_SCOPE_VRAM_M: &str = "M=8192";

pub const RSI_GEN0_PERF: &str = "256.0 TFLOP/s (EP=1 M=8192)";
pub const RSI_GEN1_GATE: &str = "-12.53% H200 Rejected ($0.14 Gate)";
pub const RSI_GEN2_PERF: &str = "631.9 TFLOP/s (2.47× vs Marlin)";
pub const RSI_GEN3_PERF: &str = "1,009.9 TFLOP/s (3.95× vs Marlin)";
pub const RSI_GEN4_PERF: &str = "1.16× Qwen3 Prefill · +0.774% PPL Δ";

pub const HSTS_HEADER_VALUE: &str = "max-age=63072000; includeSubDomains; preload";
pub const IMMUTABLE_CACHE_VALUE: &str = "public, max-age=31536000, immutable";
pub const CSP_REQUIRED_WASM_TOKEN: &str = "'wasm-unsafe-eval'";
pub const CSP_FORBIDDEN_INLINE_TOKEN: &str = "'unsafe-inline'";
pub const CSP_HEADER_VALUE: &str = "default-src 'self'; connect-src 'self' data:; img-src 'self' data:; font-src 'self' data:; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'; base-uri 'self'; form-action 'none'; frame-ancestors 'none'";
pub const CSP_SUMMARY_DISPLAY: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'";

pub const WASM_ASSET_PATH: &str = "/assets/wasm/rehoboam_ring.wasm";
pub const FONT_PROBE_PATH: &str = "/assets/fonts/geist-latin.woff2";
pub const HORIZON_PROBE_PATH: &str = "/assets/horizons/horizon-01-horse.webp";
pub const BRAND_LOGO_LIGHT: &str = "/assets/brand/logo-light.webp";
pub const BRAND_LOGO_DARK: &str = "/assets/brand/logo-dark.webp";
pub const BRAND_LOGO_MARK_512: &str = "/assets/brand/logo-mark-512.png";
pub const BRAND_FAVICON_64: &str = "/assets/brand/favicon-64.png";
pub const BRAND_APPLE_TOUCH: &str = "/assets/brand/apple-touch-icon.png";

#[derive(Clone, Copy)]
pub struct NavLabels {
    pub skip: &'static str,
    pub cap: &'static str,
    pub res: &'static str,
    pub vis: &'static str,
    pub chr: &'static str,
    pub sec: &'static str,
    pub alt_btn: &'static str,
}

pub const NAV_EN: NavLabels = NavLabels {
    skip: "Skip to main content",
    cap: "How It Works",
    res: "Case Study",
    vis: "Vision",
    chr: "Origin",
    sec: "Security",
    alt_btn: "TH ภาษาไทย",
};

pub const NAV_TH: NavLabels = NavLabels {
    skip: "ข้ามไปเนื้อหาหลัก",
    cap: "วิธีคุมผลลัพธ์",
    res: "กรณีศึกษา",
    vis: "วิสัยทัศน์",
    chr: "จุดกำเนิด",
    sec: "ความปลอดภัย",
    alt_btn: "EN English",
};

pub const NAV_ZH: NavLabels = NavLabels {
    skip: "跳至主要内容",
    cap: "运行机制",
    res: "实证案例",
    vis: "架构愿景",
    chr: "起源纪要",
    sec: "安全标准",
    alt_btn: "EN English",
};

pub const fn nav_labels(lang: &str) -> NavLabels {
    match SiteLang::from_tag(lang) {
        SiteLang::Th => NAV_TH,
        SiteLang::Zh => NAV_ZH,
        SiteLang::En => NAV_EN,
    }
}

#[derive(Clone, Copy)]
pub struct BifLabels {
    pub left: &'static str,
    pub gate_lock: &'static str,
    pub gate_open: &'static str,
    pub right_lock: &'static str,
    pub right_open: &'static str,
}

pub const BIF_EN: BifLabels = BifLabels {
    left: "AI Lab Claim (+28% Apparent Win)",
    gate_lock: "Outcome Gate Engaged ($0.14 Audit)",
    gate_open: "No Gate — Deployed Blindly to Prod",
    right_lock: "Verified Delivery (3.95× · 0 Loss)",
    right_open: "Production Damage (-12.5% + 3 GiB Leak)",
};

pub const BIF_TH: BifLabels = BifLabels {
    left: "AI โชว์ผลลวงในแล็บ (+28%)",
    gate_lock: "ด่านคุมผลลัพธ์ทำงาน ($0.14)",
    gate_open: "ไร้ด่านตรวจ — ปล่อยขึ้นระบบจริง",
    right_lock: "ผลลัพธ์ตรงเป้า (3.95× · พลาด\u{00A0}0)",
    right_open: "ระบบจริงพัง (-12.5% · เมมรั่ว\u{00A0}3\u{00A0}GiB)",
};

pub const BIF_ZH: BifLabels = BifLabels {
    left: "AI 实验室声称加速（+28%）",
    gate_lock: "结果门控拦截（$0.14 实测审计）",
    gate_open: "无门控 — 盲目推入生产集群",
    right_lock: "验证交付（3.95× · 0 回归）",
    right_open: "线上事故（-12.5% · 3\u{00A0}GiB 泄漏）",
};

#[derive(Clone, Copy)]
pub struct SectorSpec {
    pub angle: f64,
    pub side: &'static str,
    pub shelf_y: i32,
    pub sector: &'static str,
    pub drift_pre: &'static str,
    pub drift_val: &'static str,
    pub lock_pre: &'static str,
    pub lock_val: &'static str,
    pub amp: i32,
    pub href: &'static str,
    pub code: &'static str,
}

pub const SECTORS_TH: [SectorSpec; 4] = [
    SectorSpec {
        angle: -2.56,
        side: "left",
        shelf_y: -68,
        sector: "01 // จำลองอนาคต",
        drift_pre: "ความเสี่ยง: ",
        drift_val: "ปล่อยหลุด",
        lock_pre: "ทางพลาด: ",
        lock_val: "ตัดทิ้ง 100%",
        amp: 28,
        href: "#capabilities",
        code: "01 · จำลองก่อนลงมือจริง · ตัดทางเลือกที่ล้มเหลวทิ้ง 100%",
    },
    SectorSpec {
        angle: 2.56,
        side: "left",
        shelf_y: 68,
        sector: "02 // กติกาล็อกตาย",
        drift_pre: "AI ลักไก่: ",
        drift_val: "จับไม่ได้",
        lock_pre: "แก้ไขกติกา: ",
        lock_val: "0.00%",
        amp: 28,
        href: "#pipeline-trace",
        code: "02 · กติกาล็อกตาย (SHA-256) · ปิดช่อง AI ปั้นตัวเลขหลอก",
    },
    SectorSpec {
        angle: -0.58,
        side: "right",
        shelf_y: -68,
        sector: "03 // คุมผลลัพธ์จริง",
        drift_pre: "ขึ้นงานจริง: ",
        drift_val: "พัง -12.5%",
        lock_pre: "พิสูจน์จริง: ",
        lock_val: "เร็วขึ้น 3.95×",
        amp: 30,
        href: "#research",
        code: "03 · สกัดความพัง -12.5% ก่อนขึ้นระบบจริง ($0.14)",
    },
    SectorSpec {
        angle: 0.58,
        side: "right",
        shelf_y: 68,
        sector: "04 // พิสูจน์สมการ",
        drift_pre: "เชื่อคำอ้าง: ",
        drift_val: "หลุด 10 จุด",
        lock_pre: "คณิตศาสตร์: ",
        lock_val: "100% แท้",
        amp: 28,
        href: "#open-source",
        code: "04 · พิสูจน์คณิตศาสตร์แท้ 191 บท (lean --trust=0 · 224 รายการ)",
    },
];

pub const SECTORS_EN: [SectorSpec; 4] = [
    SectorSpec {
        angle: -2.56,
        side: "left",
        shelf_y: -68,
        sector: "01 // SIMULATION",
        drift_pre: "BAD PATHS: ",
        drift_val: "UNCHECKED",
        lock_pre: "FAILURES: ",
        lock_val: "CUT 100%",
        amp: 28,
        href: "#capabilities",
        code: "01 · Pre-launch simulation · failing paths eliminated",
    },
    SectorSpec {
        angle: 2.56,
        side: "left",
        shelf_y: 68,
        sector: "02 // GOVERNANCE",
        drift_pre: "AI GAMING: ",
        drift_val: "UNDETECTED",
        lock_pre: "RULE TAMPER: ",
        lock_val: "0.00%",
        amp: 28,
        href: "#pipeline-trace",
        code: "02 · Immutable guardrail · zero AI self-modification",
    },
    SectorSpec {
        angle: -0.58,
        side: "right",
        shelf_y: -68,
        sector: "03 // EXECUTION",
        drift_pre: "LIVE DEPLOY: ",
        drift_val: "-12.5% LOSS",
        lock_pre: "VERIFIED: ",
        lock_val: "3.95× FASTER",
        amp: 30,
        href: "#research",
        code: "03 · Prevented -12.5% prod loss ($0.14 gate)",
    },
    SectorSpec {
        angle: 0.58,
        side: "right",
        shelf_y: 68,
        sector: "04 // CERTAINTY",
        drift_pre: "BLIND TRUST: ",
        drift_val: "10 FLAWS",
        lock_pre: "MATH PROOF: ",
        lock_val: "100%",
        amp: 28,
        href: "#open-source",
        code: "04 · 191 Lean 4 (--trust=0) proofs · 224 sealed truths",
    },
];

pub const SECTORS_ZH: [SectorSpec; 4] = [
    SectorSpec {
        angle: -2.56,
        side: "left",
        shelf_y: -68,
        sector: "01 // 离线推演",
        drift_pre: "风险路径: ",
        drift_val: "未加校验",
        lock_pre: "失败分支: ",
        lock_val: "剪枝 100%",
        amp: 28,
        href: "#capabilities",
        code: "01 · 上线前离线推演 · 100% 剔除脆弱分支",
    },
    SectorSpec {
        angle: 2.56,
        side: "left",
        shelf_y: 68,
        sector: "02 // 宪章锁死",
        drift_pre: "奖励劫持: ",
        drift_val: "无法察觉",
        lock_pre: "规则篡改: ",
        lock_val: "0.00%",
        amp: 28,
        href: "#pipeline-trace",
        code: "02 · SHA-256 不可变护栏 · 零 AI 自改规则",
    },
    SectorSpec {
        angle: -0.58,
        side: "right",
        shelf_y: -68,
        sector: "03 // 硅片实测",
        drift_pre: "直接上线: ",
        drift_val: "性能 -12.5%",
        lock_pre: "实测交付: ",
        lock_val: "加速 3.95×",
        amp: 30,
        href: "#research",
        code: "03 · 以 $0.14 门控拦截 -12.5% 线上回归",
    },
    SectorSpec {
        angle: 0.58,
        side: "right",
        shelf_y: 68,
        sector: "04 // 形式证明",
        drift_pre: "盲目轻信: ",
        drift_val: "10 项漏洞",
        lock_pre: "数学证明: ",
        lock_val: "100% 通过",
        amp: 28,
        href: "#open-source",
        code: "04 · 191 项 Lean 4 (--trust=0) 证明 · 224 项封存真值",
    },
];

pub use crate::svg_vprism::render_vprism_brand_mark as render_brand_mark;

pub fn html_text_with_nbsp(s: &str) -> String {
    html_escape(s).replace('\u{00A0}', "&nbsp;")
}

pub fn js_escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003c"),
            '\u{00A0}' => out.push_str("\\u00A0"),
            _ => out.push(ch),
        }
    }
    out
}

fn push_lang_dict_js(out: &mut String, key: &str, sectors: &[SectorSpec; 4], bif: &BifLabels) {
    out.push_str(&format!("    {key}: {{\n      sectors: [\n"));
    for (idx, s) in sectors.iter().enumerate() {
        let comma = if idx + 1 < sectors.len() { "," } else { "" };
        out.push_str(&format!(
            "        {{\"angle\":{:.2},\"side\":\"{}\",\"shelfY\":{},\"sector\":\"{}\",\"driftPre\":\"{}\",\"driftVal\":\"{}\",\"lockPre\":\"{}\",\"lockVal\":\"{}\",\"amp\":{},\"href\":\"{}\",\"code\":\"{}\"}}{comma}\n",
            s.angle,
            js_escape_str(s.side),
            s.shelf_y,
            js_escape_str(s.sector),
            js_escape_str(s.drift_pre),
            js_escape_str(s.drift_val),
            js_escape_str(s.lock_pre),
            js_escape_str(s.lock_val),
            s.amp,
            js_escape_str(s.href),
            js_escape_str(s.code),
        ));
    }
    out.push_str(&format!(
        "      ],\n      bif: {{\n\
         \x20       \"gateLock\":\"{}\",\n\
         \x20       \"gateOpen\":\"{}\",\n\
         \x20       \"rightLock\":\"{}\",\n\
         \x20       \"rightOpen\":\"{}\"\n\
         \x20     }}\n    }}",
        js_escape_str(bif.gate_lock),
        js_escape_str(bif.gate_open),
        js_escape_str(bif.right_lock),
        js_escape_str(bif.right_open),
    ));
}

/// Generates the runtime `var DICT = { ... };` block directly from Rust SSOT constants so
/// SSR HTML (`pages_home.rs`) and live client JS (`rehoboam.js`) can never drift apart.
pub fn build_rehoboam_dict_js() -> String {
    let mut out = String::with_capacity(3072);
    out.push_str("  var DICT = {\n");
    push_lang_dict_js(&mut out, "th", &SECTORS_TH, &BIF_TH);
    out.push_str(",\n");
    push_lang_dict_js(&mut out, "en", &SECTORS_EN, &BIF_EN);
    out.push_str(",\n");
    push_lang_dict_js(&mut out, "zh", &SECTORS_ZH, &BIF_ZH);
    out.push_str("\n  };\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_lang_from_tag_enforces_bcp47_boundaries_and_fail_closed_fallback() {
        assert_eq!(SiteLang::from_tag("en"), SiteLang::En);
        assert_eq!(SiteLang::from_tag("en-US"), SiteLang::En);
        assert_eq!(SiteLang::from_tag("th"), SiteLang::Th);
        assert_eq!(SiteLang::from_tag("TH-TH"), SiteLang::Th);
        assert_eq!(SiteLang::from_tag("zh"), SiteLang::Zh);
        assert_eq!(SiteLang::from_tag("zh-Hans"), SiteLang::Zh);
        assert_eq!(SiteLang::from_tag("ZH-CN"), SiteLang::Zh);
        // Negative / malformed / unsupported tags must fail closed to En
        assert_eq!(SiteLang::from_tag(""), SiteLang::En);
        assert_eq!(SiteLang::from_tag("z"), SiteLang::En);
        assert_eq!(SiteLang::from_tag("zhxyz"), SiteLang::En);
        assert_eq!(SiteLang::from_tag("thx"), SiteLang::En);
        assert_eq!(SiteLang::from_tag("fr"), SiteLang::En);
        assert_eq!(SiteLang::from_tag("ja-JP"), SiteLang::En);
        assert_eq!(SiteLang::from_tag(" zh-Hans"), SiteLang::En);
    }

    #[test]
    fn site_routes_cover_exact_trilingual_parity_with_no_duplicates() {
        assert_eq!(SITE_ROUTES.len(), 24);
        let mut seen = std::collections::BTreeSet::new();
        for r in &SITE_ROUTES {
            assert!(
                seen.insert(r.canonical_path),
                "duplicate canonical route: {}",
                r.canonical_path
            );
            assert!(r.en_path.starts_with('/'));
            assert!(r.th_path.starts_with('/'));
            assert!(r.zh_path.starts_with('/'));
            assert_eq!(r.path_for(SiteLang::En), r.en_path);
            assert_eq!(r.path_for(SiteLang::Th), r.th_path);
            assert_eq!(r.path_for(SiteLang::Zh), r.zh_path);
        }
        assert_eq!(
            SITE_ROUTES.iter().filter(|r| SiteLang::from_tag(r.lang) == SiteLang::Zh).count(),
            8
        );
    }
}
