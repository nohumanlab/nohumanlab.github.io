// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Single Source of Truth (`SSOT`) for site identity, Strict CSP policy, bilingual nav/HUD copy,
//! interactive instrument specifications, and shared brand markup.

use crate::markdown::html_escape;
use crate::posts_catalog::{
    POST_01, ROUTE_POSTS_EN, ROUTE_POSTS_TH, ROUTE_POSTS_ZH,
};

pub use crate::posts_catalog::{
    POSTS_INDEX_EN_PATH, POSTS_INDEX_TH_PATH, POSTS_INDEX_ZH_PATH, POST_01_EN_PATH as POST_EN_PATH,
    POST_01_PUBLISHED_DATE as POST_PUBLISHED_DATE, POST_01_TH_PATH as POST_TH_PATH,
    POST_01_ZH_PATH, POST_02_EN_PATH, POST_02_PUBLISHED_DATE, POST_02_TH_PATH, POST_02_ZH_PATH,
    POST_03_EN_PATH, POST_03_PUBLISHED_DATE, POST_03_TH_PATH, POST_03_ZH_PATH, POST_04_EN_PATH,
    POST_04_PUBLISHED_DATE, POST_04_TH_PATH, POST_04_ZH_PATH, POST_05_EN_PATH,
    POST_05_PUBLISHED_DATE, POST_05_TH_PATH, POST_05_ZH_PATH, POST_06_EN_PATH,
    POST_06_PUBLISHED_DATE, POST_06_TH_PATH, POST_06_ZH_PATH, POST_07_EN_PATH,
    POST_07_PUBLISHED_DATE, POST_07_TH_PATH, POST_07_ZH_PATH, POST_08_EN_PATH,
    POST_08_PUBLISHED_DATE, POST_08_TH_PATH, POST_08_ZH_PATH,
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

    pub const fn audit_path(self) -> &'static str {
        match self {
            Self::En => "/audit/",
            Self::Th => "/th/audit/",
            Self::Zh => "/zh/audit/",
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

pub use crate::collab_ssot::{
    copoc_protocol_title, CollabTrack, CopocStep, COLLAB_BOUNDARY_EN, COLLAB_BOUNDARY_TH,
    COLLAB_BOUNDARY_ZH, COLLAB_TRACKS, COPOC_PROTOCOL_KICKER, COPOC_PROTOCOL_TITLE_EN,
    COPOC_PROTOCOL_TITLE_TH, COPOC_PROTOCOL_TITLE_ZH, COPOC_STEPS,
};

pub const SITE_LASTMOD_DATE: &str = POST_08_PUBLISHED_DATE;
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

pub const ROUTE_AUDIT_EN: SiteRoute = SiteRoute {
    canonical_path: "/audit/",
    en_path: "/audit/",
    th_path: "/th/audit/",
    zh_path: "/zh/audit/",
    md_path: "/audit/index.md",
    lang: "en",
    title: "B2B AI Security Audit & Agentic Red-Teaming | NoHuman Lab",
    description: "Fixed-scope offline model supply-chain forensics, 48-probe Agentic/MCP red-teaming, and fail-closed control blueprints for Thai and SEA financial institutions.",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "AI Security Audit",
    include_rehoboam_js: false,
    preload_serif: true,
};

pub const ROUTE_AUDIT_TH: SiteRoute = SiteRoute {
    canonical_path: "/th/audit/",
    en_path: "/audit/",
    th_path: "/th/audit/",
    zh_path: "/zh/audit/",
    md_path: "/th/audit/index.md",
    lang: "th",
    title: "บริการตรวจสอบความปลอดภัย AI และ Agentic Red-Teaming | NoHuman Lab",
    description: "บริการตรวจสอบซัพพลายเชนน้ำหนักโมเดลแบบออฟไลน์ ทดสอบเจาะ Agentic/MCP 48 Probes และออกแบบสถาปัตยกรรม Fail-Closed สำหรับธนาคารและ FinTech ในไทยและ SEA",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "ตรวจสอบความปลอดภัย AI",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_AUDIT_ZH: SiteRoute = SiteRoute {
    canonical_path: "/zh/audit/",
    en_path: "/audit/",
    th_path: "/th/audit/",
    zh_path: "/zh/audit/",
    md_path: "/zh/audit/index.md",
    lang: "zh-Hans",
    title: "B2B AI 安全审计与智能体红队测试 | NoHuman Lab",
    description: "面向泰国及东南亚金融机构的离线模型供应链取证、48 项 Agentic/MCP 红队攻防测试与故障关闭（Fail-Closed）安全架构蓝图服务。",
    lastmod: SITE_LASTMOD_DATE,
    published_date: None,
    breadcrumb_label: "AI 安全审计",
    include_rehoboam_js: false,
    preload_serif: false,
};

pub const ROUTE_POST_EN: SiteRoute = POST_01.route_en;
pub const ROUTE_POST_TH: SiteRoute = POST_01.route_th;
pub const ROUTE_POST_ZH: SiteRoute = POST_01.route_zh;

pub const CORE_STATIC_ROUTE_COUNT: usize = 15;
pub const TOTAL_SITE_ROUTE_COUNT: usize =
    CORE_STATIC_ROUTE_COUNT + crate::posts_catalog::POSTS.len() * 3;

const CORE_STATIC_ROUTES: [SiteRoute; CORE_STATIC_ROUTE_COUNT] = [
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
    ROUTE_AUDIT_EN,
    ROUTE_AUDIT_TH,
    ROUTE_AUDIT_ZH,
];

const fn assemble_site_routes<const P: usize, const T: usize>(
    static_routes: &[SiteRoute; CORE_STATIC_ROUTE_COUNT],
    posts: &[crate::posts_catalog::PostEntry; P],
) -> [SiteRoute; T] {
    assert!(
        T == CORE_STATIC_ROUTE_COUNT + P * 3,
        "SITE_ROUTES capacity T must equal CORE_STATIC_ROUTE_COUNT + posts.len() * 3"
    );
    let mut routes = [ROUTE_HOME_EN; T];
    let mut i = 0;
    while i < CORE_STATIC_ROUTE_COUNT {
        routes[i] = static_routes[i];
        i += 1;
    }
    let mut p = 0;
    while p < posts.len() {
        let base = CORE_STATIC_ROUTE_COUNT + p * 3;
        routes[base] = posts[p].route_en;
        routes[base + 1] = posts[p].route_th;
        routes[base + 2] = posts[p].route_zh;
        p += 1;
    }
    routes
}

const fn build_site_routes() -> [SiteRoute; TOTAL_SITE_ROUTE_COUNT] {
    assemble_site_routes(&CORE_STATIC_ROUTES, &crate::posts_catalog::POSTS)
}

pub const SITE_ROUTES: [SiteRoute; TOTAL_SITE_ROUTE_COUNT] = build_site_routes();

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
pub const MANIFEST_SUBDIRS: [&str; 9] = [
    ".well-known",
    "assets",
    "audit",
    "chronicle",
    "downloads",
    "posts",
    "security",
    "th",
    "zh",
];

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
    pub aud: &'static str,
    pub chr: &'static str,
    pub sec: &'static str,
    pub alt_btn: &'static str,
}

pub const NAV_EN: NavLabels = NavLabels {
    skip: "Skip to main content",
    cap: "How It Works",
    res: "Case Study",
    vis: "Vision",
    aud: "Audit",
    chr: "Origin",
    sec: "Security",
    alt_btn: "TH ภาษาไทย",
};

pub const NAV_TH: NavLabels = NavLabels {
    skip: "ข้ามไปเนื้อหาหลัก",
    cap: "วิธีคุมผลลัพธ์",
    res: "กรณีศึกษา",
    vis: "วิสัยทัศน์",
    aud: "ตรวจสอบ AI",
    chr: "จุดกำเนิด",
    sec: "ความปลอดภัย",
    alt_btn: "EN English",
};

pub const NAV_ZH: NavLabels = NavLabels {
    skip: "跳至主要内容",
    cap: "运行机制",
    res: "实证案例",
    vis: "架构愿景",
    aud: "安全审计",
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

pub use crate::rehoboam_ssot::{
    build_rehoboam_dict_js, BifLabels, SectorSpec, BIF_EN, BIF_TH, BIF_ZH, SECTORS_EN, SECTORS_TH,
    SECTORS_ZH,
};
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
        assert_eq!(
            TOTAL_SITE_ROUTE_COUNT,
            CORE_STATIC_ROUTE_COUNT + crate::posts_catalog::POSTS.len() * SiteLang::ALL.len()
        );
        assert_eq!(SITE_ROUTES.len(), TOTAL_SITE_ROUTE_COUNT);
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
        let empty_posts_routes: [SiteRoute; CORE_STATIC_ROUTE_COUNT] =
            assemble_site_routes(&CORE_STATIC_ROUTES, &[]);
        assert_eq!(empty_posts_routes.len(), CORE_STATIC_ROUTE_COUNT);
        let static_set: std::collections::BTreeSet<&str> =
            CORE_STATIC_ROUTES.iter().map(|r| r.canonical_path).collect();
        for p in &crate::posts_catalog::POSTS {
            for pr in [p.route_en.canonical_path, p.route_th.canonical_path, p.route_zh.canonical_path] {
                assert!(!static_set.contains(pr), "Post route overlaps static route: {pr}");
            }
        }
        assert_eq!(
            SITE_ROUTES.iter().filter(|r| SiteLang::from_tag(r.lang) == SiteLang::Zh).count(),
            TOTAL_SITE_ROUTE_COUNT / SiteLang::ALL.len()
        );
        assert_eq!(SITE_LASTMOD_DATE, POST_08_PUBLISHED_DATE);
        assert_ne!(SITE_LASTMOD_DATE, CHRONICLE_PUBLISHED_DATE);
        assert!(is_valid_iso_date(SITE_LASTMOD_DATE));
        for bad in [
            "",
            "2026-12-17T00:00:00Z",
            "2026-00-10",
            "2026-13-01",
            "2026-02-29",
            "2026-04-31",
            "2026-99-99",
            "abcd-12-17",
            "+026-12-17",
            "๒๐๒๖-๑๒-๑๗",
        ] {
            assert!(!is_valid_iso_date(bad), "rejected invalid date: {bad}");
        }
        assert!(is_valid_iso_date("2024-02-29"));
    }

    fn is_valid_iso_date(s: &str) -> bool {
        let b = s.as_bytes();
        if b.len() != 10
            || !b.iter().enumerate().all(|(i, c)| {
                if i == 4 || i == 7 {
                    *c == b'-'
                } else {
                    c.is_ascii_digit()
                }
            })
        {
            return false;
        }
        let Ok(y) = s[0..4].parse::<u32>() else { return false };
        let Ok(m) = s[5..7].parse::<u32>() else { return false };
        let Ok(d) = s[8..10].parse::<u32>() else { return false };
        let leap = (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
        let max_d = match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return false,
        };
        (1..=max_d).contains(&d)
    }
}
