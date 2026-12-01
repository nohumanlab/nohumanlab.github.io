// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Single Source of Truth (`SSOT`) for site identity, Strict CSP policy, bilingual nav/HUD copy,
//! interactive instrument specifications, and shared brand markup.

use crate::markdown::html_escape;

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
pub const LINKEDIN_COMPANY_URL: Option<&str> = Some("https://www.linkedin.com/company/nohumanlab");
pub const APEX_URL: &str = "https://apex.nohumanlab.com";
pub const MIRROR_URL: &str = "https://mirror.nohumanlab.com";
pub const CONTACT_EMAIL: &str = "hello@nohumanlab.com";
pub const SECURITY_EMAIL: &str = "security@nohumanlab.com";
pub const FOOTER_TAGLINE: &str = "· Rust + WASM · SHA-256 Sealed · Apache-2.0";

pub const SITE_LASTMOD_DATE: &str = "2026-12-02";
pub const POST_PUBLISHED_DATE: &str = "2026-11-24";

pub const BENCH_SPEEDUP_NUM: &str = "3.95";
pub const BENCH_VRAM_CUT_ABS: &str = "39.0";
pub const BENCH_VRAM_CUT_PCT: &str = "-39.0%";
pub const BENCH_MOE_LAT_CUT_PCT: &str = "47.5%";
pub const BENCH_SPEC_GAIN_PCT: &str = "+19.5%";
pub const BENCH_LEAN_PROVED_PCT: &str = "100";
pub const BENCH_SM90_TAG: &str = "1,009.9 TFLOP/s · 0/45 Spills";
pub const BENCH_VRAM_TAG: &str = "1,602 vs 2,625 MiB · max_err=0.0";
pub const BENCH_H200_PROOF: &str = "1,009.9 TFLOP/s H200 · 0/45 Spills · 1,602 MiB @ M=8192";
pub const BENCH_UPSTREAM_TAG: &str = "UPSTREAM PR TRACK";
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

pub const fn nav_labels(lang: &str) -> NavLabels {
    if lang.len() == 2 && lang.as_bytes()[0] == b't' && lang.as_bytes()[1] == b'h' {
        NAV_TH
    } else {
        NAV_EN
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
        code: "04 · พิสูจน์คณิตศาสตร์ครบ 24/24 ข้อ (lean --trust=0)",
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
        code: "04 · 24/24 mathematical proofs (lean --trust=0)",
    },
];

pub fn render_brand_mark(light_src: &str, dark_src: &str, size: u32) -> String {
    format!(
        "<span class=\"brand-mark\" aria-hidden=\"true\">\
         <img class=\"brand-logo brand-logo-light\" src=\"{light_src}\" alt=\"\" width=\"{size}\" height=\"{size}\" decoding=\"async\"/>\
         <img class=\"brand-logo brand-logo-dark\" src=\"{dark_src}\" alt=\"\" width=\"{size}\" height=\"{size}\" decoding=\"async\"/>\
         </span>"
    )
}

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
    let mut out = String::with_capacity(2048);
    out.push_str("  var DICT = {\n");
    push_lang_dict_js(&mut out, "th", &SECTORS_TH, &BIF_TH);
    out.push_str(",\n");
    push_lang_dict_js(&mut out, "en", &SECTORS_EN, &BIF_EN);
    out.push_str("\n  };\n");
    out
}
