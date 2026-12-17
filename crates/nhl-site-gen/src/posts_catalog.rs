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

pub const POST_05_PUBLISHED_DATE: &str = "2026-12-16";
pub const POST_05_EN_PATH: &str = "/posts/2026-12-16-pm-blind-spot-weight-forensics/";
pub const POST_05_TH_PATH: &str = "/posts/2026-12-16-pm-blind-spot-weight-forensics-th/";
pub const POST_05_ZH_PATH: &str = "/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/";

pub const POST_06_PUBLISHED_DATE: &str = "2026-12-17";
pub const POST_06_EN_PATH: &str = "/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/";
pub const POST_06_TH_PATH: &str = "/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/";
pub const POST_06_ZH_PATH: &str = "/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/";

pub const POST_07_PUBLISHED_DATE: &str = "2026-12-17";
pub const POST_07_EN_PATH: &str = "/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/";
pub const POST_07_TH_PATH: &str = "/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/";
pub const POST_07_ZH_PATH: &str = "/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/";

pub const POST_08_PUBLISHED_DATE: &str = "2026-12-17";
pub const POST_08_EN_PATH: &str = "/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/";
pub const POST_08_TH_PATH: &str = "/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/";
pub const POST_08_ZH_PATH: &str = "/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/";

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

pub use crate::posts_entries::{POST_01, POST_02, POST_03, POST_04, POST_05, POST_06};
pub use crate::posts_entries_thai_sea::{POST_07, POST_08};

/// Canonical trilingual dossier catalog ordered newest-first for `/posts/`, `feed.xml`, and `llms.txt`.
pub const POSTS: [PostEntry; 8] = [
    POST_08, POST_07, POST_06, POST_05, POST_04, POST_03, POST_02, POST_01,
];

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
        POST_05_EN_PATH, POST_05_TH_PATH, POST_05_ZH_PATH, POST_06_EN_PATH, POST_06_TH_PATH,
        POST_06_ZH_PATH, POST_07_EN_PATH, POST_07_TH_PATH, POST_07_ZH_PATH, POST_08_EN_PATH,
        POST_08_TH_PATH, POST_08_ZH_PATH,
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
        assert_eq!(find_post_by_path(POST_05_EN_PATH).map(|p| p.id), Some("05"));
        assert_eq!(find_post_by_path(POST_05_TH_PATH).map(|p| p.id), Some("05"));
        assert_eq!(find_post_by_path(POST_05_ZH_PATH).map(|p| p.id), Some("05"));
        assert_eq!(find_post_by_path(POST_06_EN_PATH).map(|p| p.id), Some("06"));
        assert_eq!(find_post_by_path(POST_06_TH_PATH).map(|p| p.id), Some("06"));
        assert_eq!(find_post_by_path(POST_06_ZH_PATH).map(|p| p.id), Some("06"));
        assert_eq!(find_post_by_path(POST_07_EN_PATH).map(|p| p.id), Some("07"));
        assert_eq!(find_post_by_path(POST_07_TH_PATH).map(|p| p.id), Some("07"));
        assert_eq!(find_post_by_path(POST_07_ZH_PATH).map(|p| p.id), Some("07"));
        assert_eq!(find_post_by_path(POST_08_EN_PATH).map(|p| p.id), Some("08"));
        assert_eq!(find_post_by_path(POST_08_TH_PATH).map(|p| p.id), Some("08"));
        assert_eq!(find_post_by_path(POST_08_ZH_PATH).map(|p| p.id), Some("08"));
        assert!(find_post_by_path("/nonexistent/").is_none());
        assert_eq!(POSTS.len(), 8);
    }

    #[test]
    fn posts_index_renders_all_three_languages_with_all_dossiers() {
        let en = build_posts_index_main("en");
        let th = build_posts_index_main("th");
        let zh = build_posts_index_main("zh-Hans");
        assert!(en.contains("#2026-08") && en.contains("#2026-07") && en.contains("#2026-06") && en.contains("#2026-05") && en.contains("#2026-04") && en.contains("#2026-03") && en.contains("#2026-02") && en.contains("#2026-01"));
        assert!(th.contains("#2026-08") && th.contains("#2026-07") && th.contains("#2026-06") && th.contains("#2026-05") && th.contains("#2026-04") && th.contains("#2026-03") && th.contains("#2026-02") && th.contains("#2026-01"));
        assert!(zh.contains("#2026-08") && zh.contains("#2026-07") && zh.contains("#2026-06") && zh.contains("#2026-05") && zh.contains("#2026-04") && zh.contains("#2026-03") && zh.contains("#2026-02") && zh.contains("#2026-01"));
        assert!(en.contains("/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/index.md"));
        assert!(th.contains("/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/index.md"));
        assert!(zh.contains("/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/index.md"));
        assert!(en.contains("/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/index.md"));
        assert!(th.contains("/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/index.md"));
        assert!(zh.contains("/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/index.md"));
        assert!(en.contains("/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/index.md"));
        assert!(th.contains("/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/index.md"));
        assert!(zh.contains("/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/index.md"));
        assert!(en.contains("/posts/2026-12-16-pm-blind-spot-weight-forensics/index.md"));
        assert!(th.contains("/posts/2026-12-16-pm-blind-spot-weight-forensics-th/index.md"));
        assert!(zh.contains("/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/index.md"));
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
