<!-- Canonical: https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/ | Language: th | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/ (en) · https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/ (zh-Hans)
- **Published:** 2026-12-16
- **Updated:** 2026-12-17

# ช่องโหว่ `\p{M}` Blind Spot: เหตุใดคลาส Unicode ที่หายไปเพียงตัวเดียวจึงฆ่าคำไทย `61%` ในโมเดล LLM

**โดย NoHuman Lab** · 16 ธันวาคม 2026 · [nohumanlab.com](https://nohumanlab.com/th/) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [Read in English (EN)](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/) · [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)

*เมื่อโมเดล Open-Weight มีแถว Embedding ภาษาไทยนอนตายอยู่ถึง `1,579` แถวและกระจุกตัวเป็นเวกเตอร์ทิศทางเดียวกัน (`cos >= 0.985`) จนเหลือคำที่ใช้งานจริงเพียง `992` จาก `2,571` คำ ความเข้าใจทั่วไปมักโทษว่าข้อมูลเทรนภาษาไทยมีน้อยเกินไป ทว่าแม้แต่โมเดลที่ต่อยอดสำหรับเอเชียตะวันออกเฉียงใต้อย่าง `SeaLLMs-v3-1.5B-Chat` (`1,585` แถวตาย) และ `DeepSeek-R1-Distill-Qwen-1.5B` (`1,614` แถวตาย) ก็ยังไม่สามารถปลุกคำเหล่านี้ขึ้นมาได้ เมื่อเราพัฒนาเอนจิน Pure Rust (`cs-weight-forensics script-xray`, `#![forbid(unsafe_code)]`) สแกนโทเคนไนเซอร์ที่ตรึงเวอร์ชัน **14 รุ่น** ข้าม **11 ชุดอักษร Unicode** (`$0.00` GPU) และจับคู่กับไฟล์ `.safetensors` จริง **5 รุ่น** (ภายใต้ชุดสแกน **8 รุ่น `24.42B` พารามิเตอร์ `48.85 GB` ใช้ RAM `< 300 MiB`**) จึงพบสาเหตุทางคณิตศาสตร์ที่แท้จริง: Regex ใน `pre_tokenizer.Split` ลืมคลาส `\p{M}`*

---

## 1. กลไกต้นตอภายใน `tokenizer.json`

คำไทยครบทั้ง `2,571/2,571` คำ (`100%`) ในคลังคำขนาด `151,936` แถว (`151,643` core vocab) ของตระกูล Qwen (`Qwen2.5-3B-Instruct`, `Qwen3-4B`, `SeaLLMs-v3-1.5B-Chat`, `DeepSeek-R1-Distill-Qwen-1.5B`) มีกฎ BPE Merge ใน `model.merges` (`151,387` กฎ) ครบถ้วนสมบูรณ์ กฎลำดับที่ `123,572` ระบุชัดเจนให้รวม `"ท" + "ี่" -> "ที่"` (`ID 123828`)

แต่ `pre_tokenizer.Split` ของรุ่นที่ปล่อยใช้งานกลับใช้ Regex สไตล์ `cl100k` ดังนี้:

```text
(?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\r\n\p{L}\p{N}]?\p{L}+|\p{N}| ?[^\s\p{L}\p{N}]+[\r\n]*|\s*[\r\n]+|\s+(?!\S)|\s+
```

Regex นี้จับเฉพาะ `\p{L}+` (พยัญชนะ) โดย **ไม่มี `\p{M}`** (`Nonspacing_Mark`, `Spacing_Mark`, `Enclosing_Mark`) ในภาษาอังกฤษแบบ NFC แทบไม่มีอักขระ `\p{M}` แต่ในภาษาไทย ลาว เขมร เมียนมา เทวนาครี เบงกาลี ทมิฬ อารบิกแบบใส่สระ และเวียดนามแบบ NFD สระบน/ล่างและวรรณยุกต์ทุกตัว (`ั ิ ี ึ ื ุ ู ็ ่ ้ ๊ ๋ ์`) อยู่ใน `\p{M}` ทั้งหมด:

- `"ที่"` (`U+0E17 U+0E35 U+0E48`) ถูกหั่นขาดตั้งแต่หน้าด่านเป็น `["ท", "ี่"]` -> ได้โทเคน `[35884, 47171]` แทนที่จะเป็น `ID 123828`
- `"เป็น"` ถูกหั่นเป็น `["เป", "็น"]` -> `[123900, 123909]` แทน `ID 124027`
- `"ไม่"` ถูกหั่นเป็น `["ไม", "่"]` -> `[86032, 18625]` แทน `ID 124033`

เพราะกฎ BPE ไม่สามารถรวมชิ้นส่วนข้ามขอบเขตของ `pre_tokenizer` ได้ **คำไทยที่มีสระ/วรรณยุกต์ถึง `1,578` คำ (`61.38%`) — บวกอีก `1` โทเคนที่เป็นเศษ UTF-8 ไม่สมบูรณ์ (`ID 139793`) รวม `1,579` โทเคน (`61.42%`) — จึงถูกปิดตายทางคณิตศาสตร์ตลอดกาล** นอกจากนี้ Regex เดียวกันยังหั่นคำอารบิกใส่สระขาด `75/3,635` คำ (`2.09%` รวมเศษ UTF-8 และกฎซ้อน), ตัวแปร CJK `1` คำ (`ID 119349`), และคำเทวนาครี/เบงกาลีที่ถูก `NFC` แตกตัวอีกอย่างละ `1` คำ (`ID 149312`, `ID 149527`)

---

## 2. ระเบียบวิธี Pure Rust (`script-xray` และ `--simulate-pm-fix`)

`cs-weight-forensics` (แกนตรวจเปิดโค้ด `Apache-2.0` + ชุดล้างน้ำหนักปิดเครือข่าย `WeightSeal Enterprise`) ทำงานแบบออฟไลน์ `100%` บน CPU (ไม่มีไลบรารีเครือข่าย/TLS ในไบนารี, เปิดไฟล์ด้วย `O_NOFOLLOW | O_NONBLOCK`, อ่านเทนเซอร์เป็นแผ่น `<= 16 MiB` ข้าม I/O ได้ `82.70%–98.51%`)

เอนจิน `script-xray` อ่านโครงสร้างจริงครบทุกชั้นของ `tokenizer.json` (`normalizer` Unicode 15.0 NFC, `pre_tokenizer`, `model.vocab`, `model.merges` ทั้งแบบ `legacy_string` และ `pair_array`, `ignore_merges`, `byte_fallback`, `decoder`) แล้วจำแนกทุกโทเคนที่ไม่ใช่ Special Token ออกเป็น 5 สถานะชัดเจน:

1. `DirectlyReachable`: ผ่านท่อตัดคำมาตรฐานแล้วได้ `[token_id]` ตรงตัว
2. `UnreachablePreTokenizerSplit`: ถูก `pre_tokenizer` หั่นออกเป็น `k > 1` ชิ้นก่อนเข้า BPE
3. `UnreachableMergeShadowed`: มีชิ้นเดียวแต่ถูกคู่ Merge ลำดับต้นๆ ชิงรวมไปก่อน
4. `UnreachableNoMergeRule`: ไม่มีเส้นทางกฎ BPE ที่สร้างโทเคนนั้นได้
5. `UnreachableIncompleteUtf8`: ไบต์ดิบของโทเคนไม่ใช่ UTF-8 ที่สมบูรณ์

โหมดจำลอง `--simulate-pm-fix` ขยาย `\p{L}` เป็น `[\p{L}\p{M}]` (และกัน `\p{M}` ออกจากกลุ่มเครื่องหมายวรรคตอน) โดยตรึง `vocab` และ `merges` เดิมไว้ แล้ววัดอัตราฟื้นคืนคำศัพท์และจำนวนโทเคนบนชุดประโยคมาตรฐาน `12` ประโยค

---

## 3. เทียบ `5` สายพันธุ์ Tokenizer ข้าม `14` โมเดลจริง

| โมเดล | สายพันธุ์ Tokenizer | Vocab | ไทยถูกหั่น / รวม (ตาย) | อารบิกถูกหั่น / รวม | ไทย Fertility | อารบิก Fertility | เวียดนาม NFD |
|---|---|---:|---:|---:|---:|---:|---|
| `Qwen2.5-3B-Instruct` | `cl100k_blind_vocab` | 151,665 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `Qwen3-4B` | `cl100k_blind_vocab` | 151,669 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `SeaLLMs-v3-1.5B-Chat` | `cl100k_blind_vocab` | 151,646 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `DeepSeek-R1-Distill-1.5B` | `cl100k_blind_vocab` | 151,665 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `Llama-3.1-8B-Instruct` | `cl100k_blind_native` | 128,256 | 0 / 1,394 (3) | 0 / 3,787 | 24 -> 24 (0.0%) | 59 -> 59 (0.0%) | 33 -> 15 |
| `OLMo-2-0425-1B` | `cl100k_blind_native` | 100,278 | 0 / 58 (0) | 0 / 104 | 59 -> 59 (0.0%) | 83 -> 83 (0.0%) | 33 -> 15 |
| `GPT-2` | `gpt2_blind_sparse` | 50,257 | 0 / 0 (0) | 0 / 22 | 120 -> 120 (0.0%) | 109 -> 109 (0.0%) | 37 -> 15 |
| `OLMoE-1B-7B-0924` | `gpt2_blind_sparse` | 50,281 | 0 / 30 (2) | 0 / 92 | 64 -> 64 (0.0%) | 111 -> 111 (0.0%) | 15 -> 15 (NFC) |
| `SmolLM2-1.7B-Instruct` | `gpt2_blind_sparse` | 49,152 | 0 / 2 (0) | 0 / 32 | 116 -> 116 (0.0%) | 94 -> 94 (0.0%) | 37 -> 15 |
| `gpt-oss-20B` (`o200k`) | `o200k_pm_aware` | 200,019 | 0 / 1,561 (16) | 0 / 8,044 | 18 (native) | 63 (native) | 15 (native) |
| `Mistral-Nemo-2407` | `o200k_pm_aware` | 131,072 | 0 / 567 (4) | 0 / 9,444 | 25 (native) | 53 (native) | 15 (native) |
| `DeepSeek-V3` | `deepseek_v3_pm_aware` | 128,815 | 0 / 1,267 (20) | 0 / 3,190 | 17 (native) | 58 (native) | 15 (native) |
| `Typhoon-2.1-Gemma3-4B` | `sp_metaspace` | 262,145 | 0 / 2,177 (0) | 0 / 8,300 | 15 (native) | 53 (native) | 1 (native) |
| `Mistral-7B-v0.3` | `sp_metaspace` | 32,768 | 0 / 57 (0) | 0 / 70 | 61 (native) | 88 (native) | 1 (native) |

1. **สายพันธุ์ `cl100k_blind` ที่คลังคำขัดกับ Regex (ตระกูล Qwen):** ทั้ง 4 รุ่นใช้ `vocab` (`e5777b24...`), `merges` (`33ac6214...`), และท่อตัดคำ (`2bf6e8de...`) ตรงกันระดับไบต์ เมื่อจำลอง `--simulate-pm-fix` จะกู้คืนคำไทยครบ **`1,578/1,578` คำ** (`61.42% -> 0.04%`) และอารบิก **`73/75` คำ** (`2.09% -> 0.08%`) ลดจำนวนโทเคนประโยคไทยลง **`53.85%`** (`26 -> 12` โทเคน, จาก `13 -> 1` ชิ้น) และอารบิกลง **`22.50%`** (`80 -> 62` โทเคน) โดยไม่กระทบชุดควบคุม CJK (`22 -> 22`) และละติน (`14 -> 14`)
2. **สายพันธุ์ Native-Blind (`Llama-3.1-8B-Instruct`, `OLMo-2-0425-1B`):** เทรนภายใต้ Regex ที่ไม่มี `\p{M}` มาตั้งแต่ต้น ทำให้ไม่มีคำไทยเต็มคำ (`exact_vocab_token_id = null` สำหรับ `"ที่"`, `"เป็น"`, `"ไม่"`) แต่กลับจำเศษข้ามคำอย่าง `"็นท"`, `"่ได"`, `"้ม"` หรือเอาสระไปแปะติดเครื่องหมายจบประโยคเทวนาครี (`U+0948 U+0902 U+0964`, `ID 101130`) และเมื่อไม่มีตัวแปลง `NFC` ข้อความเวียดนามแบบ NFD จะแตกจาก `15` ชิ้นเป็น `33` ชิ้น (`18 -> 52` โทเคนบน `Llama-3.1`)
3. **สายพันธุ์ Legacy `GPT-2` Blind (`GPT-2`, `OLMoE-1B-7B`, `SmolLM2-1.7B`):** มีคำไทย `0–30` คำ จึงร่วงไปใช้ไบต์ดิบ (`116–120` โทเคนสำหรับประโยคไทย `60` ตัวอักษร; `186` โทเคน = `3.00` โทเคน/อักษรในเมียนมา)
4. **สายพันธุ์ `\p{M}`-Aware Regex (`gpt-oss-20B`, `Mistral-Nemo-2407`, `DeepSeek-V3`):** ไม่มีปัญหา Regex หั่นคำ (`0` split ครบทั้ง 11 ชุดอักษร) แต่ยังเหลือเศษไบต์ UTF-8 ไม่สมบูรณ์ (`IncompleteUtf8`) สูงในภาษาเมียนมา (`Mistral-Nemo` `107/234 = 45.73%`, `DeepSeek-V3` `33/61 = 54.10%`)
5. **สายพันธุ์ SentencePiece Metaspace (`Typhoon-2.1-Gemma3-4B`, `Mistral-7B-v0.3`):** ปลอดปัญหาทั้งสองแบบ `Typhoon-2.1` ทำสถิติ **`0.00%` unreachable ครบทั้ง 10 ชุดอักษรเอเชียและอารบิก** (`2,177/2,177` คำไทย active เต็มร้อย) และใช้จำนวนโทเคนน้อยที่สุด (`15` ไทย, `12` เทวนาครี, `10` เบงกาลี)

---

## 4. พิสูจน์จับคู่ `2x2` กับเวกเตอร์ `.safetensors` จริง (`5` โมเดล)

การเชื่อมผล `script-xray` เข้ากับค่าความยาวเวกเตอร์ (L2 norm) และการกระจุกตัวเชิงเส้น (`cos >= 0.985`) ในไฟล์ `.safetensors` ครอบคลุม **5 รุ่นที่สแกนน้ำหนักภาษาไทยจริง** (ข้อสรุปเรื่องแถวตายจำกัดเฉพาะ 5 รุ่นนี้เท่านั้น ส่วนอีก 9 รุ่นเป็นการตรวจ `tokenizer.json` ด้วยงบ `$0.00`):

| โมเดล (`.safetensors`) | คำไทยทั้งหมด | Active (`cos < 0.985`) | Dead Sink (`cos >= 0.985`) | เรียกถึง & Active | เรียกถึง & ตาย |
|---|---:|---:|---:|---:|---:|
| `Typhoon-2.1-Gemma3-4B` | 2,177 | 2,177 | 0 | 2,177 | 0 |
| `Qwen2.5-3B-Instruct` | 2,571 | 992 | 1,579 | 992 | 0 |
| `Qwen3-4B` | 2,571 | 992 | 1,579 | 992 | 0 |
| `SeaLLMs-v3-1.5B-Chat` | 2,571 | 986 | 1,585 | 986 | >= 6 |
| `DeepSeek-R1-Distill-Qwen-1.5B` | 2,571 | 957 | 1,614 | 957 | >= 35 |

ใน `Qwen2.5-3B` และ `Qwen3-4B` โทเคนที่เรียกถึงได้ `992` ตัวตรงกับแถว Active `992` แถวแบบ **`1:1`** และโทเคนที่ถูกหั่น `1,578` + เศษ UTF-8 `1` ตัว ตรงกับแถว Dead Sink `1,579` แถวแบบ **`1:1`** (`L2 norm` `0.405` และ `0.365` เทียบแถวอ้างอิง `1.115` และ `1.128`) ส่วนใน `SeaLLMs-v3` (`1,585` ตาย) และ `DeepSeek-R1-Distill` (`1,614` ตาย) พิสูจน์ได้ว่ามีคำที่เรียกถึงได้แต่ไม่เคยถูกเทรนเพิ่มอีกอย่างน้อย **`6`** และ **`35`** คำ และการ Fine-Tune ภาษาเอเชียตะวันออกเฉียงใต้ไม่สามารถปลุกคำที่ถูก `\p{M}` หั่นได้เลย เพราะ `pre_tokenizer.Split` ขวางทางเกรเดียนต์ตั้งแต่ต้นทาง

---

## 5. คำเตือนห้าม Hot-Patch และแนวทางแก้ด้วย `WeightSeal`

> **คำเตือนเชิงวิศวกรรม (ห้าม Hot-Patch โมเดลที่เทรนเสร็จแล้ว):** ห้ามแก้ `tokenizer.json` เพื่อเติม `\p{M}` ลงใน Checkpoint ที่เทรนจบแล้วโดยไม่เทรนใหม่ เพราะการปลดล็อกคำเต็มคำจะสั่งให้โมเดลเรียกใช้ ID `123828` (`"ที่"`), `124027` (`"เป็น"`), และ `124033` (`"ไม่"`) ซึ่งนอนตายอยู่ในกลุ่ม Dead Sink (`cos >= 0.985`) และไม่เคยผ่านการฝึกฝนจริง

วางมาตรการควบคุมเป็น 2 ด่านชัดเจน:

1. **ด่านก่อนเทรน (`cs-weight-forensics script-xray`, Open-Core `Apache-2.0`):** สแกน `tokenizer.json` ก่อนเริ่มเทรนเพื่อสกัดปัญหา `\p{M}` และเศษ UTF-8 ก่อนเสียค่า GPU
2. **ด่านหลังเทรน (`WeightSeal Enterprise` + `moe-audit`):** พิสูจน์แล้วบนชุดโมเดล SafeTensors **8 รุ่น (`24.42B` พารามิเตอร์, `48.85 GB`, Peak RSS `43.50–299.67 MiB`)**:
   - **ตรวจความปลอดภัยก่อนนำเข้า (`audit-safety`):** ตรวจพบ row-norm outlier สูงสุด `111.94x` ใน `Qwen2.5-3B` และ `52.00x` ใน `OLMoE-1B-7B` โดยปลอด Pickle/NaN
   - **`WeightSeal Tier A1` (`OLMo-2-0425-1B`, `2.97 GB`):** คัดแยก `29` แถวต้องสงสัย ล้างแถวตาย **`18`** แถวด้วย `ChaCha20` รักษา **`11`** แถวคลุมเครือไว้ในกลุ่ม Active ยืนยัน **`0.0` active logit diff**, **`KL = 3.235e-12`**, และ **`10,000 bps` top-1 agreement** พร้อมใบรับรอง Hybrid **`Ed25519 + ML-DSA-65`** (`FIPS 204`)
   - **จัดชั้น VRAM MoE (`moe-audit`, `OLMoE-1B-7B-0924`):** แบ่งผู้เชี่ยวชาญ `1,024` ตัว (`12.88 GB`) เป็น `46` ตัวร้อนบน HBM (`578.81 MB`) และ `978` ตัวอุ่นบน Host RAM **ลด VRAM ลง `95.50%` (`9,550 bps`)** ที่ RAM `299.67 MiB`

สำหรับการใช้งานแบบ Air-Gapped Enclave หรือโครงการนำร่อง Scoped Co-PoC (`2–4` สัปดาห์ภายใต้โครงสร้าง `NoHuman Lab` `1 · 6 · 1`) ติดต่อ `hello@nohumanlab.com` (แจ้งช่องโหว่ความปลอดภัย: `security@nohumanlab.com`)

---

## 6. คำสั่งทำซ้ำและค่า Hash รุ่น `v0.1.0`

รันตรวจสอบซ้ำได้เองบน CPU ด้วยงบ `$0.00` จากโค้ดเปิด `https://github.com/nohumanlab/cs-weight-forensics` (`commit 49e8ef778ec6d72aa8c58e065d30a978d725cab5`):

```bash
# ตรวจสอบ tokenizer.json ครบ 11 ชุดอักษร Unicode พร้อมจำลองผลกระทบ --simulate-pm-fix
cs-weight-forensics --json script-xray /path/to/tokenizer.json \
  --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"

# สร้างกราฟ SVG ด้วย Pure Rust จาก raw-cross-script-results.json
cargo run --offline -p cs-wf-ctscan --example render_paper_figures -- \
  --input paper/raw-cross-script-results.json --out-dir paper/figures
```

| ไฟล์เผยแพร่รุ่น `v0.1.0` | SHA-256 Digest | รายละเอียด |
|---|---|---|
| `cs-weight-forensics-community-v0.1.0.tar` | `dce12b3961387429c45252f7409c5b8fa3fdc79cdce9f7c00e9ac9705a3172c0` | ซอร์สเปิด Apache-2.0 (`40/40` เทสต์ผ่าน, `0` leaks) |
| `arxiv-submission-v0.1.0.tar` | `0b3e3c329fc195d7ec69bcf080f747427a5d4fbafcbcaa288ba4c575653b7697` | ต้นฉบับ LaTeX 2 คอลัมน์แบบ Pure-ASCII |
| `The_pM_Blind_Spot_CS_WeightForensics_2026.pdf` | `7bbb67ac448cb7bf764a8ddd501092c750b49b3defdaefd68605791180e39cb5` | เอกสาร Preprint คอมไพล์จาก Typst (`283,178` ไบต์) |

---

## 7. รายการอ้างอิง HuggingFace ที่ตรึงเวอร์ชันทั้ง 14 รุ่น

| Slug | คลัง HuggingFace | Commit SHA-1 | `tokenizer.json` SHA-256 (16-hex) | กฎ Merges |
|---|---|---|---|---:|
| `qwen2.5-3b-instruct` | `Qwen/Qwen2.5-3B-Instruct` | `aa8e72537993` | `c0382117ea329cdf` | 151,387 |
| `qwen3-4b` | `Qwen/Qwen3-4B` | `1cfa9a720891` | `aeb13307a71acd8f` | 151,387 |
| `seallms-v3-1.5b-chat` | `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `560ccd5b2939` | `250cd9ded45fd75c` | 151,387 |
| `deepseek-r1-distill-qwen-1.5b` | `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `ad9f0ae0864d` | `88145e3c3249adc2` | 151,387 |
| `llama-3.1-8b-unsloth` | `unsloth/Meta-Llama-3.1-8B-Instruct` | `a2856192dd7c` | `6b9e4e7fb171f92f` | 280,147 |
| `olmo-2-0425-1b-instruct` | `allenai/OLMo-2-0425-1B-Instruct` | `48d788eca847` | `73fd5254624f39a8` | 100,000 |
| `gpt2` | `openai-community/gpt2` | `607a30d783df` | `8414cab924d8b9b3` | 50,000 |
| `olmoe-1b-7b` | `allenai/OLMoE-1B-7B-0924-Instruct` | `7f1c97f440f0` | `b1fb1517c84c6d51` | 50,009 |
| `smollm2-1.7b-instruct` | `HuggingFaceTB/SmolLM2-1.7B-Instruct` | `31b70e2e869a` | `9ca9acddb6525a19` | 48,900 |
| `gpt-oss-20b` | `openai/gpt-oss-20b` | `6cee5e81ee83` | `0614fe83cadab421` | 446,189 |
| `mistral-nemo-instruct-2407` | `mistralai/Mistral-Nemo-Instruct-2407` | `04d8a90549d2` | `e11c71726323d33d` | 269,443 |
| `deepseek-v3` | `deepseek-ai/DeepSeek-V3` | `e815299b0bcb` | `621ac2e32d0dba65` | 127,741 |
| `typhoon2.1-gemma3-4b` | `scb10x/typhoon2.1-gemma3-4b` | `449413dcc824` | `a872e3bb510a751b` | 514,906 |
| `mistral-7b-v0.3` | `mistralai/Mistral-7B-v0.3` | `caa1feb0e54d` | `e553af6fff7d7ad7` | 58,980 |

---

*วิจัยและพัฒนาโดย **NoHuman Lab** (`1 · 6 · 1` Architecture — กรุงเทพฯ, ประเทศไทย) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · `hello@nohumanlab.com` · ดู [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)*

## วิธีอ้างอิงเอกสารวิจัย (NHL-TR-2026-05)

```bibtex
@techreport{nohumanlab2026pm_blind_spot_th,
  author      = {{NoHuman Lab}},
  title       = {{ช่องโหว่ \textbackslash{}p\{M\} Blind Spot: เหตุใดคลาส Unicode ที่หายไปเพียงตัวเดียวจึงฆ่าคำไทย 61\% ในโมเดล LLM}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-05},
  year        = {2026},
  month       = dec,
  language    = {th},
  url         = {https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/}
}
```
