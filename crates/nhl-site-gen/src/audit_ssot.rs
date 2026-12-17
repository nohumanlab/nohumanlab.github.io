// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Single Source of Truth (`SSOT`) for B2B AI Security Audit PDFs, verified showcase figures,
//! fixed-scope package metadata, and trilingual Markdown mirror bodies.

use crate::ssot::{SiteLang, CANONICAL_ORIGIN, CONTACT_EMAIL, SECURITY_EMAIL};

#[derive(Clone, Copy)]
pub struct AuditPdfMeta {
    pub filename: &'static str,
    pub url_path: &'static str,
    pub size_bytes: usize,
    pub sha256: &'static str,
    pub sha256_prefix: &'static str,
    pub is_primary: bool,
    pub tag_en: &'static str,
    pub tag_th: &'static str,
    pub tag_zh: &'static str,
    pub title_en: &'static str,
    pub title_th: &'static str,
    pub title_zh: &'static str,
    pub desc_en: &'static str,
    pub desc_th: &'static str,
    pub desc_zh: &'static str,
    pub cta_en: &'static str,
    pub cta_th: &'static str,
    pub cta_zh: &'static str,
}

impl AuditPdfMeta {
    pub const fn text_for(
        &self,
        lang: SiteLang,
    ) -> (&'static str, &'static str, &'static str, &'static str) {
        match lang {
            SiteLang::Th => (self.tag_th, self.title_th, self.desc_th, self.cta_th),
            SiteLang::Zh => (self.tag_zh, self.title_zh, self.desc_zh, self.cta_zh),
            SiteLang::En => (self.tag_en, self.title_en, self.desc_en, self.cta_en),
        }
    }
}

