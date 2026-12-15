// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Single Source of Truth (`SSOT`) for the interactive Rehoboam ring sectors and bifurcation
//! HUD labels shared between SSR HTML (`pages_home.rs`) and runtime client JS (`rehoboam.js`).

use crate::ssot::js_escape_str;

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
