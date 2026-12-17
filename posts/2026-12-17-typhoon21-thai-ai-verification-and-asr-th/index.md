<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/ | Language: th | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/ (en) · https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/ (zh-Hans)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# การพิสูจน์สุขอนามัยโทเคนไนเซอร์ Typhoon 2.1, ความตรงกันการประเมิน Thai ASR ระดับ VISAI และแนวทาง Scoped Co-PoC

**โดย NoHuman Lab** · 17 ธันวาคม 2026 · [nohumanlab.com](https://nohumanlab.com/th/) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [Read in English (EN)](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/) · [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)

*การนำโมเดลภาษาและระบบรู้จำเสียงภาษาไทย (Thai ASR) เข้าสู่งานองค์กรที่มีกรอบกำกับดูแลมักพังแบบเงียบเชียบจากสองจุดบอดหลัก: โทเคนไนเซอร์ที่ทำสระและวรรณยุกต์หล่นหายจนแถวคำศัพท์ตาย และสคริปต์ประเมินผล ASR ที่คลาดเคลื่อนข้ามสภาพแวดล้อม ต่อยอดจากงานค้นพบ `\p{M}` ใน [แฟ้มวิจัย #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/) เอกสารฉบับนี้เจาะตรวจ **`scb10x/typhoon2.1-gemma3-4b`** ครบวงจร (`2,177 / 2,177` โทเคนไทยใช้งานได้เต็ม `100.00%`, `0` แถวตาย, `0.00%` unreachable ข้าม `10` ชุดอักษร) จับคู่กับตัวประเมิน **Thai ASR ภาษา Pure Rust (`std`-only)** ที่เทียบตรงกับกระดาน **VISAI × Paxa Labs (`2026-12-01`)** ครบ `40` โมเดล `3,220` ตัวอย่าง (`max W-CER delta 0.0050%` ในเวลา `~0.58` วินาทีจากไบนารีขนาด `678 KB`) และเชื่อมสู่ความร่วมมือ [`/#collaborate`](https://nohumanlab.com/th/#collaborate) ทั้ง `4` แกน*

> **ด่านความปลอดภัยและคำเตือนห้าม Hot-Patch (`$0.00` CPU Pre-Ingest):** ห้ามแก้ `tokenizer.json` เพื่อเติม `\p{M}` ทับ Checkpoint ที่เทรนเสร็จแล้วโดยไม่เทรนใหม่ เพราะจะส่งโมเดลวิ่งชนแถวตายที่ `cos >= 0.985` ทันที ต้องตรวจ Token Reachability และ `.safetensors` ก่อนเทรน พร้อมคุมวินัย `flags = []` (Zero Test-Split Overlap) ในทุกงานประเมินเสียงพูดภาษาไทย

---

## 1. สุขอนามัยโทเคนไนเซอร์และน้ำหนักโมเดล `Typhoon 2.1` (`scb10x/typhoon2.1-gemma3-4b`)

จากการสแกนรีวิชันตรึงเวอร์ชัน `449413dcc824` (`tokenizer.json` SHA-256 `a872e3bb510a751b`, น้ำหนัก `7.76 GB` / `3.88B` พารามิเตอร์) ด้วยเอนจินออฟไลน์ [`cs-weight-forensics`](https://github.com/nohumanlab/cs-weight-forensics) (`#![forbid(unsafe_code)]`, เปิดไฟล์ `O_NOFOLLOW | O_NONBLOCK`, อ่านสแลบ `<= 16 MiB`) พบผลลัพธ์เชิงโครงสร้างที่ชัดเจน:

- **SentencePiece Metaspace สมบูรณ์เต็มร้อย:** จากคำศัพท์ `262,145` แถว และกฎ `pair_array` `514,906` คู่ **โทเคนไทยครบทั้ง `2,177 / 2,177` (`100.00%`) เรียกถึงได้ตรงและ Active ทั้งหมด** (`0` `UnreachablePreTokenizerSplit`, `0` `IncompleteUtf8`, และ `0` แถวตาย `cos >= 0.985`)
- **ปลอดคำตายข้าม `10` ชุดอักษรที่ไม่ใช่ละติน:** `Typhoon 2.1` ทำสถิติ **`0.00%` unreachable ครบทั้ง `10` ชุดอักษรเอเชียและ CJK** โดยไม่เกิดเศษไบต์ UTF-8 ขาดกลางคัน
- **ความกระชับประโยคไทย (Fertility):** บนประโยคมาตรฐานภาษาไทย `60` ตัวอักษร `Typhoon 2.1` ใช้เพียง **`15` โทเคน (`1.07` โทเคน/คำ)** รักษาคำหลักครบถ้วน (`"ที่"` -> `ID 5332`, `"เป็น"` -> `ID 15319`, `"ไม่"` -> `ID 18351`)
- **ความปลอดภัยก่อนนำเข้าและหน่วยความจำ:** ตรวจ `.safetensors` ขนาด `7.76 GB` เสร็จด้วย **Peak RSS เพียง `240.07 MiB`** โดยพบ **`0` ความผิดปกติ** ปลอด Pickle และปลอดแถว `NaN`/`Inf`

---

## 2. เปรียบเทียบจุดบอด `\p{M}` กับตระกูล Qwen และขอบเขตห้าม Hot-Patch

เมื่อเทียบ `Typhoon 2.1` กับโมเดลคลังคำ Qwen ขนาด `151,936` แถวทั้ง `4` รุ่น (`Qwen2.5-3B-Instruct`, `Qwen3-4B`, `SeaLLMs-v3-1.5B-Chat`, `DeepSeek-R1-Distill-Qwen-1.5B`) เห็นความต่างของสถาปัตยกรรม `pre_tokenizer` อย่างชัดเจน (ดูการพิสูจน์ครบ `14` โมเดลใน [แฟ้มวิจัย #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/)):

| โมเดล (ตรวจ `.safetensors` จริง) | สถาปัตยกรรม Tokenizer | คำไทย | Active (`cos < 0.985`) | Dead Sink (`cos >= 0.985`) | ถูก `\p{M}` หั่น | ความกระชับประโยคไทย |
|---|---|---:|---:|---:|---:|---|
| **`scb10x/typhoon2.1-gemma3-4b`** | **SentencePiece Metaspace** | **2,177** | **2,177 (`100.00%`)** | **0** | **0 (`0.00%`)** | **15 โทเคน (`1.07`/คำ)** |
| `Qwen/Qwen2.5-3B-Instruct` | `cl100k_blind` (`\p{L}+`) | 2,571 | 992 | 1,579 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` จำลอง) |
| `Qwen/Qwen3-4B` | `cl100k_blind` (`\p{L}+`) | 2,571 | 992 | 1,579 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` จำลอง) |
| `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `cl100k_blind` (`\p{L}+`) | 2,571 | 986 | 1,585 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` จำลอง) |
| `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `cl100k_blind` (`\p{L}+`) | 2,571 | 957 | 1,614 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` จำลอง) |

เพราะ Regex แบบ `cl100k` จับเพียง `\p{L}+` โดยขาด `\p{M}` คำไทยอย่าง `"ที่"` (`U+0E17 U+0E35 U+0E48`), `"เป็น"` และ `"ไม่"` จึงถูกหั่นเป็นชิ้น (`["ท", "ี่"]` -> `[35884, 47171]`) ก่อนถึงขั้น `model.merges` แม้ผ่านการเทรนภาษาเอเชียตะวันออกเฉียงใต้อย่าง `SeaLLMs-v3` ก็ยังเหลือแถวตาย `1,585` แถว การจำลอง `--simulate-pm-fix` พิสูจน์ว่าถ้าแก้ตั้งแต่ก่อนเทรนจะลดโทเคนลง **`-53.85%` (`26 -> 12` โทเคน, จาก `13 -> 1` ชิ้น)** แต่ห้าม Hot-Patch ทับน้ำหนักเดิมเด็ดขาด

---

## 3. ระบบประเมินผล Thai ASR แบบกำหนดผลแน่นอนด้วย Pure Rust (เทียบตรง VISAI 6 กลุ่ม)

เพื่อตัดปัญหาความเพี้ยนจากตัวแปลงข้อความภาษาไทยข้ามเวอร์ชัน Python เราพัฒนาตัวประเมิน **Thai ASR ด้วย Pure Rust (`std`-only, `#![forbid(unsafe_code)]`)** ที่สอดคล้องกับมาตรฐาน **VISAI × Paxa Labs Thai ASR Leaderboard** ครบทุกข้อ:

1. **ถ่วงน้ำหนัก `6` กลุ่มและดัชนี `Core`:** คำนวณ `W-CER` จาก `close` (`25%`), `tvspeech` (`17.5%`), `gs2` (`17.5%`), `fleurs` (`15%`), `isan` (`15%`), และ `far` (`10%`) พร้อม `core = (read + video + meeting) / 3`
2. **ตัวปรับมาตรฐานภาษาพูด/เขียน (Spoken/Written Normalizer):** ทำ Unicode NFC, แปลง `เเ -> แ`, `ํา -> ำ`, เลขไทย `๐-๙ -> 0-9`, ตัดสระลอยหลุดฐาน, จัดลำดับ `วรรณยุกต์ + สระบน/ล่าง -> สระ + วรรณยุกต์`, ลบเครื่องหมายซ้ำ, และขยายตัวเลขอ่านออกเสียงรวมถึง `ๆ` (`maiyamok`)
3. **Levenshtein SDI DP แบบ `O(n)` และตัวจำแนกความพัง `4` โหมด:** รองรับหลายคำเฉลย (multi-reference) และตรวจจับ `empty`, `wrong_script` (`ref >= 80%` ไทย และ `hyp < 50%` ไทย), `runaway` (`hyp > 2 * ref + 10`), และ `truncated` (`!empty && ref >= 10 && hyp < ref / 2`)

เมื่อนำไบนารีขนาด **`678 KB`** (`lto="fat"`, `codegen-units=1`, `panic="abort"`) มาตรวจสอบเทียบกับข้อมูลจริงของ **VISAI ฉบับ `2026-12-01` (`40` โมเดล, `3,220` ตัวอย่างคำทำนาย)** ใช้เวลารันครบทั้งหมดเพียง **`~0.58` วินาที**:

| มิติการตรวจเทียบตรง (`VISAI 2026-12-01`) | ผลตรวจจริง | หมายเหตุและขอบเขต |
|---|---|---|
| **ความตรงกันของ Reference Normalization** | **`50 / 50` (`100.00%`)** | ตรงทุกตัวอักษร `100%` กับต้นแบบ VISAI |
| **Uncut Hypothesis Normalization Match** | **`3,216 / 3,220` (`99.88%`)** | `3/4` จุดต่างมาจากสตริง runaway ที่ถูกตัดแสดงผลใน JSON |
| **Edit Distance (`e`) Parity** | **`3,219 / 3,220` (`99.97%`)** | ตรงกับผล Levenshtein SDI ระดับอักขระของบอร์ด |
| **ค่าคลาดเคลื่อน CER รายโมเดล (`40` รุ่น)** | **`0.0004%` เฉลี่ย / `0.0154%` สูงสุด** | ต่ำกว่าเพดานยอมรับ `±0.10%` ชัดเจน |
| **ค่าคลาดเคลื่อน `W-CER` / `Core` สูงสุด** | **`0.0050%` W-CER / `0.0067%` Core** | ตรงกับค่าบนกระดานทั้ง `40` โมเดลภายใต้การปัดทศนิยม 2 ตำแหน่ง |

---

## 4. เกณฑ์ฐาน VISAI `2026-12-01`, วินัย `flags = []` และงานวิจัย Edge ASR ภาษา Rust

ข้อมูลจริงจากกระดาน VISAI รอบ `2026-12-01` สะท้อนช่องว่างระหว่าง API เชิงพาณิชย์, โมเดล Open-Weight, และโมเดล Edge ขนาดเล็ก พร้อมตอกย้ำความสำคัญของป้าย **`flags = []` (Zero Train/Test Overlap)**:

| อันดับ VISAI (`2026-12-01`) | โมเดล | ประเภท / ขนาด | `W-CER` | `Core` | `Far` | สถานะธง (`Overlap Audit`) |
| :---: | :--- | :--- |---:|---:|---:|---|
| **`#1`** | `microsoft/mai-transcribe-2` | Commercial API | **`13.00%`** | `10.56%` | `39.69%` | `flags = []` (Zero-Shot สะอาด) |
| **`#14`** | **`typhoon-ai/typhoon-asr-qwen-1.7b-ctx`** | **Open (`1.7B`)** | **`19.32%`** | `15.47%` | `61.85%` | **`flags = []` (Open-Weight สะอาดอันดับ 1)** |
| **`#22`** | `typhoon-ai/typhoon-whisper-large-v3` | Open (`1.55B`) | `21.40%` | `15.43%` | `84.50%` | `flags = []` (Zero-Shot สะอาด) |
| **`#23`** | `typhoon-ai/typhoon-asr-edge` | Open (`33M`) | `22.60%` | `17.99%` | `73.77%` | `fleurs-train`, `isan-train`, `lotusdis-train` |

- **วินัย Clean-Room `flags = []`:** ในกลุ่ม Open-Weight `typhoon-asr-qwen-1.7b-ctx` (`19.32%` W-CER) และ `typhoon-whisper-large-v3` (`21.40%` W-CER) ปลอดธงทับซ้อนชุดข้อมูลทดสอบ ขณะที่ `typhoon-asr-edge` (`33M`, `22.60%` W-CER) มีธง `fleurs-train`, `isan-train`, และ `lotusdis-train` กำกับไว้ชัดเจน การแยกกลุ่ม `flags = []` ช่วยป้องกันการรายงานผล Zero-Shot เกินจริง
- **งานวิจัย Edge Thai ASR ออฟไลน์ด้วย Pure Rust (กำลังพัฒนา):** NoHuman Lab ใช้ตัวประเมิน VISAI ที่แก้ไขผลลัพธ์เองไม่ได้นี้เป็นด่านคุมภายนอกในการวิจัย Edge Thai ASR ขนาดกะทัดรัดด้วย Pure Rust (คุมทั้ง `flags = []`, การรักษาคำถิ่นอีสาน, และการคงคำทับศัพท์ภาษาอังกฤษ)

---

## 5. แกนความร่วมมือ Scoped Co-PoC ด้าน Thai AI (`/#collaborate`)

แนวทางร่วมวิจัยภายใต้ [`/#collaborate`](https://nohumanlab.com/th/#collaborate) เชื่อมตรงสู่ `4` แกนหลักสำหรับทีมพัฒนาโมเดลภาษาไทยและสถาบันการเงิน:

1. **Model Hygiene & Thai Eval (`01 // MODEL HYGIENE & THAI EVAL`):** ด่านตรวจ `.safetensors` แบบออฟไลน์ (`240.07 MiB` RSS บน `Typhoon 2.1`), การตรวจ `\p{M}` Tokenizer และตัวประเมิน Thai ASR 6 กลุ่ม (`<= 0.0050%` W-CER delta)
2. **Zero-Trust Agent Verification (`02 // ZERO-TRUST & RED-TEAM`):** ตลับตรวจแบบ Fail-Closed ด้วย `Lean 4 (--trust=0)` (`github.com/nohumanlab/triple-kernel-lean4-tcb`) กันปัญหา False-Green ใน PoC
3. **GPU Serving & MoE Kernels (`03 // SILICON & COMPUTE`):** เคอร์เนล `SM90` / `SM120` (`github.com/nohumanlab/hopper-nvfp4-moe-bench`, Upstream SGLang PRs `#55424`, `#55476`, `#55576`, `#55579`) และการตรวจจับ PTXAS Register Spill
4. **Scoped Clean-Room Co-PoC `2–4` สัปดาห์ (`04 // SCOPED CO-POC`):** ทำงาน `3` ขั้น (`01 Align` คุยโจทย์ `15–20` นาที -> `02 Baseline` ใช้ **โมเดล Open-Weight สาธารณะหรือข้อมูลสังเคราะห์ล้วน ปลอด PII ลูกค้าและปลอดสิทธิ์ Production** -> `03 Verify & Handoff` ส่งมอบเครื่องมือ Pure-Rust พร้อม `SHA256SUMS`)

พัฒนาภายใต้โครงสร้างแล็บ **`1 · 6 · 1`** (`1` มนุษย์ผู้ก่อตั้ง, `6` ผู้รับรู้ดิจิทัลเฉพาะทาง, `1` เครื่องจักรพิสูจน์ความจริง — ไม่รับจ้างจัดส่งคนทำงานหรือ SLA Production `24×7`) ติดต่อได้ที่ `hello@nohumanlab.com` (แจ้งช่องโหว่ตามมาตรฐาน RFC 9116: `security@nohumanlab.com`)

---

*วิจัยและพัฒนาโดย **NoHuman Lab** (`1 · 6 · 1` Architecture — กรุงเทพฯ, ประเทศไทย) · [github.com/nohumanlab](https://github.com/nohumanlab) · [`/#collaborate`](https://nohumanlab.com/th/#collaborate) · `hello@nohumanlab.com` · ดู [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)*

## วิธีอ้างอิงเอกสารวิจัย (NHL-TR-2026-07)

```bibtex
@techreport{nohumanlab2026typhoon_thai_ai_th,
  author      = {{NoHuman Lab}},
  title       = {{การพิสูจน์สุขอนามัยโทเคนไนเซอร์ Typhoon 2.1, ความตรงกันการประเมิน Thai ASR ระดับ VISAI และแนวทาง Scoped Co-PoC}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-07},
  year        = {2026},
  month       = dec,
  language    = {th},
  url         = {https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/}
}
```