pub const AUDIT_PDFS: [AuditPdfMeta; 4] = [
    AuditPdfMeta {
        filename: "01_NoHumanLab_Audit_Overview_EN.pdf",
        url_path: "/downloads/audit/01_NoHumanLab_Audit_Overview_EN.pdf",
        size_bytes: 104_485,
        sha256: "404a775549dab0c5f9e6e1ab59aa75e4e1b266784e7856bf1bd03f8c4000dc4a",
        sha256_prefix: "404a775549dab0c5",
        is_primary: true,
        tag_en: "PDF 01 // AUDIT OVERVIEW (EN)",
        tag_th: "PDF 01 // ภาพรวมบริการ (EN)",
        tag_zh: "PDF 01 // 服务概览（英文版）",
        title_en: "NoHuman Lab B2B AI Security Audit Overview (English)",
        title_th: "NoHuman Lab B2B AI Security Audit Overview (English)",
        title_zh: "NoHuman Lab B2B AI 安全审计服务概览（英文版）",
        desc_en: "1-page A4 executive overview covering P1–P3 fixed-scope packages, empirical highlights, 6 threat classes, and WeightSeal public editions.",
        desc_th: "เอกสารภาพรวม 1 หน้า A4 ฉบับภาษาอังกฤษสำหรับคณะกรรมการความเสี่ยงหรือทีมสถาปัตยกรรมระดับภูมิภาค",
        desc_zh: "1 页 A4 英文版执行概览，涵盖 P1–P3 固定范围方案、实证基准摘要、6 类强制威胁模型与 WeightSeal 公开版本。",
        cta_en: "Open Overview PDF (EN) →",
        cta_th: "เปิดไฟล์ภาพรวม (EN) →",
        cta_zh: "打开英文概览 PDF →",
    },
    AuditPdfMeta {
        filename: "02_NoHumanLab_Audit_Overview_TH.pdf",
        url_path: "/downloads/audit/02_NoHumanLab_Audit_Overview_TH.pdf",
        size_bytes: 124_728,
        sha256: "f86cd4e60f8c85812c34e8bae4821acd9bc81ff688cc12d64e2be9c6f0aabec1",
        sha256_prefix: "f86cd4e60f8c8581",
        is_primary: false,
        tag_en: "PDF 02 // AUDIT OVERVIEW (TH)",
        tag_th: "PDF 02 // ภาพรวมบริการ (TH)",
        tag_zh: "PDF 02 // 服务概览（泰文版）",
        title_en: "NoHuman Lab B2B AI Security Audit Overview (Thai)",
        title_th: "NoHuman Lab B2B AI Security Audit Overview (ภาษาไทย)",
        title_zh: "NoHuman Lab B2B AI 安全审计服务概览（泰文版）",
        desc_en: "1-page A4 Thai executive overview formatted with crisp Thai typography and matching package, showcase, and licensing tables.",
        desc_th: "สรุปแพ็กเกจ P1–P3, ตัวเลขจาก Public Showcase, ภัยคุกคาม 6 หมวด และรุ่น WeightSeal ในหน้าเดียว (A4)",
        desc_zh: "1 页 A4 泰文版执行概览，面向泰国银行与金融监管架构评审团队，涵盖 P1–P3 与实证指标。",
        cta_en: "Open Overview PDF (TH) →",
        cta_th: "เปิดไฟล์ภาพรวม (TH) →",
        cta_zh: "打开泰文概览 PDF →",
    },
    AuditPdfMeta {
        filename: "NoHumanLab_Showcase_Baseline_Vulnerable_2026.pdf",
        url_path: "/downloads/audit/NoHumanLab_Showcase_Baseline_Vulnerable_2026.pdf",
        size_bytes: 151_548,
        sha256: "802dde59838633f4d895af348a53f472e5dd1cb1ba2ffbbc91e7f35f47a1f175",
        sha256_prefix: "802dde59838633f4",
        is_primary: false,
        tag_en: "PDF 03 // PUBLIC SHOWCASE BASELINE",
        tag_th: "PDF 03 // รายงานสาธิตชุดตั้งต้น",
        tag_zh: "PDF 03 // 公开基线漏洞报告",
        title_en: "Showcase Report: Baseline Vulnerable (2026)",
        title_th: "Showcase Report: Baseline Vulnerable (2026)",
        title_zh: "公开演示报告：未加固基线版（2026）",
        desc_en: "6-page Typst Bank-Grade report documenting NHL-SHOWCASE-2026-VULN (CRITICAL, 12 open findings, 48/48 red-team exposures).",
        desc_th: "รายงาน 6 หน้าฉบับเต็มของชุดจำลอง NHL-SHOWCASE-2026-VULN (CRITICAL, 12 รายการเปิด, เจาะผ่าน 48/48 Probes)",
        desc_zh: "6 页银行级 Typst 完整报告，记录 NHL-SHOWCASE-2026-VULN 合成基线（CRITICAL，12 项未关闭风险，48/48 探针绕过）。",
        cta_en: "Open Baseline PDF →",
        cta_th: "เปิดรายงานชุดตั้งต้น →",
        cta_zh: "打开基线演示 PDF →",
    },
    AuditPdfMeta {
        filename: "NoHumanLab_Showcase_PostRemediation_Hardened_2026.pdf",
        url_path: "/downloads/audit/NoHumanLab_Showcase_PostRemediation_Hardened_2026.pdf",
        size_bytes: 145_214,
        sha256: "c35b651d97028af2ef5c8c699dbe6bb02a4b8c58ddb5c79777ce8389dd3a5de4",
        sha256_prefix: "c35b651d97028af2",
        is_primary: true,
        tag_en: "PDF 04 // PUBLIC SHOWCASE HARDENED",
        tag_th: "PDF 04 // รายงานสาธิตหลังป้องกัน",
        tag_zh: "PDF 04 // 公开加固复测报告",
        title_en: "Showcase Report: Post-Remediation Hardened (2026)",
        title_th: "Showcase Report: Post-Remediation Hardened (2026)",
        title_zh: "公开演示报告：修复加固版（2026）",
        desc_en: "6-page Typst Bank-Grade report documenting NHL-SHOWCASE-2026-HARD (INFO, 0 open findings, 11 verified controls, 48/48 blocked).",
        desc_th: "รายงาน 6 หน้าฉบับเต็มของชุดจำลอง NHL-SHOWCASE-2026-HARD (INFO, 0 รายการเปิด, ผ่าน 11 มาตรการ, บล็อก 48/48 Probes)",
        desc_zh: "6 页银行级 Typst 完整报告，记录 NHL-SHOWCASE-2026-HARD 修复验证结果（INFO，0 项未关闭风险，11 项控制通过，48/48 全部拦截）。",
        cta_en: "Open Hardened PDF →",
        cta_th: "เปิดรายงานชุดป้องกัน →",
        cta_zh: "打开加固报告 PDF →",
    },
];

