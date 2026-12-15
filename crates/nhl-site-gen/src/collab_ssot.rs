// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Single Source of Truth (`SSOT`) for `#collaborate` tracks, the 3-step Scoped Co-PoC protocol,
//! and the intentional `1 · 6 · 1` solo-principal lab boundary across EN / TH / ZH-Hans.

use crate::ssot::SiteLang;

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

impl CollabTrack {
    pub const fn text_for(&self, lang: SiteLang) -> (&'static str, &'static str) {
        match lang {
            SiteLang::Th => (self.title_th, self.body_th),
            SiteLang::Zh => (self.title_zh, self.body_zh),
            SiteLang::En => (self.title_en, self.body_en),
        }
    }
}

pub const COLLAB_TRACKS: [CollabTrack; 4] = [
    CollabTrack {
        tag: "01 // MODEL HYGIENE & THAI EVAL",
        title_en: "Model Supply-Chain Hygiene & Thai Evaluations",
        body_en: "Offline Pure-Rust pre-ingest .safetensors safety gating, Thai tokenizer diagnostics, and deterministic Thai speech/ASR evaluation harnesses.",
        title_th: "สุขอนามัยซัพพลายเชนโมเดลและการประเมินภาษาไทย",
        body_th: "ด่านตรวจความปลอดภัยไฟล์ .safetensors แบบออฟไลน์ด้วย Pure-Rust ก่อนนำเข้าโมเดล การวินิจฉัยตัวตัดคำภาษาไทย (Thai Tokenizer) และชุดทดสอบประเมินผลเสียงพูดภาษาไทย (Thai Speech/ASR) ที่ทำซ้ำได้แน่นอน",
        title_zh: "模型供应链安全与泰语评估",
        body_zh: "基于离线 Pure-Rust 的 .safetensors 入库前安全门控、泰语分词器诊断，以及确定性可复现的泰语语音/ASR 评估基准套件。",
    },
    CollabTrack {
        tag: "02 // ZERO-TRUST & RED-TEAM",
        title_en: "Zero-Trust Agent Verification & Red-Team Audits",
        body_en: "Fail-closed Lean 4 (--trust=0) verification cartridges (triple-kernel-lean4-tcb), safe-stopping evaluation suites preventing false-green failures, and external soundness / red-team audits.",
        title_th: "การพิสูจน์เอเจนต์แบบ Zero-Trust และทดสอบเจาะระบบ",
        body_th: "ตลับพิสูจน์ความถูกต้องแบบ Fail-Closed ด้วย Lean 4 (--trust=0) (triple-kernel-lean4-tcb) ชุดทดสอบหยุดปลอดภัยเพื่อกันผลลัพธ์หลอก (False-Green) และงานตรวจสอบความสมบูรณ์เชิงรุกจากภายนอก (Red-Team Audits)",
        title_zh: "零信任智能体验证与红队审计",
        body_zh: "故障关闭（Fail-Closed）的 Lean 4 (--trust=0) 形式化验证卡匣（triple-kernel-lean4-tcb）、防止虚假绿灯的安全停机评估套件，以及外部可靠性与红队对抗审计。",
    },
    CollabTrack {
        tag: "03 // SILICON & COMPUTE",
        title_en: "GPU Serving, MoE Kernels & Hardware Grants",
        body_en: "Bare-metal Hopper (SM90) / Blackwell (SM120) inference kernels (hopper-nvfp4-moe-bench & upstream SGLang contributions), PTXAS zero-spill auditing, cross-silicon regression gates, and bare-metal H100/H200/SM100 compute partnerships.",
        title_th: "การให้บริการ GPU เคอร์เนล MoE และทุนคำนวณวิจัย",
        body_th: "เคอร์เนลอนุมานระดับซิลิคอนจริง Hopper (SM90) / Blackwell (SM120) (hopper-nvfp4-moe-bench และโค้ดสาย Upstream SGLang) การตรวจจับรีจิสเตอร์ PTXAS Zero-Spill ด่านสกัดความถดถอยข้ามชิป และความร่วมมือจัดสรรเครื่อง H100/H200/SM100",
        title_zh: "GPU 推理服务、MoE 算子与算力支持",
        body_zh: "裸金属 Hopper (SM90) / Blackwell (SM120) 推理算子（hopper-nvfp4-moe-bench 及上游 SGLang 贡献）、PTXAS 零溢出审计、跨代硅片回归门控，以及 H100/H200/SM100 裸金属算力联合研发支持。",
    },
    CollabTrack {
        tag: "04 // SCOPED CO-POC",
        title_en: "Scoped Technical Co-PoCs & Design Partnerships",
        body_en: "Focused 2–4 week clean-room evaluations and joint R&D benchmarks built strictly on public open-weight models or synthetic fixtures — zero customer PII and zero production network credentials.",
        title_th: "โครงการนำร่องเชิงเทคนิคแบบจำกัดขอบเขต (Scoped Co-PoC)",
        body_th: "การประเมินผลและสร้าง Benchmark ร่วมกันในห้องสะอาดระยะสั้น 2–4 สัปดาห์ โดยใช้เฉพาะโมเดล Open-Weight สาธารณะหรือข้อมูลจำลอง (Synthetic Fixtures) — ปลอดข้อมูลส่วนบุคคลลูกค้า (Zero PII) และไม่เข้าถึงเครือข่าย Production",
        title_zh: "限时边界联合 PoC 与技术设计合作",
        body_zh: "聚焦 2–4 周的洁净室技术评估与联合研发基准，严格限定仅使用公开开源权重或合成测试样本 — 零客户个人隐私数据（PII），零生产网络凭证接触。",
    },
];

