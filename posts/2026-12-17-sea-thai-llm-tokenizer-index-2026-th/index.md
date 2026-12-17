<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/ | Language: th | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/ (en) · https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/ (zh-Hans)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# ดัชนีสุขภาพโทเคนไนเซอร์ Open-LLM ภาษาไทยและอาเซียน ปี 2026

**โดย NoHuman Lab** · 17 ธันวาคม 2026 · [nohumanlab.com](https://nohumanlab.com/th/) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [Read in English (EN)](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/) · [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)

*ต่อยอดจากกลไกระดับโมเดลเดี่ยวใน [แฟ้ม #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/) และกรณีศึกษา Typhoon 2.1 ใน [แฟ้ม #2026-07](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/) รายงานนี้สรุปผลตรวจสุขภาพโทเคนไนเซอร์แบบออฟไลน์ (`$0.00` GPU, ดาวน์โหลดไฟล์น้ำหนัก `0` ไบต์) ครอบคลุม **40 คลังโมเดล Open-LLM บน Hugging Face ที่ตรึง Commit SHA จริง** (`19` โมเดลไทย, `15` โมเดลภูมิภาคเอเชียตะวันออกเฉียงใต้, `6` โมเดลฐานสากล) พร้อมรายงาน **4 คลังที่ข้ามอย่างตรงไปตรงมา** ด้วยเอนจิน Pure Rust [`cs-weight-forensics script-xray`](https://github.com/nohumanlab/cs-weight-forensics) (`#![forbid(unsafe_code)]`) ผลตรวจพบความต่างชัดเจน: มีเพียง **6 โมเดลที่เข้าถึงคำไทยได้ครบ 100.00%** ขณะที่ **20 โมเดลไทยและอาเซียนในกลุ่ม `151K` Qwen** ปิดตายคำไทยถึง **`1,579 / 2,571` (`61.42%`)** และ **5 โมเดลรุ่นใหม่ขนาด `248K`** ทิ้งคำไทยค้างตายเพิ่มเป็น **`3,692 / 5,741` (`64.31%`)** พร้อมผลกระทบข้ามชุดอักษรเมียนมาและเขมร*

> **คำเตือนความปลอดภัย (`UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS`):** ห้าม Hot-Patch เพิ่ม `\p{M}` เข้าไปใน `pre_tokenizer.Split` ของเช็กพอยต์ที่เทรนเสร็จแล้วโดยไม่เทรนซ้ำ เพราะจะเปิดทางให้การรันจริงวิ่งตรงเข้าสู่แถว Embedding ที่ไม่เคยถูกอัปเดต (`cos >= 0.985`) ผมจึงแนะนำให้วาง `script-xray` เป็นด่านตรวจ **ก่อนเริ่ม Pre-Training** เท่านั้น ส่วนโมเดลที่ปล่อยใช้งานแล้วควรล้างแถวตายแทนการแก้ `tokenizer.json` ดื้อๆ ครับ

---

## 1. ภาพรวมผลตรวจและขอบเขต (`40` โมเดล + `4` รายการที่ข้าม)

ค่าตัวเลขทั้งหมดมาจากการรันบน CPU แบบออฟไลน์ `100%` (`$0.00` GPU, ไม่โหลด `.safetensors`/`.bin`/`.pt`/`.gguf`/`.onnx`) จากไฟล์ `tokenizer.json` ที่ตรึง Commit SHA ไว้ผ่านคำสั่ง `cs-weight-forensics --threads 4 --json script-xray <tokenizer.json> --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"`:

1. **6 โมเดลไทยและอาเซียนที่เข้าถึงคำไทยได้ 100.00% (`0` โทเคนไทยที่เข้าถึงไม่ได้):**
   - `typhoon-ai/typhoon2.1-gemma3-4b` (เดิมคือ `scb10x/typhoon2.1-gemma3-4b`, `sentencepiece_metaspace`): เข้าถึงคำไทยครบ **`2,177 / 2,177`** (`0` unreachable ข้ามไทย ลาว เขมร เมียนมา เวียดนาม อารบิก เทวนาครี เบงกาลี ทมิฬ และ CJK; อัตราตัดประโยคไทย `15` โทเคน)
   - `aisingapore/Gemma-SEA-LION-v4-27B-IT` (`sentencepiece_metaspace`): **`2,177 / 2,177`** (`0` unreachable ข้ามทั้ง 10 ชุดอักษรที่ไม่ใช่ละติน/CJK; `15` โทเคน)
   - `aisingapore/Gemma-SEA-LION-v5-E2B` (`sentencepiece_metaspace`): **`2,177 / 2,177`** (`0` unreachable ข้ามไทย ลาว เขมร เมียนมา เวียดนาม อารบิก และเทวนาครี; `15` โทเคน)
   - `aisingapore/Nemotron-SEA-LION-v5-E4B` (`sentencepiece_metaspace`): **`2,177 / 2,177`** (`0` unreachable ข้ามไทย ลาว เขมร เมียนมา เวียดนาม อารบิก และเทวนาครี; `15` โทเคน)
   - `aisingapore/Gemma-SEA-LION-v3-9B-IT` (`sentencepiece_metaspace`): **`1,287 / 1,287`** (`0` unreachable ครบทั้ง 11 ชุดอักษรที่ตรวจ; `16` โทเคน)
   - `SeaLLMs/SeaLLM-7B-v2.5` (`pm_aware_native: true`, สาย Gemma-256k): **`1,287 / 1,287`** (`0` unreachable ครบทั้ง 11 ชุดอักษรที่ตรวจ; `16` โทเคน)
2. **กลุ่ม `151K` Qwen (`20` โมเดลไทย/SEA + `3` โมเดลฐานสากล):**
   - โมเดลไทยถึง **10 รุ่น** ใช้ไฟล์ **`tokenizer.json` ตัวเดียวกับ `Qwen/Qwen3-4B` แบบเหมือนกันทุกไบต์ (`aeb13307a71acd8f`, `151,669` vocab, `151,387` merges)**: ได้แก่ `typhoon-ai/typhoon2.5-qwen3-4b`, `typhoon-ai/typhoon2.5-qwen3-30b-a3b`, `typhoon-ai/typhoon-translate1.5-4b`, `KBTG-Labs/THaLLE-0.2-ThaiLLM-8B-fa`, `KBTG-Labs/ThaiLLM-8B-Instruct`, `ThaiLLM/ThaiLLM-8B`, `ThaiLLM/ThaiLLM-30B`, `nectec/pathumma-thaillm-8b-think-3.0.0`, `nectec/Pathumma-ThaiLLM-qwen3-8b-it-2.0.0` และ `openthaigpt/openthaigpt-thaillm-8b-instruct-v0.7.2-research-preview`
   - เมื่อรวมกับ `KBTG-Labs/THaLLE-0.1-7B-fa`, `openthaigpt/openthaigpt1.5-7b-instruct`, `openthaigpt/openthaigpt-1.6-72b-instruct`, `openthaigpt/openthaigpt-r1-32b-instruct`, `SeaLLMs/SeaLLMs-v3-7B-Chat`, `SeaLLMs/SeaLLMs-v3-1.5B-Chat`, `sail/Sailor2-1B`, `sail/Sailor2-8B`, `sail/Sailor2-8B-Chat`, `sail/Sailor2-20B` และฐานสากล 3 รุ่น (`Qwen2.5-3B`, `Qwen3-4B`, `DeepSeek-R1-Distill-Qwen-1.5B`) ทั้ง 23 รุ่นทิ้งคำไทยเข้าถึงไม่ได้ **`1,579 / 2,571` (`61.42%`)** (`1,578` ถูกหั่น + `1` UTF-8 ไม่ครบ) การจำลอง `--simulate-pm-fix` กู้คืนได้ **`1,578`** คำ และลดความยาวประโยคไทยจาก **`26 -> 12` โทเคน (`-53.85%`)**
3. **กลุ่ม `248K` (`5` โมเดล) ยิ่งขยายคลังคำยิ่งค้างตายมากขึ้น:**
   - `nectec/Pathumma-llm-text-4.0.0`, `nectec/Pathumma-llm-vision-3.0.0-preview`, `aisingapore/Qwen-SEA-LION-v5-9B`, `aisingapore/Qwen-SEA-LION-v5-27B` และ `aisingapore/Qwen-SEA-LION-v5-397B-A17B-Plus` ขยายคลังคำไทยเป็น `5,741` คำ (`vocab_size` `248,070`–`248,077`) แต่คำไทยถึง **`3,692 / 5,741` (`64.31%`)** ยังคงเข้าถึงไม่ได้ (ใช้งานได้จริงเพียง `2,049` คำ) ร่วมกับเมียนมา **`71 / 147` (`48.30%`)** และเขมร **`16 / 79` (`20.25%`)** การจำลอง `--simulate-pm-fix` กู้คืนได้ **`3,683`** คำ และลดความยาวประโยคไทยจาก **`26 -> 11` โทเคน (`-57.69%`)**

---

## 2. บัญชีตรวจโมเดล Open-LLM ภาษาไทย (`19` รุ่น)

ทั้ง 19 รุ่นจากทีมวิจัยไทยตรึง Commit SHA และ SHA-256 ของ `tokenizer.json` ไว้ครบถ้วนดังตารางด้านล่างครับ:

| คลังโมเดล (Repository) | Pinned Commit (`12-hex`) | `tokenizer.json` (`16-hex`) | ประเภท Pre-Tokenizer | Vocab | ไทยใช้ได้ / รวม | ไทยเข้าถึงไม่ได้ | `pm_fix` กู้คืน | Fertility ไทย (`base->fix`) | ทดสอบ `"ที่"/"เป็น"/"ไม่"` |
| :--- | :--- | :---: | :--- | ---: | :---: | ---: | ---: | :---: | :---: |
| `typhoon-ai/typhoon2.1-gemma3-4b` *(เดิม `scb10x`)* | `449413dcc824` | `a872e3bb510a751b` | `sentencepiece_metaspace` | 262,145 | **2,177 / 2,177** | **0 (0.00%)** | 0 | `15 -> 15` (0.00%) | `1/1/1 -> 1/1/1` |
| `typhoon-ai/typhoon2.5-qwen3-4b` | `ce0a7416fe82` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `typhoon-ai/typhoon2.5-qwen3-30b-a3b` | `8f3c10ed144b` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `typhoon-ai/typhoon-translate1.5-4b` | `c6cc4d395539` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `KBTG-Labs/THaLLE-0.2-ThaiLLM-8B-fa` | `b7ace33a7f09` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `KBTG-Labs/ThaiLLM-8B-Instruct` | `1eda33c1d882` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `KBTG-Labs/THaLLE-0.1-7B-fa` | `b19f85df30c7` | `a12e3ba5d5e0ad17` | `cl100k_blind` | 151,646 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `ThaiLLM/ThaiLLM-8B` | `9eb8c8a111ed` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `ThaiLLM/ThaiLLM-30B` | `a7999e164240` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-llm-text-4.0.0` | `f5c61b71a379` | `06b9509352d2af50` | `cl100k_blind` | 248,077 | 2,049 / 5,741 | 3,692 (64.31%) | 3,683 | `26 -> 11` (-57.69%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-llm-vision-3.0.0-preview` | `6de0132fadad` | `06b9509352d2af50` | `cl100k_blind` | 248,077 | 2,049 / 5,741 | 3,692 (64.31%) | 3,683 | `26 -> 11` (-57.69%) | `2/2/2 -> 1/1/1` |
| `nectec/pathumma-thaillm-8b-think-3.0.0` | `b37ab1d791ad` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-ThaiLLM-qwen3-8b-it-2.0.0` | `73748ec37046` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-vision-3.1.0` | `6984c0c6384e` | `34f566e728995769` | `gpt2_bytelevel_blind` | 72,505 | 1 / 84 | 83 (98.81%) | 0 | `118 -> 118` (0.00%) | `6/8/6 -> 6/8/6` |
| `openthaigpt/openthaigpt1.5-7b-instruct` | `44d757c03171` | `c0382117ea329cdf` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-1.0.0-7b-chat` | `7412d9790820` | `c3be8672a66edeb9` | `other` *(merge-shadowed)* | 41,075 | 1,400 / 8,299 | 6,899 (83.13%) | 0 | `12 -> 12` (0.00%) | `1/1/1 -> 1/1/1` |
| `openthaigpt/openthaigpt-1.6-72b-instruct` | `9dc3e43e8fae` | `9c5ae00e602b8860` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-r1-32b-instruct` | `3e3512936b3c` | `e20ddafc659ba902` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-thaillm-8b-instruct-v0.7.2-research-preview` | `7b346b703b7f` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |

สังเกตได้ว่าโมเดลไทยถึง `10` รุ่นจาก `4` องค์กรต่างใช้ไฟล์ `tokenizer.json` รหัส `aeb13307a71acd8f` จาก `Qwen/Qwen3-4B` เหมือนกันทุกไบต์ ขณะที่ `openthaigpt1.5-7b-instruct` ใช้ `c0382117ea329cdf` ร่วมกับ `Qwen/Qwen2.5-3B-Instruct` และ `THaLLE-0.1-7B-fa` ใช้ `a12e3ba5d5e0ad17` ร่วมกับ `SeaLLMs/SeaLLMs-v3-7B-Chat` โดยมีเพียง `typhoon2.1-gemma3-4b` ที่รอดจากการหั่น `\p{M}` แบบ `100.00%` ครับ

---

## 3. บัญชีโมเดลภูมิภาค SEA (`15` รุ่น) และฐานสากล (`6` รุ่น)

เมื่อเทียบ `15` โมเดลระดับภูมิภาคอาเซียนกับ `6` โมเดลฐานสากล จะเห็นชัดว่าสถาปัตยกรรม Pre-Tokenizer เป็นตัวชี้ขาดการรอดชีวิตของคลังคำศัพท์แม้ภายในห้องปฏิบัติการวิจัยเดียวกัน:

| ภูมิภาค & คลังโมเดล | Pinned Commit (`12-hex`) | `tokenizer.json` (`16-hex`) | ประเภท | Vocab | ไทยเข้าถึงไม่ได้ | เมียนมาเข้าถึงไม่ได้ | เขมรเข้าถึงไม่ได้ | Fertility ไทย |
| :--- | :--- | :---: | :--- | ---: | :---: | ---: | ---: | :---: |
| SEA · `aisingapore/Gemma-SEA-LION-v3-9B-IT` | `c519e6d7bdb0` | `3f289bc05132635a` | `sentencepiece_metaspace` | 256,000 | **0 / 1,287 (0.00%)** | **0 / 123** | **0 / 88** | `16 -> 16` |
| SEA · `aisingapore/Gemma-SEA-LION-v4-27B-IT` | `81dcc29c4739` | `4667f2089529e8e7` | `sentencepiece_metaspace` | 262,145 | **0 / 2,177 (0.00%)** | **0 / 507** | **0 / 599** | `15 -> 15` |
| SEA · `aisingapore/Gemma-SEA-LION-v5-E2B` | `ee54ae354344` | `ab26b2add729e6f6` | `sentencepiece_metaspace` | 262,144 | **0 / 2,177 (0.00%)** | **0 / 507** | **0 / 599** | `15 -> 15` |
| SEA · `aisingapore/Nemotron-SEA-LION-v5-E4B` | `2a0c16a59892` | `91d9cf86906f78e1` | `sentencepiece_metaspace` | 262,144 | **0 / 2,177 (0.00%)** | **0 / 507** | **0 / 599** | `15 -> 15` |
| SEA · `aisingapore/Nemotron-SEA-LION-v4.8-30B-A3B` | `a2390696bfde` | `623c34567aebb185` | `o200k_pm_aware` | 131,072 | 4 / 567 (0.71%) | 107 / 234 | 0 / 0 | `25 -> 25` |
| SEA · `aisingapore/Qwen-SEA-LION-v5-9B` | `f34956579aca` | `5f9e4d4901a92b99` | `cl100k_blind` | 248,070 | 3,692 / 5,741 (64.31%) | 71 / 147 | 16 / 79 | `26 -> 11` (-57.69%) |
| SEA · `aisingapore/Qwen-SEA-LION-v5-27B` | `47cf8c8f3a40` | `0997f410c57a1f4e` | `cl100k_blind` | 248,077 | 3,692 / 5,741 (64.31%) | 71 / 147 | 16 / 79 | `26 -> 11` (-57.69%) |
| SEA · `aisingapore/Qwen-SEA-LION-v5-397B-A17B-Plus` | `611a0cbea98d` | `5f9e4d4901a92b99` | `cl100k_blind` | 248,070 | 3,692 / 5,741 (64.31%) | 71 / 147 | 16 / 79 | `26 -> 11` (-57.69%) |
| SEA · `SeaLLMs/SeaLLM-7B-v2.5` | `a961daf713dc` | `d0d908b4f9326e09` | `other` (`pm_aware`) | 256,000 | **0 / 1,287 (0.00%)** | **0 / 123** | **0 / 88** | `16 -> 16` |
| SEA · `SeaLLMs/SeaLLMs-v3-7B-Chat` | `a9900348910a` | `a12e3ba5d5e0ad17` | `cl100k_blind` | 151,646 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `560ccd5b2939` | `250cd9ded45fd75c` | `cl100k_blind` | 151,646 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-1B` | `75c2856ffc7e` | `a8506e7111b80c6d` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-8B` | `fb9e3b997bd6` | `22bfef58b74d2fa4` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-8B-Chat` | `577d5b274586` | `82bf42f9364aa867` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-20B` | `e83f558c7e38` | `22bfef58b74d2fa4` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `Qwen/Qwen2.5-3B-Instruct` | `aa8e72537993` | `c0382117ea329cdf` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `Qwen/Qwen3-4B` | `1cfa9a720891` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `ad9f0ae0864d` | `88145e3c3249adc2` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `deepseek-ai/DeepSeek-V3` | `e815299b0bcb` | `621ac2e32d0dba65` | `deepseek_v3_pm_aware` | 128,815 | 20 / 1,267 (1.58%) | 33 / 61 | 3 / 18 | `17 -> 17` |
| GLOBAL · `openai/gpt-oss-20b` | `6cee5e81ee83` | `0614fe83cadab421` | `o200k_pm_aware` | 200,019 | 16 / 1,561 (1.02%) | 0 / 295 | 25 / 348 | `18 -> 18` |
| GLOBAL · `unsloth/Meta-Llama-3.1-8B-Instruct` | `a2856192dd7c` | `6b9e4e7fb171f92f` | `cl100k_blind` | 128,256 | 3 / 1,394 (0.22%) | 0 / 0 | 2 / 3 | `24 -> 24` |

ภายในชุด SEA-LION v5 ของ AI Singapore เองให้ภาพเปรียบเทียบที่ชัดเจนมาก: `Gemma-SEA-LION-v5-E2B` และ `Nemotron-SEA-LION-v5-E4B` รักษา SentencePiece Metaspace ไว้จึงเข้าถึงคำไทย (`0 / 2,177`), เมียนมา (`0 / 507`), และเขมร (`0 / 599`) ได้ครบถ้วน ในขณะที่ `Qwen-SEA-LION-v5-{9B,27B,397B-A17B-Plus}` รับ `cl100k_blind` มาเต็มตัวจนเสียคำไทย `64.31%` (`3,692 / 5,741`), เมียนมา `48.30%` (`71 / 147`), และเขมร `20.25%` (`16 / 79`) ส่วน `Nemotron-SEA-LION-v4.8-30B-A3B` (`o200k_pm_aware`) เสียคำไทยน้อย (`4 / 567` = `0.71%`) แต่ติดปัญหา `IncompleteUtf8` ในภาษาเมียนมาถึง **`107 / 234` (`45.73%`)**

---

## 4. ผลตรวจข้ามชุดอักษร SEA, กรณีพิเศษ และรายการที่ข้ามอย่างตรงไปตรงมา

นอกเหนือจากบั๊ก `\p{M}` แล้ว การตรวจครบทั้ง 40 รุ่นยังพบกรณีพิเศษอีก 2 รูปแบบ รวมถึงคลังโมเดล 4 แห่งที่ไม่สามารถรันด้วยเกณฑ์ `tokenizer.json` ที่รากได้:

1. **`openthaigpt/openthaigpt-1.0.0-7b-chat` (`unreachable_merge_shadowed`):** แม้ `pm_aware_native: true` และ `"ที่"`, `"เป็น"`, `"ไม่"` ใช้คำละ `1` โทเคน (`12` โทเคนบนประโยคมาตรฐาน) แต่โทเคนไทยที่ขยายเพิ่มถึง **`6,899 / 8,299` (`83.13%`)** รวมถึงเมียนมา `15 / 15` และเขมร `6 / 6` ถูกกฎ BPE ลำดับต้นๆ ชิง Merge ไปก่อนจนไม่มีวันถูกเรียกใช้งาน
2. **`nectec/Pathumma-vision-3.1.0` (`IncompleteUtf8` byte collapse):** ใช้ `gpt2_bytelevel_blind` (`72,505` vocab) ทำให้โทเคนไทย **`83 / 84` (`98.81%`)**, เมียนมา **`158 / 158` (`100.00%`)** และเขมร **`110 / 111` (`99.10%`)** เป็นเศษไบต์ไม่สมบูรณ์และตกลงไปตัดระดับไบต์ (`118` โทเคน, `"ที่"/"เป็น"/"ไม่"` ใช้ `6 / 8 / 6` โทเคน)
3. **ผลกระทบลูกโซ่ในกลุ่ม `248K`:** ทั้ง 5 รุ่นที่ใช้ `cl100k_blind` ขนาด `248K` ยังทำให้คำลาว (`2 / 37`), อารบิก (`264 / 8,816`), **เทวนาครี (`677 / 959` = `70.59%`)**, **เบงกาลี (`319 / 531` = `60.08%`)** และ **ทมิฬ (`172 / 268` = `64.18%`)** เข้าถึงไม่ได้พร้อมกัน

| คลังโมเดลที่ข้าม | Pinned Commit (`12-hex`) | สถานะ | โครงสร้างที่ตรวจพบจริง |
| :--- | :--- | :--- | :--- |
| `nectec/Pathumma-llm-text-1.0.0` | `8220e1f3b0ad` | `skipped_no_tokenizer_json` | มีเพียง `vocab.json` + `merges.txt` + `tokenizer_config.json`; ไม่มี `tokenizer.json` |
| `nectec/Pathumma-llm-text-qwen4-35b-a3b-4.1.0` | `7152ee4443b4` | `skipped_no_root_tokenizer_json` | ใช้ `tiktoken.model` + `tokenization_qwen4.py`; มีเฉพาะ `tokenizer-compat/tokenizer.json` |
| `ThaiLLM/ThaiLLM-27B-Prescreen` | `7e97fc3fb579` | `skipped_no_tokenizer_json` | คลัง LoRA Adapter ล้วน (`adapter_config.json` + `adapter_model.safetensors`) |
| `typhoon-ai/khammoon` | `52e6550d3cd4` | `skipped_no_tokenizer_json` | โมเดล Token-Classification ที่มีเฉพาะ `vocab.json`; ไม่มี `tokenizer.json` |

---

## 5. แนวทางแก้ไขก่อน Pre-Training และด่านความปลอดภัย

1. **ใส่ `\p{M}` ใน `pre_tokenizer.Split` ก่อนเริ่ม Pre-Training:** เปลี่ยน `\p{L}+` เป็น `[\p{L}\p{M}]+` (ตามรูปแบบ `o200k_pm_aware` / `deepseek_v3_pm_aware`) เพื่อให้สระบน-ล่าง วรรณยุกต์ และเครื่องหมายผสมเกาะติดกับพยัญชนะฐานก่อนเข้า BPE Merge
2. **คง SentencePiece Metaspace บนฐาน Gemma / Nemotron:** การใช้ SentencePiece Metaspace (`typhoon2.1-gemma3-4b`, `Gemma-SEA-LION-v3/v4/v5`, `Nemotron-SEA-LION-v5-E4B`) ช่วยเลี่ยงบั๊ก Regex Pre-Split ได้ทั้งหมดและรักษาความสามารถเข้าถึงคำไทยครบ `100.00%`
3. **วาง `cs-weight-forensics script-xray` เป็นด่านตรวจ CI ก่อนเทรน:** ดักจับการขาด `\p{M}`, เศษ `IncompleteUtf8` และ `unreachable_merge_shadowed` ตั้งแต่ก่อนจ่ายงบ GPU
4. **ห้าม Hot-Patch `tokenizer.json` บนน้ำหนักที่เทรนแล้ว (`UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS`):** สำหรับโมเดลที่เทรนเสร็จแล้วให้ใช้การล้างแถวตายด้วย WeightSeal Tier A1 หรือเทรน Embedding ใหม่พร้อม Pre-Tokenizer ที่แก้แล้วเท่านั้นครับ

---

## 6. การรันตรวจซ้ำด้วยตนเอง (`$0.00` GPU · ไม่โหลดไฟล์น้ำหนัก)

ทีมวิจัยสามารถตรวจสอบซ้ำแบบออฟไลน์บน CPU ได้ทันทีด้วยซอร์สโค้ด Pure Rust ที่ [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) (`#![forbid(unsafe_code)]`, ไร้ไลบรารีเครือข่าย):

```bash
cs-weight-forensics --threads 4 --json script-xray /path/to/tokenizer.json \
  --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"
```

---

*พัฒนาโดย **NoHuman Lab** (`1 · 6 · 1` Architecture — กรุงเทพฯ, ประเทศไทย) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · `hello@nohumanlab.com` · `security@nohumanlab.com` · อ่าน [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/).*

## วิธีอ้างอิงเอกสารวิจัย (NHL-TR-2026-08)

```bibtex
@techreport{nohumanlab2026sea_tokenizer_index_th,
  author      = {{NoHuman Lab}},
  title       = {{ดัชนีสุขภาพโทเคนไนเซอร์ Open-LLM ภาษาไทยและอาเซียน ปี 2026 (ตรวจ 40 โมเดล, \$0.00 GPU)}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-08},
  year        = {2026},
  month       = dec,
  language    = {th},
  url         = {https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/}
}
```
