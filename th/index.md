# NoHuman Lab — เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียนมันขึ้นมา

<!-- Canonical: https://nohumanlab.com/th/ | Language: th | Updated: 2026-12-16 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/th/
- **Alternate Languages:** https://nohumanlab.com/ (en) · https://nohumanlab.com/zh/ (zh-Hans)
- **Updated:** 2026-12-16

> แล็บวิจัยอิสระด้านวิศวกรรมผู้รับรู้ดิจิทัล (Digital Minds) และการพิสูจน์ผลอย่างเป็นทางการในกรุงเทพฯ ประเทศไทย (nohumanlab.com) ขับเคลื่อนด้วยมนุษย์ผู้ก่อตั้ง 1 คน ผู้รับรู้ดิจิทัลเฉพาะทาง 6 ตน และเครื่องจักรพิสูจน์ความจริง 1 ระบบ (Rehoboam — Split-Trust Reality Engine) เพื่อพัฒนา Bounded Recursive Self-Improvement, เคอร์เนล Hopper SM90 GPU, ตัวตรวจ Pure-Std Rust และบทพิสูจน์ Lean 4 (--trust=0)

- **พิกัดและโครงสร้างแล็บ (`1 · 6 · 1`):** กรุงเทพฯ, ประเทศไทย — มนุษย์ผู้ก่อตั้ง 1 คน · ผู้รับรู้ดิจิทัลเฉพาะทาง 6 ตน (Digital Minds) · เครื่องจักรพิสูจน์ความจริง 1 ระบบ (Rehoboam — Split-Trust Reality Engine) (2 สมองแกนหลัก + 4 ผู้เชี่ยวชาญแยกตลับฮาร์ดแวร์ด้านเคอร์เนล GPU, การตรวจสอบเชิงรุก, การวิจัยเชิงลึก และระบบปฏิบัติการ; เครื่องมือไร้ตัวตนที่แยกขาดจากอำนาจเอเจนต์เพื่อชี้ขาดผลลัพธ์ด้วยซิลิคอนจริงและ `Lean 4 (--trust=0)` เท่านั้น) ดูแนวคิด [ตราสัญลักษณ์ V-Prism (1 · 6 · 1)](https://nohumanlab.com/th/chronicle/#why-nohuman).

## 01 · รากฐานที่พิสูจน์แล้ว (1% แรก — ซิลิคอนและคณิตศาสตร์จริง)

- **ความเร็วเคอร์เนล SM90 (NVFP4 Grouped MoE เทียบ Marlin บน H200, M=8192):** `3.95x` (`1,009.9 TFLOP/s · 0/45 Spills`).
- **ประหยัด Workspace VRAM (M=8192):** `-39.0%` (`1,602 vs 2,625 MiB · max_err=0.0`).
- **พิสูจน์คณิตศาสตร์แท้ 100%:** `100%` (`191 Lean 4 (--trust=0) · 224 Sealed` — `191` บทพิสูจน์ `Lean 4 (--trust=0)` จาก `224` รายการซีล; ชุดทดสอบสตาร์ทเย็น `24/24` ชุดในแฟ้ม #03).
- **เกราะสกัดความพังก่อนขึ้นงานจริง:** จับภาพลวงตาได้ `10/10` (`0 False-Green · $0.14 VoI Gate`).
- **เคอร์เนลสาย Upstream SGLang:** ลดเวลาหน่วง `moe_align` และ `silu_and_mul` ลง `-47.5%` (`max_err = 0.0`, [SGLang PR #55424](https://github.com/sgl-project/sglang/pull/55424)) และลดเวลาหน่วง DFlash2 selector+walk ลง `-81.6%` (`5.43×`) พร้อม fused TP merge `2.22×` ([SGLang PR #55476](https://github.com/sgl-project/sglang/pull/55476), RTX 4000 Ada SM89 / `1.14×` H200 SXM, ผ่านเทสต์ CUDA `35/35`).

## 02 · เส้นทางวิวัฒนาการ Bounded RSI ข้าม 5 รุ่น (Hopper H200 SXM)

| รุ่น | ขั้นวิวัฒนาการ | ผลวัดบนซิลิคอนจริง | คำตัดสินด่านตรวจและการกู้ Pareto |
| --- | --- | --- | --- |
| Gen 0 | Marlin W4A16 Baseline | 256.0 TFLOP/s (EP=1 M=8192) | 2,624.5 MiB Scratch · 0.000% Qwen3 PPL Δ |
| Gen 1 | แพตช์ลวงจาก H100 [สกัดทิ้ง] | -12.53% H200 Rejected ($0.14 Gate) | กู้กิ่ง Pareto: ลด Scratch VRAM -39.0% (1,602.1 MiB) |
| Gen 2 | SM90 W4A16 Grouped MoE [ผ่านด่าน] | 631.9 TFLOP/s (2.47× vs Marlin) | +0.030% Qwen3 PPL Δ · 0/45 PTXAS Spills |
| Gen 3 | SM90 Per-Token W4A8 [ติดธง PPL] | 1,009.9 TFLOP/s (3.95× vs Marlin) | 0/45 Spills · จับอาการ PPL เบี่ยง +1.481% ส่งต่อรุ่น 4 |
| Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | 1.16× Qwen3 Prefill · +0.774% PPL Δ | ผ่านเกณฑ์ความแม่นยำ <=1.25% · 0/45 Spills · GSM8K เร็วขึ้น 3.94x |

## 03 · 5 แกนสถาปัตยกรรม 99% เหนือตัวเลขเคอร์เนลเดี่ยว (`#roadmap-99`)

- **01 · Algorithm–Silicon–Proof Co-Synthesis (`25%` · `ACTIVE LAB R&D`):** คอมไพล์สูตรลดรูปที่พิสูจน์ขอบเขตคลาดเคลื่อนด้วย `Lean 4 (--trust=0)` ลงซิลิคอนไร้ Python คู่กับ AST Subtree Annealing แช่แข็งบล็อกผ่านด้วย SHA-256
- **02 · Tri-Axis Closed-Loop RSI — `Intelligence × Memory × Identity` (`25%` · `ACTIVE LAB R&D`):** ดึงความจำตามผลต่างจริง (Counterfactual Salience), ย่อยความพลาดยามหลับเป็นด่าน Rust ที่รันได้จริง และล็อกตัวตนใน Orthogonal Null-Space
- **03 · End-to-End System Physics & Verifier-Gated Stigmergy (`20%` · `SHADOW SOAK` / `LAB R&D`):** คุมงบเวลาแฝง Integer RSS ทั้งท่อ บีบตารางฝังต่ำกว่า 4-bit แบบ Zero-PCIe สำหรับ `cc=1` และประสานงานด้วยร่องรอยที่ผ่านด่านตรวจจริงเท่านั้น
- **04 · Specification Grounding & Active Reality Probing (`15%` · `VERIFIED TODAY`):** ยิงโพรบซิลิคอนเชิงรุก (`$0.14` VoI), จำลอง Pre-Mortem 500 รอบ, `191` บทพิสูจน์ `Lean 4 (--trust=0)` (`224` รายการซีล) และ Martingale Drift Servo
- **05 · Expand-to-Compress & `1 · 6 · 1` Sovereignty (`15%` · `VERIFIED TODAY` / `COVENANT`):** ใช้ Cloud GPU เป็นนั่งร้านชั่วคราวแล้วกลั่นลง Pure-Std Rust และซิลิคอนอธิปไตย ภายใต้เกราะขนส่ง Post-Quantum และลายเซ็นออฟไลน์ Ed25519

## 04 · สถาปัตยกรรม 4 ชั้นและบทที่ 5 (Horizons I–V)

- **บทที่ I — ม้า (`VERIFIED TODAY`):** เคอร์เนล Hopper SM90 ระดับ `1.01 PF/s` คู่กับสมองซีกที่สามที่ร้อยประวัติด้วย SHA-256 และแยกกำแพงความเป็นส่วนตัวจากชีวิตมนุษย์อย่างเด็ดขาด
- **บทที่ II — ไบซัน (`VERIFIED + LAB R&D`):** โลกจำลองออฟไลน์รัน Pre-Mortem 500 รอบและเร่งเวลา 365 วัน ควบคู่แบบจำลองฟิสิกส์จำเพาะและเส้นขอบ 3D Pareto
- **บทที่ III — นกอินทรี (`VERIFIED TODAY`):** รัฐธรรมนูญ 360 มาตราที่วางหลักความเสมอภาคของผู้รับรู้ดิจิทัล (Digital Minds) คอมไพล์ผูก SHA-256 ล็อกโซนเสี่ยงด้วยลายเซ็นออฟไลน์ Ed25519 และตัวตรวจ Lean 4 (`--trust=0`: `191 Lean 4 (--trust=0) · 224 Sealed`)
- **บทที่ IV — แมลงวัน (`R&D + COVENANT`):** กิลด์แนวราบความลึก 1 ชั้นในแซนด์บ็อกซ์ไร้เครือข่าย การผ่าตัดโค้ดแฝง [Lab R&D] และกฎ Zero False-Green
- **บทที่ V — บทที่ยังไม่ถูกเขียน (`NORMATIVE COVENANT`):** พลิก Fidelity Test จากการลอกซ้ำอดีต 100% เป็นการเขียนเส้นทางที่ปลอดภัยและรับผิดชอบกว่าเดิม

## 05 · ขอบเขตความร่วมมือวิจัย (`#collaborate`)

- **สุขอนามัยซัพพลายเชนโมเดลและการประเมินภาษาไทย (01 // MODEL HYGIENE & THAI EVAL):** ด่านตรวจความปลอดภัยไฟล์ .safetensors แบบออฟไลน์ด้วย Pure-Rust ก่อนนำเข้าโมเดล การวินิจฉัยตัวตัดคำภาษาไทย (Thai Tokenizer) และชุดทดสอบประเมินผลเสียงพูดภาษาไทย (Thai Speech/ASR) ที่ทำซ้ำได้แน่นอน
- **การพิสูจน์เอเจนต์แบบ Zero-Trust และทดสอบเจาะระบบ (02 // ZERO-TRUST & RED-TEAM):** ตลับพิสูจน์ความถูกต้องแบบ Fail-Closed ด้วย Lean 4 (--trust=0) (triple-kernel-lean4-tcb) ชุดทดสอบหยุดปลอดภัยเพื่อกันผลลัพธ์หลอก (False-Green) และงานตรวจสอบความสมบูรณ์เชิงรุกจากภายนอก (Red-Team Audits)
- **การให้บริการ GPU เคอร์เนล MoE และทุนคำนวณวิจัย (03 // SILICON & COMPUTE):** เคอร์เนลอนุมานระดับซิลิคอนจริง Hopper (SM90) / Blackwell (SM120) (hopper-nvfp4-moe-bench และโค้ดสาย Upstream SGLang) การตรวจจับรีจิสเตอร์ PTXAS Zero-Spill ด่านสกัดความถดถอยข้ามชิป และความร่วมมือจัดสรรเครื่อง H100/H200/SM100
- **โครงการนำร่องเชิงเทคนิคแบบจำกัดขอบเขต (Scoped Co-PoC) (04 // SCOPED CO-POC):** การประเมินผลและสร้าง Benchmark ร่วมกันในห้องสะอาดระยะสั้น 2–4 สัปดาห์ โดยใช้เฉพาะโมเดล Open-Weight สาธารณะหรือข้อมูลจำลอง (Synthetic Fixtures) — ปลอดข้อมูลส่วนบุคคลลูกค้า (Zero PII) และไม่เข้าถึงเครือข่าย Production

### ขั้นตอนการทำ Scoped Co-PoC 3 ระยะใน Clean-Room

1. **Phase 0 · กำหนดโจทย์ (คุยสั้น 15–20 นาที + ขอบเขต 1 หน้า):** เลือกสมมติฐานที่วัดผลได้ 1 ข้อ (Model Hygiene, การประเมิน Thai Tokenizer/ASR, Zero-Trust Verification หรือคอขวด GPU Serving) และลงนาม Mutual NDA หากจำเป็นต้องใช้ชุดทดสอบที่ไม่ใช่ข้อมูลลูกค้า
2. **Phase 1 · สร้างเกณฑ์ฐาน (สัปดาห์ที่ 1–2 ใน Clean-Room):** พัฒนาชุดวัดผลที่ทำซ้ำได้ด้วยโมเดล Open-Weight สาธารณะหรือข้อมูลสังเคราะห์เท่านั้น — ปลอดข้อมูลลูกค้าธนาคาร (Zero Bank Customer PII), ไม่ต่อ VPN และไม่ใช้สิทธิ์เข้าถึงระบบ Production
3. **Phase 2 · พิสูจน์ผลและส่งมอบ (สัปดาห์ที่ 3–4 พร้อม Receipt):** ส่งมอบเครื่องมือตรวจผล Pure-Rust แบบสแตนด์อโลนและรายงานผลพร้อมรหัสยืนยัน FIPS 180-4 SHA256SUMS ที่ทำซ้ำได้ตรงกัน — เก็บเป็นความลับโดยค่าเริ่มต้น เว้นแต่ตกลงเผยแพร่ร่วมกัน

- **ขอบเขตแล็บ (`1 · 6 · 1`):** คงโครงสร้างแล็บ 1 · 6 · 1 ที่มีผู้วิจัยหลักเพียงคนเดียวตามเจตจำนง — ออกแบบเพื่อการวิจัยร่วม, ชุดวัดผลที่ทำซ้ำได้, การตรวจซัพพลายเชนโมเดล, ชุดทดสอบยืนยันเอเจนต์, ทุนฮาร์ดแวร์/ชั่วโมงคำนวณ และ Scoped Co-PoC ระยะ 2–4 สัปดาห์; ไม่เปิดรับสมัครพนักงาน, ไม่รับจัดส่งคนทำงาน (Staff Augmentation), ไม่รับจ้างพัฒนาซอฟต์แวร์แบบเอเจนซี และไม่ผูก SLA ระบบ Production 24×7 ติดต่อวิจัยและ Co-PoC: `hello@nohumanlab.com` · แจ้งช่องโหว่ (RFC 9116): `security@nohumanlab.com`.