#[derive(Clone, Copy)]
pub struct CopocStep {
    pub tag: &'static str,
    pub phase_en: &'static str,
    pub body_en: &'static str,
    pub phase_th: &'static str,
    pub body_th: &'static str,
    pub phase_zh: &'static str,
    pub body_zh: &'static str,
}

impl CopocStep {
    pub const fn text_for(&self, lang: SiteLang) -> (&'static str, &'static str) {
        match lang {
            SiteLang::Th => (self.phase_th, self.body_th),
            SiteLang::Zh => (self.phase_zh, self.body_zh),
            SiteLang::En => (self.phase_en, self.body_en),
        }
    }
}

pub const COPOC_PROTOCOL_KICKER: &str = "SCOPED CO-POC PROTOCOL · 2–4 WEEKS";
pub const COPOC_PROTOCOL_TITLE_EN: &str = "Three-Step Clean-Room Co-PoC Workflow";
pub const COPOC_PROTOCOL_TITLE_TH: &str = "ขั้นตอนการทำ Scoped Co-PoC 3 ระยะใน Clean-Room";
pub const COPOC_PROTOCOL_TITLE_ZH: &str = "三步式洁净室联合 PoC 协作流程（2–4 周）";

pub const fn copoc_protocol_title(lang: SiteLang) -> &'static str {
    match lang {
        SiteLang::Th => COPOC_PROTOCOL_TITLE_TH,
        SiteLang::Zh => COPOC_PROTOCOL_TITLE_ZH,
        SiteLang::En => COPOC_PROTOCOL_TITLE_EN,
    }
}

pub const COPOC_STEPS: [CopocStep; 3] = [
    CopocStep {
        tag: "01 // ALIGN",
        phase_en: "Phase 0 · Align (15–20 Min Intro + 1-Page Scope)",
        body_en: "Select one concrete hypothesis (model hygiene, Thai tokenizer/ASR eval, zero-trust verification, or GPU serving bottleneck) and confirm Mutual NDA if proprietary non-customer test fixtures are ever needed.",
        phase_th: "Phase 0 · กำหนดโจทย์ (คุยสั้น 15–20 นาที + ขอบเขต 1 หน้า)",
        body_th: "เลือกสมมติฐานที่วัดผลได้ 1 ข้อ (Model Hygiene, การประเมิน Thai Tokenizer/ASR, Zero-Trust Verification หรือคอขวด GPU Serving) และลงนาม Mutual NDA หากจำเป็นต้องใช้ชุดทดสอบที่ไม่ใช่ข้อมูลลูกค้า",
        phase_zh: "Phase 0 · 对齐目标（15–20 分钟沟通 + 1 页边界说明）",
        body_zh: "选定一项可量化验证的具体假设（模型供应链安全、泰语分词/ASR 评估、零信任验证或 GPU 推理瓶颈），并在确需使用非客户专有测试样本时确认双向保密协议（Mutual NDA）。",
    },
    CopocStep {
        tag: "02 // BASELINE",
        phase_en: "Phase 1 · Baseline (Week 1–2 Clean-Room)",
        body_en: "Build reproducible benchmarks using strictly public open-weight artifacts or synthetic fixtures — zero bank customer PII, zero VPN, and zero production credentials.",
        phase_th: "Phase 1 · สร้างเกณฑ์ฐาน (สัปดาห์ที่ 1–2 ใน Clean-Room)",
        body_th: "พัฒนาชุดวัดผลที่ทำซ้ำได้ด้วยโมเดล Open-Weight สาธารณะหรือข้อมูลสังเคราะห์เท่านั้น — ปลอดข้อมูลลูกค้าธนาคาร (Zero Bank Customer PII), ไม่ต่อ VPN และไม่ใช้สิทธิ์เข้าถึงระบบ Production",
        phase_zh: "Phase 1 · 洁净室基线（第 1–2 周）",
        body_zh: "严格基于公开开源权重或合成测试样本构建可复现基准 — 零银行客户隐私数据（PII）、零 VPN 接入、零生产环境凭证。",
    },
    CopocStep {
        tag: "03 // VERIFY & HANDOFF",
        phase_en: "Phase 2 · Verify & Handoff (Week 3–4 Receipt)",
        body_en: "Deliver standalone Pure-Rust verification tooling/reports with deterministic FIPS 180-4 SHA256SUMS receipts; confidential by default unless co-publication is mutually approved.",
        phase_th: "Phase 2 · พิสูจน์ผลและส่งมอบ (สัปดาห์ที่ 3–4 พร้อม Receipt)",
        body_th: "ส่งมอบเครื่องมือตรวจผล Pure-Rust แบบสแตนด์อโลนและรายงานผลพร้อมรหัสยืนยัน FIPS 180-4 SHA256SUMS ที่ทำซ้ำได้ตรงกัน — เก็บเป็นความลับโดยค่าเริ่มต้น เว้นแต่ตกลงเผยแพร่ร่วมกัน",
        phase_zh: "Phase 2 · 验证与交付（第 3–4 周回执）",
        body_zh: "交付独立运行的 Pure-Rust 验证工具及测试报告，附带确定性 FIPS 180-4 SHA256SUMS 校验回执；默认严格保密，除非双方书面同意联合发布。",
    },
];

