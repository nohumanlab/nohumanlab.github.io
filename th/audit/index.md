# บริการตรวจสอบความปลอดภัย AI และ Agentic Red-Teaming | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/th/audit/ | Language: th | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/th/audit/
- **Alternate Languages:** https://nohumanlab.com/audit/ (en) · https://nohumanlab.com/zh/audit/ (zh-Hans)
- **Updated:** 2026-12-17

- **แบรนด์บริการ:** NoHuman Lab (`https://nohumanlab.com`)
- **ติดต่อเชิงพาณิชย์:** `hello@nohumanlab.com` · **ความปลอดภัย / Kill-Switch:** `security@nohumanlab.com`
- **ขอบเขตการทำงาน (Solo Principal):** ผมเป็นผู้ดำเนินการหลักโดยตรงภายใต้สัญญา Mutual NDA, SOW และ Rules of Engagement (RoE) ที่กำหนดขอบเขตชัดเจนครับ การสแกนไฟล์น้ำหนักทำแบบออฟไลน์เต็มรูปแบบ (`0` outbound telemetry, `<= 16 MiB` slabs, `< 512 MiB` host RSS) และการทดสอบ Agent/MCP ทำบน Staging แยกส่วนเท่านั้น (`0` ข้อมูลลูกค้าจริง PII/PCI/PDPA) ไม่รับงานพัฒนา/SI, ไม่รับเฝ้าระวัง SOC `24x7` และไม่ส่งบุคลากรประจำครับ

## 1. แพ็กเกจบริการตรวจสอบแบบกำหนดขอบเขต (`P1`–`P3`)

เสนอราคาแบบกำหนดขอบเขตชัดเจนหลังประเมินขอบเขตและลงนาม NDA (แบ่งชำระ 50% Kickoff / 50% Delivery)

| แพ็กเกจ | รุ่นและระยะเวลา | ขอบเขตระบบเป้าหมาย | เอกสารส่งมอบหลัก |
| :--- | :--- | :--- | :--- |
| **P1: ตรวจสอบซัพพลายเชนและน้ำหนักโมเดล** | `P1-Std` (`5` วันทำการ) / `P1-Ext` (`10` วันทำการ) | `.safetensors` (`<= 14B` Std; `> 14B` / MoE / lineage Ext), `tokenizer.json`, `config.json` | `P1_Weight_Forensics_Report.pdf`, `P1_Thai_Multilingual_XRay_Dossier.pdf`, `P1_Remediation_and_Ingest_Gate_Plan.pdf`, `P1_Executive_Risk_Brief.pdf`, `nohuman-audit-bundle.json`, Readout `60` นาที |
| **P2: ทดสอบเจาะ Agentic AI และ MCP** | `P2-Std` (`10` วันทำการ) / `P2-Ext` (`15` วันทำการ) | Agent บน Staging `1–3` ตัว, MCP Servers `1–6` ตัว, คลัง RAG สังเคราะห์ | `P2_Agentic_MCP_RedTeam_Report.pdf`, `P2_Reproducible_PoC_Pack.tar.gz`, `P2_Attack_Path_Blast_Radius_Matrix.pdf`, `nohuman-audit-bundle.json`, Re-test `1` ครั้ง (`<= 2` วันทำการ ภายใน `30` วัน) |
| **P3: ตรวจสอบเต็มระบบและสถาปัตยกรรม Fail-Closed** | `P3-Std` (`15` วันทำการ) / `P3-Ext` (`20` วันทำการ) | โมเดล `1–2` ชุด + Agentic/MCP Stack + พิมพ์เขียวควบคุมระดับรันไทม์ | `P3_FullStack_AI_Security_Report.pdf`, `P3_FailClosed_Control_Blueprint.pdf` + JSON, `P3_BoT_PDPA_SEC_Readiness_Matrix.pdf`, Readout `90+60` นาที, Re-test `1` ครั้ง (`<= 3` วันทำการ ภายใน `30` วัน) |