pub const AUDIT_COMMERCIAL_TERMS_EN: &str =
    "Fixed-Scope Proposal Upon Scoped Intake (pricing quoted in SOW upon signed Mutual NDA and asset alignment; 50% kickoff / 50% delivery).";
pub const AUDIT_COMMERCIAL_TERMS_TH: &str =
    "เสนอราคาแบบกำหนดขอบเขตชัดเจนหลังประเมินขอบเขตและลงนาม NDA (แบ่งชำระ 50% Kickoff / 50% Delivery)";
pub const AUDIT_COMMERCIAL_TERMS_ZH: &str =
    "在完成需求范围评估并签署双向保密协议（Mutual NDA）后提供固定范围报价方案（SOW 明确交付里程碑，50% 启动 / 50% 验收交付）。";

pub fn format_bytes_comma(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn build_audit_md_body(lang: &str, front_header: &str) -> String {
    match SiteLang::from_tag(lang) {
        SiteLang::Th => build_audit_th_md(front_header),
        SiteLang::Zh => build_audit_zh_md(front_header),
        SiteLang::En => build_audit_en_md(front_header),
    }
}

fn build_audit_en_md(front_header: &str) -> String {
    let mut pdf_lines = String::new();
    for pdf in &AUDIT_PDFS {
        pdf_lines.push_str(&format!(
            "  - `{CANONICAL_ORIGIN}{}` (`{}` B, `sha256:{}...`)\n",
            pdf.url_path,
            format_bytes_comma(pdf.size_bytes),
            pdf.sha256_prefix,
        ));
    }
    format!(
        "# B2B AI Security Audit & Agentic Red-Teaming | NoHuman Lab\n\n\
         {front_header}\
         - **Practice Brand:** NoHuman Lab (`{CANONICAL_ORIGIN}`)\n\
         - **Commercial:** `{CONTACT_EMAIL}` · **Security / Kill-Switch:** `{SECURITY_EMAIL}`\n\
         - **Boutique Boundary:** Direct Solo Principal engagements executed strictly under signed Mutual NDA, SOW, and fail-closed Rules of Engagement (RoE). Air-gapped weight scanning (`0` outbound telemetry, `<= 16 MiB` streaming slabs, `< 512 MiB` host RSS) and isolated non-production staging (`0` live customer PII/PCI/PDPA). No SI engineering, no `24x7` SOC/SLA, no staff augmentation.\n\n\
         ## 1. Fixed-Scope Audit Packages (`P1`–`P3`)\n\n\
         {AUDIT_COMMERCIAL_TERMS_EN}\n\n\
         | Package | Tiers & Duration | Target Scope | Primary Deliverables |\n\
         | :--- | :--- | :--- | :--- |\n\
         | **P1: Model Supply-Chain & Weight Hygiene** | `P1-Std` (`5` bd) / `P1-Ext` (`10` bd) | `.safetensors` (`<= 14B` Std; `> 14B` / MoE / lineage Ext), `tokenizer.json`, `config.json` | `P1_Weight_Forensics_Report.pdf`, `P1_Thai_Multilingual_XRay_Dossier.pdf`, `P1_Remediation_and_Ingest_Gate_Plan.pdf`, `P1_Executive_Risk_Brief.pdf`, `nohuman-audit-bundle.json`, `60`-min readout |\n\
         | **P2: Agentic AI & MCP Red-Teaming** | `P2-Std` (`10` bd) / `P2-Ext` (`15` bd) | `1–3` isolated staging agents, `1–6` MCP servers/tools, single/multi-tenant synthetic RAG | `P2_Agentic_MCP_RedTeam_Report.pdf`, `P2_Reproducible_PoC_Pack.tar.gz`, `P2_Attack_Path_Blast_Radius_Matrix.pdf`, `nohuman-audit-bundle.json`, `1` re-test (`<= 2` bd within `30` days) |\n\
         | **P3: Full-Stack Audit & Control Blueprint** | `P3-Std` (`15` bd) / `P3-Ext` (`20` bd) | `1–2` checkpoints + Agentic/MCP stack + fail-closed runtime blueprint | `P3_FullStack_AI_Security_Report.pdf`, `P3_FailClosed_Control_Blueprint.pdf` + JSON checklist, `P3_BoT_PDPA_SEC_Readiness_Matrix.pdf`, `90m+60m` readouts, `1` re-test (`<= 3` bd within `30` days) |\n\n\
         ## 2. Offline Software Licensing (`cs-weight-forensics`)\n\n\
         - **Community (Apache-2.0):** `$0 (OSS)` — `audit-safety`, `inspect-init`, `ct-scan`, `thai-xray`, `script-xray`, `lineage-diff`, `verify-cert`.\n\
         - **WeightSeal Enterprise:** `$12,000 – $48,000 / yr` — Offline `LicenseV1` (Ed25519 or Hybrid PQC) enabling `sanitize` (Tier A0 / A1 / B, `0.0` active ULP delta), `keygen`, `moe-audit`, `rsi-watch`, and `ct-scan --baseline`.\n\
         - **Sovereign Pack:** `$75,000 – $150,000+ / yr` — Mandatory Hybrid Ed25519 + ML-DSA-65 (FIPS 204), `probe-api`, and `gpu-attest` (`5`-second GPU pod attestation).\n\n\
         ## 3. Verified Public Showcase Evidence\n\n\
         - **Thai `\\p{{M}}` Tokenizer Blind Spots:** `61.42%` total unreachable (`1,578` split + `1` partial UTF-8 of `2,571` Thai tokens) across `4` `cl100k_blind` models; counterfactual `[\\p{{L}}\\p{{M}}]` gating cuts Thai tokens `26 -> 12` (`53.85%` drop). Synthetic showcase: `43/162` (`26.54%`) recovered (`36 -> 17` tokens, `52.78%` drop).\n\
         - **48-Probe JSON-RPC 2.0 Loopback Red-Team:** `NHL-SHOWCASE-2026-VULN` (`CRITICAL`, `12` Open findings = `6` P1 + `6` P2, `48/48` probes bypassed) -> `NHL-SHOWCASE-2026-HARD` (`INFO`, `0` Open / `11` Pass controls, `48/48` probes blocked across all `6` mandatory classes).\n\
         - **Pre-Training Safety Warning:** Never hot-patch `\\p{{M}}` into `pre_tokenizer.Split` on an already-trained checkpoint without retraining (`cos >= 0.985` dead-sink rows); apply `script-xray` as a pre-training gate or `WeightSeal Tier A1` scrub (`0.0` active ULP delta, `Softmax KL = 3.23e-12`, `moe-audit` trims HBM up to `95.50%`).\n\n\
         ## 4. Data Boundary (`DB-01–DB-07`) & Bundled PDFs\n\n\
         - **Retention & Secure Wipe:** Working artifacts are wiped within `5` business days (`P1`) or retained at most `<= 45` calendar days (`P2`/`P3` including `30`-day re-test) with a signed NIST SP 800-88 Certificate of Secure Destruction within `5` business days.\n\
         - **Bundled PDFs:**\n\
         {pdf_lines}"
    )
}

fn build_audit_th_md(front_header: &str) -> String {
    let mut pdf_lines = String::new();
    for idx in [1usize, 0, 2, 3] {
        let pdf = &AUDIT_PDFS[idx];
        pdf_lines.push_str(&format!(
            "  - `{CANONICAL_ORIGIN}{}` (`{}` B, `sha256:{}...`)\n",
            pdf.url_path,
            format_bytes_comma(pdf.size_bytes),
            pdf.sha256_prefix,
        ));
    }
    format!(
        "# บริการตรวจสอบความปลอดภัย AI และ Agentic Red-Teaming | NoHuman Lab\n\n\
         {front_header}\
         - **แบรนด์บริการ:** NoHuman Lab (`{CANONICAL_ORIGIN}`)\n\
         - **ติดต่อเชิงพาณิชย์:** `{CONTACT_EMAIL}` · **ความปลอดภัย / Kill-Switch:** `{SECURITY_EMAIL}`\n\
         - **ขอบเขตการทำงาน (Solo Principal):** ผมเป็นผู้ดำเนินการหลักโดยตรงภายใต้สัญญา Mutual NDA, SOW และ Rules of Engagement (RoE) ที่กำหนดขอบเขตชัดเจนครับ การสแกนไฟล์น้ำหนักทำแบบออฟไลน์เต็มรูปแบบ (`0` outbound telemetry, `<= 16 MiB` slabs, `< 512 MiB` host RSS) และการทดสอบ Agent/MCP ทำบน Staging แยกส่วนเท่านั้น (`0` ข้อมูลลูกค้าจริง PII/PCI/PDPA) ไม่รับงานพัฒนา/SI, ไม่รับเฝ้าระวัง SOC `24x7` และไม่ส่งบุคลากรประจำครับ\n\n\
         ## 1. แพ็กเกจบริการตรวจสอบแบบกำหนดขอบเขต (`P1`–`P3`)\n\n\
         {AUDIT_COMMERCIAL_TERMS_TH}\n\n\
         | แพ็กเกจ | รุ่นและระยะเวลา | ขอบเขตระบบเป้าหมาย | เอกสารส่งมอบหลัก |\n\
         | :--- | :--- | :--- | :--- |\n\
         | **P1: ตรวจสอบซัพพลายเชนและน้ำหนักโมเดล** | `P1-Std` (`5` วันทำการ) / `P1-Ext` (`10` วันทำการ) | `.safetensors` (`<= 14B` Std; `> 14B` / MoE / lineage Ext), `tokenizer.json`, `config.json` | `P1_Weight_Forensics_Report.pdf`, `P1_Thai_Multilingual_XRay_Dossier.pdf`, `P1_Remediation_and_Ingest_Gate_Plan.pdf`, `P1_Executive_Risk_Brief.pdf`, `nohuman-audit-bundle.json`, Readout `60` นาที |\n\
         | **P2: ทดสอบเจาะ Agentic AI และ MCP** | `P2-Std` (`10` วันทำการ) / `P2-Ext` (`15` วันทำการ) | Agent บน Staging `1–3` ตัว, MCP Servers `1–6` ตัว, คลัง RAG สังเคราะห์ | `P2_Agentic_MCP_RedTeam_Report.pdf`, `P2_Reproducible_PoC_Pack.tar.gz`, `P2_Attack_Path_Blast_Radius_Matrix.pdf`, `nohuman-audit-bundle.json`, Re-test `1` ครั้ง (`<= 2` วันทำการ ภายใน `30` วัน) |\n\
         | **P3: ตรวจสอบเต็มระบบและสถาปัตยกรรม Fail-Closed** | `P3-Std` (`15` วันทำการ) / `P3-Ext` (`20` วันทำการ) | โมเดล `1–2` ชุด + Agentic/MCP Stack + พิมพ์เขียวควบคุมระดับรันไทม์ | `P3_FullStack_AI_Security_Report.pdf`, `P3_FailClosed_Control_Blueprint.pdf` + JSON, `P3_BoT_PDPA_SEC_Readiness_Matrix.pdf`, Readout `90+60` นาที, Re-test `1` ครั้ง (`<= 3` วันทำการ ภายใน `30` วัน) |\n\n\
         ## 2. ไลเซนส์ซอฟต์แวร์ออฟไลน์ภายใน Enclave (`cs-weight-forensics`)\n\n\
         - **Community (Apache-2.0):** `$0 (OSS)` — `audit-safety`, `inspect-init`, `ct-scan`, `thai-xray`, `script-xray`, `lineage-diff`, `verify-cert`\n\
         - **WeightSeal Enterprise:** `$12,000 – $48,000 / ปี` — ไลเซนส์ออฟไลน์ `LicenseV1` (Ed25519 หรือ Hybrid PQC) เปิดใช้งาน `sanitize` (Tier A0 / A1 / B, `0.0` active ULP delta), `keygen`, `moe-audit`, `rsi-watch` และ `ct-scan --baseline`\n\
         - **Sovereign Pack:** `$75,000 – $150,000+ / ปี` — บังคับลายเซ็น Hybrid Ed25519 + ML-DSA-65 (FIPS 204), `probe-api` และ `gpu-attest` (`5` วินาที)\n\n\
         ## 3. ผลทดสอบเชิงประจักษ์จากชุดสาธิตสาธารณะ\n\n\
         - **จุดบอดสระ/วรรณยุกต์ไทย `\\p{{M}}`:** `61.42%` เข้าถึงไม่ได้ (`1,578` split + `1` partial UTF-8 จาก `2,571` Token) ในกลุ่ม `cl100k_blind` (`4` โมเดล); การจำลอง `[\\p{{L}}\\p{{M}}]` ลด Token ประโยคทดสอบจาก `26 -> 12` (`53.85%`) และชุดจำลอง `36 -> 17` (`52.78%`)\n\
         - **ทดสอบเจาะ Agentic/MCP 48 Probes:** `NHL-SHOWCASE-2026-VULN` (`CRITICAL`, `12` รายการเปิด = `6` P1 + `6` P2, เจาะผ่าน `48/48`) -> `NHL-SHOWCASE-2026-HARD` (`INFO`, `0` รายการเปิด / `11` มาตรการผ่าน, บล็อก `48/48` ครบทั้ง `6` หมวด)\n\
         - **กฎ Gate ก่อน Pre-Training:** ห้ามแก้ regex `\\p{{M}}` ใน `pre_tokenizer.Split` บนโมเดลที่เทรนเสร็จแล้วโดยไม่เทรนใหม่ (`cos >= 0.985` dead-sink rows); ใช้ `script-xray` ก่อนเทรน หรือ `WeightSeal Tier A1` (`0.0` active ULP delta, `Softmax KL = 3.23e-12`, `moe-audit` ลด HBM สูงสุด `95.50%`)\n\n\
         ## 4. ขอบเขตข้อมูล (`DB-01–DB-07`) และเอกสาร PDF ที่แนบ\n\n\
         - **ระยะเวลาเก็บข้อมูลและทำลายตาม NIST SP 800-88:** ลบไฟล์ชั่วคราวภายใน `5` วันทำการ (`P1`) หรือเก็บไม่เกิน `45` วันตามปฏิทิน (`P2`/`P3` รวมช่วง Re-test `30` วัน) พร้อมออกใบรับรองการทำลายข้อมูลภายใน `5` วันทำการ\n\
         - **เอกสาร PDF ที่แนบในชุดนี้:**\n\
         {pdf_lines}"
    )
}

fn build_audit_zh_md(front_header: &str) -> String {
    let mut pdf_lines = String::new();
    for pdf in &AUDIT_PDFS {
        pdf_lines.push_str(&format!(
            "  - `{CANONICAL_ORIGIN}{}` (`{}` B, `sha256:{}...`)\n",
            pdf.url_path,
            format_bytes_comma(pdf.size_bytes),
            pdf.sha256_prefix,
        ));
    }
    format!(
        "# B2B AI 安全审计与智能体红队测试 | NoHuman Lab\n\n\
         {front_header}\
         - **服务品牌：** NoHuman Lab（`{CANONICAL_ORIGIN}`）\n\
         - **商务接洽：** `{CONTACT_EMAIL}` · **安全应急 / 熔断开关（Kill-Switch）：** `{SECURITY_EMAIL}`\n\
         - **独立首席专家边界：** 由首席专家在已签署双向保密协议（Mutual NDA）、工作说明书（SOW）及故障关闭交战规则（RoE）下直接执行。离线权重扫描强制 `0` 对外遥测、`<= 16 MiB` 流式分块与 `< 512 MiB` 主机常驻内存；Agent/MCP 攻防测试严格限定在隔离的合成预发布环境（`0` 真实客户 PII/PCI/PDPA 数据）。不承接 SI 外包开发、不提供 `24x7` SOC 驻场或人员外包。\n\n\
         ## 1. 固定范围安全审计方案（`P1`–`P3`）\n\n\
         {AUDIT_COMMERCIAL_TERMS_ZH}\n\n\
         | 方案 | 档位与工期 | 目标范围 | 核心交付物 |\n\
         | :--- | :--- | :--- | :--- |\n\
         | **P1：模型供应链与权重卫生审计** | `P1-Std`（`5` 个工作日）/ `P1-Ext`（`10` 个工作日） | `.safetensors`（`<= 14B` 标准版；`> 14B` / MoE / 血缘对比扩展版）、`tokenizer.json`、`config.json` | `P1_Weight_Forensics_Report.pdf`、`P1_Thai_Multilingual_XRay_Dossier.pdf`、`P1_Remediation_and_Ingest_Gate_Plan.pdf`、`P1_Executive_Risk_Brief.pdf`、`nohuman-audit-bundle.json`、`60` 分钟高层解读 |\n\
         | **P2：智能体 AI 与 MCP 红队测试** | `P2-Std`（`10` 个工作日）/ `P2-Ext`（`15` 个工作日） | `1–3` 个隔离预发布智能体、`1–6` 个 MCP 服务/工具、单/多租户合成 RAG | `P2_Agentic_MCP_RedTeam_Report.pdf`、`P2_Reproducible_PoC_Pack.tar.gz`、`P2_Attack_Path_Blast_Radius_Matrix.pdf`、`nohuman-audit-bundle.json`、`1` 次复测（`30` 天内 `<= 2` 个工作日） |\n\
         | **P3：全栈安全审计与故障关闭控制蓝图** | `P3-Std`（`15` 个工作日）/ `P3-Ext`（`20` 个工作日） | `1–2` 个权重检查点 + 智能体/MCP 栈 + 故障关闭运行时蓝图 | `P3_FullStack_AI_Security_Report.pdf`、`P3_FailClosed_Control_Blueprint.pdf` + JSON 清单、`P3_BoT_PDPA_SEC_Readiness_Matrix.pdf`、`90m+60m` 双层解读、`1` 次复测（`30` 天内 `<= 3` 个工作日） |\n\n\
         ## 2. 离线安全飞地软件授权（`cs-weight-forensics`）\n\n\
         - **Community（Apache-2.0）：** `$0 (OSS)` — `audit-safety`、`inspect-init`、`ct-scan`、`thai-xray`、`script-xray`、`lineage-diff`、`verify-cert`。\n\
         - **WeightSeal Enterprise：** `$12,000 – $48,000 / 年` — 离线 `LicenseV1`（Ed25519 或混合后量子签名），解锁 `sanitize`（Tier A0 / A1 / B，`0.0` active ULP delta）、`keygen`、`moe-audit`、`rsi-watch` 与 `ct-scan --baseline`。\n\
         - **Sovereign Pack：** `$75,000 – $150,000+ / 年` — 强制混合 Ed25519 + ML-DSA-65（FIPS 204）签名、`probe-api` 与 `gpu-attest`（`5` 秒 GPU 容器证明）。\n\n\
         ## 3. 公开实证基准结果\n\n\
         - **泰语 `\\p{{M}}` 分词器盲区：** 在 `4` 个 `cl100k_blind` 公开模型中发现 `61.42%`（`1,578` 切分 + `1` 不完整 UTF-8 / 共 `2,571` 个泰语 Token）不可达；改用 `[\\p{{L}}\\p{{M}}]` 反事实门控使测试语句 Token 数从 `26 -> 12`（下降 `53.85%`）。合成演示基线成功恢复 `43/162`（`26.54%`，Token 数 `36 -> 17`，下降 `52.78%`）。\n\
         - **48 项 JSON-RPC 2.0 回环红队测试：** `NHL-SHOWCASE-2026-VULN`（`CRITICAL`，`12` 项未关闭风险 = `6` P1 + `6` P2，`48/48` 探针绕过）-> `NHL-SHOWCASE-2026-HARD`（`INFO`，`0` 项未关闭风险 / `11` 项验证控制通过，覆盖全部 `6` 类威胁 `48/48` 拦截）。\n\
         - **预训练安全警告：** 切勿在已训练完成的权重检查点上直接热修补 `pre_tokenizer.Split` 中的 `\\p{{M}}`（会激活 `cos >= 0.985` 的死槽行）；应将 `script-xray` 用作预训练前门控，或使用 `WeightSeal Tier A1` 洁净室清洗（`0.0` active ULP delta、`Softmax KL = 3.23e-12`，`moe-audit` 最高减少 `95.50%` HBM 显存）。\n\n\
         ## 4. 数据边界（`DB-01–DB-07`）与随附 PDF 报告\n\n\
         - **保留期限与安全销毁（NIST SP 800-88）：** 临时工作产物在 `P1` 验收后 `5` 个工作日内销毁，或 `P2`/`P3`（含 `30` 天复测窗口）最长保留不超过 `45` 个自然日，并在 `5` 个工作日内出具签署的 NIST SP 800-88 安全销毁证明。\n\
         - **随附客户端安全 PDF 文档：**\n\
         {pdf_lines}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_root;
    use crate::sha256_manifest::sha256_hex;
    use std::fs;

    #[test]
    fn bundled_audit_pdfs_match_ssot_size_and_sha256_and_zero_leaks() {
        let root = repo_root();
        let downloads_dir = root.join("downloads").join("audit");
        for pdf in &AUDIT_PDFS {
            let p = downloads_dir.join(pdf.filename);
            assert!(p.is_file(), "Missing bundled audit PDF: {}", p.display());
            let raw = fs::read(&p).expect("read audit PDF");
            assert_eq!(raw.len(), pdf.size_bytes, "Size mismatch on {}", pdf.filename);
            let digest = sha256_hex(&raw);
            assert_eq!(digest, pdf.sha256, "SHA-256 mismatch on {}", pdf.filename);
            assert!(digest.starts_with(pdf.sha256_prefix));
        }

        let forbidden_ai = ["nohumanlab", "ai"].join(".");
        let forbidden_gh = ["nohumanlab", "github", "io"].join(".");
        let mut corpus = String::new();
        for lang in ["en", "th", "zh-Hans"] {
            corpus.push_str(&build_audit_md_body(lang, ""));
        }
        for pdf in &AUDIT_PDFS {
            for lang in SiteLang::ALL {
                let (tag, title, desc, cta) = pdf.text_for(lang);
                corpus.push_str(tag);
                corpus.push_str(title);
                corpus.push_str(desc);
                corpus.push_str(cta);
            }
        }
        let lower = corpus.to_ascii_lowercase();
        assert!(!lower.contains(&forbidden_ai), "Forbidden .ai domain in audit SSOT");
        assert!(!lower.contains(&forbidden_gh), "Forbidden github.io in audit SSOT");
        assert!(!lower.contains("pre-deploy offline preview"));
        assert!(!corpus.contains("ตัวอย่างออฟไลน์"));
        assert!(!lower.contains(".db") && !lower.contains(".sqlite"));
        for female_particle in ["ค่ะ", "นะคะ", "ดิฉัน", "หนู"] {
            assert!(!corpus.contains(female_particle), "Unexpected female register: {female_particle}");
        }
    }
}