pub const COLLAB_BOUNDARY_EN: &str =
    "Intentional 1 · 6 · 1 solo-principal lab topology — built for joint R&D, reproducible benchmarks, model supply-chain audits, agent verification fixtures, hardware/compute grants, and scoped 2–4 week Co-PoCs; no headcount hiring, staff augmentation, bespoke agency contracting, or 24×7 enterprise production SLAs.";
pub const COLLAB_BOUNDARY_TH: &str =
    "คงโครงสร้างแล็บ 1 · 6 · 1 ที่มีผู้วิจัยหลักเพียงคนเดียวตามเจตจำนง — ออกแบบเพื่อการวิจัยร่วม, ชุดวัดผลที่ทำซ้ำได้, การตรวจซัพพลายเชนโมเดล, ชุดทดสอบยืนยันเอเจนต์, ทุนฮาร์ดแวร์/ชั่วโมงคำนวณ และ Scoped Co-PoC ระยะ 2–4 สัปดาห์; ไม่เปิดรับสมัครพนักงาน, ไม่รับจัดส่งคนทำงาน (Staff Augmentation), ไม่รับจ้างพัฒนาซอฟต์แวร์แบบเอเจนซี และไม่ผูก SLA ระบบ Production 24×7";
pub const COLLAB_BOUNDARY_ZH: &str =
    "坚持 1 · 6 · 1 单人首席研究员精干实验室拓扑 — 专注于联合研发、可复现基准测试、模型供应链安全审计、智能体验证卡匣、硬件/算力支持及 2–4 周边界可控的联合 PoC；明确不扩招常规人力、不提供人员外包驻场（Staff Augmentation）、不承接定制软件外包，亦不承担 24×7 企业级生产运维 SLA。";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collab_tracks_and_copoc_steps_cover_trilingual_parity_and_opsec_negatives() {
        assert_eq!(COLLAB_TRACKS.len(), 4);
        assert_eq!(COPOC_STEPS.len(), 3);
        let forbidden_ai = ["nohumanlab", "ai"].join(".");
        let forbidden_gh = ["nohumanlab", "github", "io"].join(".");

        for tr in &COLLAB_TRACKS {
            for lang in SiteLang::ALL {
                let (title, body) = tr.text_for(lang);
                assert!(!title.is_empty() && !body.is_empty());
                let lower = format!("{} {title} {body}", tr.tag).to_ascii_lowercase();
                assert!(!lower.contains(&forbidden_ai), "Forbidden .ai domain in {}", tr.tag);
                assert!(!lower.contains(&forbidden_gh), "Forbidden github.io in {}", tr.tag);
                assert!(!lower.contains(".db") && !lower.contains(".sqlite"));
                assert!(!lower.contains("<script") && !lower.contains("style="));
            }
        }
        for step in &COPOC_STEPS {
            for lang in SiteLang::ALL {
                let (phase, body) = step.text_for(lang);
                assert!(!phase.is_empty() && !body.is_empty());
                let lower = format!("{} {phase} {body}", step.tag).to_ascii_lowercase();
                assert!(!lower.contains(&forbidden_ai), "Forbidden .ai domain in {}", step.tag);
                assert!(!lower.contains(".db") && !lower.contains(".sqlite"));
            }
        }
        for lang in SiteLang::ALL {
            assert!(!copoc_protocol_title(lang).is_empty());
        }
        assert!(COLLAB_BOUNDARY_EN.contains("staff augmentation"));
        assert!(COLLAB_BOUNDARY_EN.contains("24×7 enterprise production SLAs"));
        assert!(!COLLAB_BOUNDARY_EN.to_ascii_lowercase().contains(&forbidden_ai));
        assert!(!COLLAB_BOUNDARY_TH.to_ascii_lowercase().contains(&forbidden_ai));
        assert!(!COLLAB_BOUNDARY_ZH.to_ascii_lowercase().contains(&forbidden_ai));
    }
}
