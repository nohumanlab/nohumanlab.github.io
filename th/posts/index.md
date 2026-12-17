# คลังแฟ้มวิจัยและบันทึกพิสูจน์ผลเชิงประจักษ์ | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/th/posts/ | Language: th | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/th/posts/
- **Alternate Languages:** https://nohumanlab.com/posts/ (en) · https://nohumanlab.com/zh/posts/ (zh-Hans)
- **Updated:** 2026-12-17

> รวมบทความวิจัยบนซิลิคอนจริงและบันทึกวิศวกรรมของ NoHuman Lab พร้อมไฟล์ Markdown และรหัสตรวจสอบ SHA-256

## รายการแฟ้มวิจัยทั้งหมด (8 ชิ้น)

### #2026-08 · ดัชนีสุขภาพโทเคนไนเซอร์ Open-LLM ภาษาไทยและอาเซียน ปี 2026 (ตรวจ 40 โมเดล, $0.00 GPU) (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/
- **สรุป:** ผลตรวจแบบไร้ GPU ข้าม 40 โมเดลบน Hugging Face (+4 คลังที่ข้าม): มีเพียง 6 รุ่นเข้าถึงไทย 100.00% (Typhoon-2.1, Gemma/Nemotron-SEA-LION, SeaLLM-v2.5) ขณะที่ 10 โมเดลไทยใช้ไฟล์ Qwen3-4B (aeb13307, ตาย 61.42%) และกลุ่ม 248K ตาย 64.31% ไทย + 48.30% เมียนมา

### #2026-07 · การพิสูจน์สุขอนามัยโทเคนไนเซอร์ Typhoon 2.1, ความตรงกันการประเมิน Thai ASR ระดับ VISAI และแนวทาง Scoped Co-PoC (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/
- **สรุป:** เจาะตรวจ scb10x/typhoon2.1-gemma3-4b (คำไทย Active 2,177/2,177, 0 แถวตาย, 0.00% unreachable ข้าม 10 ชุดอักษร เทียบจุดบอด \p{M} ใน Qwen) คู่ตัวประเมิน Thai ASR ภาษา Pure Rust เทียบตรง VISAI (40 โมเดล, max W-CER delta 0.0050% ใน ~0.58 s) และแกน Co-PoC 4 ด้าน

### #2026-06 · ระบบสืบค้นยารักษาโรคหายากแบบลงทะเบียนล่วงหน้า 5 ด่าน และการจำลอง 3 มิติ (IN-SILICO ONLY) (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/
- **สรุป:** เอนจิน Pure-Rust 5 ด่านตัดแถว OpenTargets ที่รั่วข้ามเวลาออก 97.1% (25,694/26,461) บีบกลุ่มหลอก 2.4x (0/96 FPR, q_BH=0.0016) ผสานจำลอง 3 มิติ AUROC 0.9194 ($0.0526) + OpenMM 16/16 ($0.00) พร้อมเกณฑ์เด็ก PED 8.4

### #2026-05 · ช่องโหว่ \p{M} Blind Spot: เหตุใดคลาส Unicode ที่หายไปเพียงตัวเดียวจึงฆ่าคำไทย 61% ในโมเดล LLM (2026-12-16)

- **HTML:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/
- **สรุป:** ผลสแกน Pure-Rust แบบไร้ GPU ข้าม 14 โมเดล × 11 ชุดอักษร และไฟล์ .safetensors จริง 5 รุ่น: Regex ที่ขาด \p{M} หั่นคำไทย 1,578 คำ (61.38%) จนตรงกับแถวตาย 1:1 (cos >= 0.985) พร้อมคำเตือนห้าม Hot-Patch และวิธีล้างด้วย WeightSeal Tier A1

### #2026-04 · ทะลุต่ำกว่า 7 ms/step สำหรับ Qwen4-35B-A3B บน RTX 5090 ใบเดียว: ผ่าซิลิคอนและแผนงาน v17–v19 (2026-12-14)

- **HTML:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/
- **สรุป:** ทดสอบ Paired A/B บน RTX 5090 ใบเดียวกดเวลาสเต็ปเหลือ 6.985 ms/step (1.314×, โค้ด 639.57 tok/s, ลด VRAM -754 ถึง -926 MiB) หลังตัดช่องว่าง CPU 676 µs ลง -98.2% ซ้ำครบ 4 โฮสต์ พร้อมบทเรียน H200 NO_GO และแผน v17–v19

### #2026-03 · หยุด AI โกงบทพิสูจน์: ผ่าตัวตรวจ Pure-Rust Lean 4 (--trust=0) แบบ Fail-Closed 7 ด่าน (2026-12-03)

- **HTML:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/
- **สรุป:** เหตุผลที่ exit code 0 ของ Lean ยังโกงได้, การสกัดช่องโหว่ครบ 10/10 ด้วยท่อ Pure-Rust 7 ด่าน (O_NOFOLLOW, Lexer, i128, prlimit, Nonce Harness, --trust=0) และผลรันจริง 24/24 ชุด

### #2026-02 · ทะลุ 1.01 PF/s บน Hopper SM90 NVFP4 MoE — ถอดรหัสฟิสิกส์ E4M3FN Subnormal Crushing บน H200 (2026-12-03)

- **HTML:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/
- **Markdown:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/index.md
- **English:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/
- **สรุป:** เจาะลึกการปลดล็อก FP8 WGMMA ทะลุเพดาน BF16 ของ H200 (1,009.9 TF · เร็วกว่า Marlin 3.95× · 0/45 spills) เหตุผลที่ Per-Token W4A8 เพี้ยน +1.481% PPL และการคุมความแม่นยำด้วย Sub-Row Blockwise

### #2026-01 · เบื้องหลังด่านบังคับผลลัพธ์สกัดแพตช์ +28% H100 ที่พัง -12.5% บน H200 ($0.14) (2026-11-24)

- **HTML:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/
- **Markdown:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/index.md
- **English:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/
- **简体中文 (ZH):** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/
- **สรุป:** ผ่าตัดหลักฐาน cuobjdump ข้ามซิลิคอน H100→H200 การลด Graph VRAM -39% และเหตุผลที่ด่านตรวจซิลิคอนจริงคุ้มค่าตั้งแต่วันแรก