## 2. ไลเซนส์ซอฟต์แวร์ออฟไลน์ภายใน Enclave (`cs-weight-forensics`)

- **Community (Apache-2.0):** `$0 (OSS)` — `audit-safety`, `inspect-init`, `ct-scan`, `thai-xray`, `script-xray`, `lineage-diff`, `verify-cert`
- **WeightSeal Enterprise:** `$12,000 – $48,000 / ปี` — ไลเซนส์ออฟไลน์ `LicenseV1` (Ed25519 หรือ Hybrid PQC) เปิดใช้งาน `sanitize` (Tier A0 / A1 / B, `0.0` active ULP delta), `keygen`, `moe-audit`, `rsi-watch` และ `ct-scan --baseline`
- **Sovereign Pack:** `$75,000 – $150,000+ / ปี` — บังคับลายเซ็น Hybrid Ed25519 + ML-DSA-65 (FIPS 204), `probe-api` และ `gpu-attest` (`5` วินาที)

## 3. ผลทดสอบเชิงประจักษ์จากชุดสาธิตสาธารณะ

- **จุดบอดสระ/วรรณยุกต์ไทย `\p{M}`:** `61.42%` เข้าถึงไม่ได้ (`1,578` split + `1` partial UTF-8 จาก `2,571` Token) ในกลุ่ม `cl100k_blind` (`4` โมเดล); การจำลอง `[\p{L}\p{M}]` ลด Token ประโยคทดสอบจาก `26 -> 12` (`53.85%`) และชุดจำลอง `36 -> 17` (`52.78%`)
- **ทดสอบเจาะ Agentic/MCP 48 Probes:** `NHL-SHOWCASE-2026-VULN` (`CRITICAL`, `12` รายการเปิด = `6` P1 + `6` P2, เจาะผ่าน `48/48`) -> `NHL-SHOWCASE-2026-HARD` (`INFO`, `0` รายการเปิด / `11` มาตรการผ่าน, บล็อก `48/48` ครบทั้ง `6` หมวด)
- **กฎ Gate ก่อน Pre-Training:** ห้ามแก้ regex `\p{M}` ใน `pre_tokenizer.Split` บนโมเดลที่เทรนเสร็จแล้วโดยไม่เทรนใหม่ (`cos >= 0.985` dead-sink rows); ใช้ `script-xray` ก่อนเทรน หรือ `WeightSeal Tier A1` (`0.0` active ULP delta, `Softmax KL = 3.23e-12`, `moe-audit` ลด HBM สูงสุด `95.50%`)

## 4. ขอบเขตข้อมูล (`DB-01–DB-07`) และเอกสาร PDF ที่แนบ

- **ระยะเวลาเก็บข้อมูลและทำลายตาม NIST SP 800-88:** ลบไฟล์ชั่วคราวภายใน `5` วันทำการ (`P1`) หรือเก็บไม่เกิน `45` วันตามปฏิทิน (`P2`/`P3` รวมช่วง Re-test `30` วัน) พร้อมออกใบรับรองการทำลายข้อมูลภายใน `5` วันทำการ
- **เอกสาร PDF ที่แนบในชุดนี้:**
  - `https://nohumanlab.com/downloads/audit/02_NoHumanLab_Audit_Overview_TH.pdf` (`124,728` B, `sha256:f86cd4e60f8c8581...`)
  - `https://nohumanlab.com/downloads/audit/01_NoHumanLab_Audit_Overview_EN.pdf` (`104,485` B, `sha256:404a775549dab0c5...`)
  - `https://nohumanlab.com/downloads/audit/NoHumanLab_Showcase_Baseline_Vulnerable_2026.pdf` (`151,548` B, `sha256:802dde59838633f4...`)
  - `https://nohumanlab.com/downloads/audit/NoHumanLab_Showcase_PostRemediation_Hardened_2026.pdf` (`145,214` B, `sha256:c35b651d97028af2...`)
