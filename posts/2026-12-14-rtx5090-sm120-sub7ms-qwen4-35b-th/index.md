<!-- Canonical: https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/ | Language: th | Updated: 2026-12-16 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/ (en) · https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/ (zh-Hans)
- **Published:** 2026-12-14
- **Updated:** 2026-12-16

# ทะลุต่ำกว่า `7 ms/step` สำหรับ `Qwen4-35B-A3B` บน RTX 5090 ใบเดียว: ผ่าซิลิคอน ความแปรปรวนคลาวด์ และแผนงาน `v17–v19`

**โดย NoHuman Lab** · 14 ธันวาคม 2026 · [nohumanlab.com](https://nohumanlab.com/th/) · [github.com/nohumanlab](https://github.com/nohumanlab) · [Read in English (EN)](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/) · [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)

*การเสิร์ฟโมเดล Hybrid Linear-Attention Mixture-of-Experts ด้วย Speculative Decoding บนการ์ดคอนซูเมอร์ Blackwell ขนาด `32 GiB` เผยให้เห็นคอขวดที่ซ่อนอยู่หลังตัวเลขความเร็วเฉลี่ย เมื่อรัน `Qwen4-35B-A3B-NVFP4` (`30` ชั้น Gated DeltaNet + `10` ชั้น QSA, `256` MoE experts, `248,320` vocabulary พร้อม Per-Layer Embedding offloading) คู่กับตัวร่าง `DFlash2` (`block_size = 8`, `topk = 1`) บน `1× NVIDIA GeForce RTX 5090` (`SM120`) ชุดระบบ `v16.6` กดเวลาเฉลี่ยต่อสเต็ปลงต่ำกว่า `7.0 ms` ในการทดสอบจับคู่บน GPU ตัวเดียวกัน (`9.1798 -> 6.9847 ms/step`, เร็วขึ้น `1.3143×`, ชนะครบ `15/15` prompts บน `Pod #65855015` ด้วยค่าเช่าประมวลผลเพียง `$0.2756`) ทำความเร็วสายงานเขียนโค้ด `agentic_code` แตะ `639.57 tok/s` (สูงสุดรายข้อ `840.46 tok/s`) ลด Peak VRAM ลง `754–926 MiB` และตัดช่องว่างการวางแผนฝั่ง CPU ของ FlashInfer จาก `676 µs` เหลือ `9–15 µs` (`-98.2%`) ยืนยันผลซ้ำครบ 4 เครื่องอิสระ*

---

## 1. บริบทระบบและแรงกดดันของ Speculative Decoding บนการ์ด `32 GiB`

`Qwen4-35B-A3B-NVFP4` เป็นสถาปัตยกรรมลูกผสมระหว่าง State-Space กับ Attention Mixture-of-Experts (`hidden_size = 2048`, `248,320` vocabulary, `40` ชั้นที่จัดเรียงเป็น `10` บล็อกของ `3` ชั้น Gated DeltaNet [GDN] ต่อด้วย `1` ชั้น QSA sparse full-attention) ทุกชั้นใช้การเชื่อมต่อ `4`-stream gated hyper-connections (`HC4`), โครงสร้าง `256`-expert MoE (`top_k = 8`, `I = 512`), และตาราง Per-Layer N-gram Embedding (`PLE`) ส่วนการคาดการณ์ล่วงหน้ารันผ่าน `DFlash2` (`5` ชั้น, `sliding_window_size = 2047`, `block_size = 8`, สายโซ่เชิงเส้น `topk = 1`) บน `SGLang 0.5.24.dev1+gcd1dc28` (`CUDA 13.0`, `PyTorch 2.14.1+cu130`)

การอัดและเร่งความเร็วโมเดลนี้บนการ์ด RTX 5090 `32 GiB` ใบเดียว (`SM120`, `170` SMs, แบนด์วิดท์ GDDR7 สูงสุดตามทฤษฎี `~1,792 GB/s`, `575W`–`600W`) ต้องแก้ข้อจำกัดที่ผูกโยงกัน `3` ด้านพร้อมกัน:

1. **เพดานพื้นที่ VRAM (`<= 32,607 MiB`):** เมื่อรวมน้ำหนัก `NVFP4`, KV cache, บัฟเฟอร์สถานะ Mamba/GDN (`~1.07 GiB`) และ CUDA graph pool แล้ว Stock SGLang ที่เปิด `--ple-offload-embedding` กิน Peak VRAM สูงถึง `29,512–29,616 MiB` การเก็บ `draft_lm_head` และ Dense Projection เป็น `BF16` เต็มขนาดทำให้เหลือพื้นที่แคบมากสำหรับ CUDA graph หลายขนาด (`B in {4, 8}`) หรือบัฟเฟอร์ตรวจรับที่ใหญ่ขึ้น
2. **การขยายตัวของ MoE แบบ Coupon-Collector:** การตรวจรับโทเคนร่าง `B = 8` ตัวในรอบ Target Forward เดียว กระตุ้นจำนวน Expert ที่ไม่ซ้ำกันราว `59` ตัวต่อชั้น MoE (`E = 256`, `top_k = 8`) บนหน่วยความจำ GDDR7 การอ่านน้ำหนัก Expert และ Dense Projection ครองเวลาส่วนใหญ่ต่อสเต็ป และทุกโทเคนที่ถูกปฏิเสธจะสูญเสียแบนด์วิดท์ MoE ทันทีเมื่อค่าเฉลี่ยการยอมรับ (`AL`) ต่ำกว่า `~3`
3. **สัญญาเชิงเส้นของ GDN + PLE (`topk = 1`):** ต่างจาก Transformer ล้วนตรงที่สถานะเวียนเกิด `30` ชั้นของ GDN และจุดดึงข้อมูล `PLE` บังคับเงื่อนไข `spec_info.topk == 1` ใน `SGLang` จึงไม่สามารถนำ Tree Verification แบบหลายกิ่งมาเสียบใช้ตรงๆ ได้โดยไม่เขียนกลไกย้อนสถานะ GDN/PLE ข้ามกิ่งและแบกรับภาระ Coupon-Collector MoE มหาศาล (`~168` unique experts ที่ความกว้าง `W = 32`)

---

## 2. ระเบียบวิธีวัดผลและกับดักความแปรปรวนคล็อกของ Cloud GPU

โหนด RTX 5090 บนตลาดคลาวด์มีความแปรปรวนของความเร็วฐาน (Stock Arm A) กว้างมากแม้การ์ดรุ่นเดียวกัน พิกัดไฟ `575W`–`600W` และไดรเวอร์ตระกูลเดียวกัน ตารางที่ `1` สรุปผลวัด Stock Arm A (`B = 8`, คอนเทนเนอร์และสคริปต์ชุดเดียวกันเป๊ะ) ข้ามโฮสต์คลาวด์อิสระ `5` แห่ง

| โหนด / โปรไฟล์ | Pod ID | สเปก CPU / PCIe Link | ไดรเวอร์ | Stock Arm A Step (ms/step) | Stock Decode (tok/s) | ข้อสังเกต Target Verify / Sub-Op |
|---|---|---|---|---:|---:|---|
| Ireland (Deterministic `qa-parity`) | `#65224371` | `48` vCPU, PCIe Gen4 (`28.23 GB/s`) | `610.57.04` | `13.3013` | `263.72` | `det=True` (`--enable-deterministic-inference`) |
| Minnesota (`speed-crown` MN) | `#65226531` | `32` vCPU, PCIe Gen5 (`56.26 GB/s`) | `610.57.04` | `10.9673` | `314.21` | `target_verify = 6.990 ms` (Arm B) |
| Texas (`v16.5` Probe) | `#65178431` | `38.4` vCPU, PCIe Gen5 (`49.73 GB/s`) | `615.71.09` | `9.8682` | `347.61` | `target_verify = 6.487 ms` (Arm B) |
| Massachusetts (`v16.6` High-Clock MA) | `#65855015` | `Ryzen 7 9800X3D` (`16` vCPU), Gen5 (`51.47 GB/s`) | `610.57.04` | `9.1798` | `325.71` | `target_verify = 6.257 ms` (Arm B) |
| Finland (`v16.3` Reference FI) | `#65126752` | `Ryzen 7 9800X3D`, Gen5 (`51.06 GB/s`) | `595.99.02` | `9.1732` | `337.23` | `target_verify = 6.208 ms` (Arm B) |

เราบังคับใช้การควบคุมความถูกต้อง `3` ชั้น เพื่อป้องกันการสรุปผลผิดเพี้ยนจากความเร็วคล็อกต่างเครื่องหรืออาการคอขวดของ CPU ฝั่งโฮสต์:

1. **โปรโตคอล Paired A/B บน GPU ตัวเดียวกัน:** รันเซิร์ฟเวอร์ Stock (`Arm A`) และรุ่นปรับแต่ง (`Arm B`) ต่อเนื่องบนการ์ดจริงตัวเดียวกัน (บันทึก `gpu_uuid` ยืนยันทุกรอบ) ด้วยชุดโจทย์มาตรฐาน `9` ข้อ (`3` `general_chat`, `3` `math_reasoning`, `3` `agentic_code`, เพดาน `512` โทเคน) ร่วมกับชุดทดสอบ `mt_neg` อีก `6` ข้อ (`3` `multiturn_code`, `3` `negative_high_entropy`)
2. **การตรวจจับอาการโฮสต์หน่วง (`step_wall - layer_profile`):** รอบทดสอบก่อนหน้าบนเครื่องที่ CPU ถูกบีบคล็อก (`machine_id = 141927`) เผยให้เห็นช่องว่าง `step_wall - median_step_total_ms = +1.458 ms/step` (`9.650 - 8.192 ms`) และโหลดน้ำหนักช้าลง `2.7×` จนกลบความเร็วของ GPU แต่บน `Pod #65855015` ค่า `step_wall - median_step_total_ms = 6.9847 - 7.035 = -0.050 ms` ยืนยันว่าปลอดอาการ CPU stall อย่างสมบูรณ์
3. **การผูกใบรับรอง `qa-parity` ด้วยคริปโตกราฟิก:** ผลตัดสิน `speed-crown` ทุกใบถูกผูกแบบ fail-closed เข้ากับใบรับรอง `PASS_STAGE2A_QA_PARITY` ที่มีค่า `bundle_tar_sha256` ตรงกัน (`257442cf91b763ca4abe29af5ff2af26c91230facf5a34423e4c2087f545de3e`) พิสูจน์ว่าโค้ดชุดเดียวกันเป๊ะผ่านดีเทอร์มินิสติก `0.0000%` self-repeat และ `TF-PPL <= +0.15%` ก่อนวัดความเร็ว

---

## 3. สถาปัตยกรรมและ `4` กลไกที่ผ่านการพิสูจน์ (`v16.6` Stack)

### กลไกที่ 1: ตัดท่อวางแผน Draft CPU จาก Sliding-Window (`676 µs -> 9–15 µs`, ลด `-98.2%`)

ใน `v16.3` (`Pod #65126752`) ตัววัดระดับชั้นด้วย CUDA event รายงาน `median_draft_fwd_ms = 1.258 ms` ทั้งที่ CUPTI จับเวลาทำงานจริงบน GPU ได้เพียง `0.582 ms` เผยให้เห็นช่องว่างฝั่งโฮสต์ถึง `0.676 ms` (`676 µs`) ทุกสเต็ป เมื่อแกะรอยตอนเริ่มระบบของ `DFlash2DraftModel` บน `SGLang 0.5.24.dev1` พบสาเหตุต้นตอคือ `DFlash2` กำหนด `sliding_window_size = 2047` (`eff_wl = 2047`, `WrapperDispatch.SLIDING_WINDOW`) ทำให้ไม่ผ่านเกณฑ์ `fast_prefill_plan` ของ FlashInfer และร่วงกลับไปเรียก `BatchPrefillWithPagedKVCacheWrapper.plan()` บน CPU ใหม่ก่อนยิงกราฟ Draft ทุกรอบ

การพยายามบังคับใช้ `MetadataGlueGraph` (`v16.4`–`v16.5`) ชนด่านป้องกันแบบ fail-closed เนื่องจาก `SGLang 0.5.24` ไม่มีบัฟเฟอร์คงที่สำหรับ sliding window (`sliding_window_static_buffers_missing`) แต่การส่งแฟล็ก `--speculative-draft-attention-backend triton` (`--enable-draft-triton-attn`) แยกเส้นทางเฉพาะตัวร่าง `5` ชั้นไปใช้ `TritonAttnBackend` (`_fwd_kernel` / `_fwd_kernel_unified`) โดยคงตัว Target ไว้บน `FlashInfer` วิธีนี้ไม่ต้องพึ่ง glue graph (`draft_prep = 0.010 ms` บน MA), ลดช่องว่าง `draft_fwd - draft_subop` จาก `676 µs` เหลือ `9–15 µs` (`12 µs` บน `Pod #65855015`), หั่น `post_verify_and_draft` ลง `-51.6%` (`1.591 -> 0.770 ms`), และถอดบัฟเฟอร์ชั่วคราวของ FlashInfer ฝั่ง Draft ออก (`ประหยัดเพิ่ม -420 MiB` เทียบ `v16.3`)

### กลไกที่ 2: คัดย่อคำศัพท์ฝั่ง Draft แบบไดนามิก (`248K -> 64K`) + Dual-FP8 Draft/Target

ตัวคัดเลือกของ `DFlash2` ต้องอ่าน `lm_head` ขนาด `248,320` คำ และรัน `flashinfer.top_k(deterministic=True)` (`_radix_topk`) เต็มคลังศัพท์ทุกสเต็ป ชุด `v16.6` คง `target_lm_head` (`248K` `BF16`) ไว้ครบไม่แตะต้อง (`target_lm_head_mutated = false`) และบีบอัดเฉพาะ `draft_lm_head` ลงบัฟเฟอร์ FP8 ขนาด `136.0 MiB` (`base_size = 65,536`, `capacity = 69,632`, `active_len = 65,537`) พร้อมเติมคำศัพท์เฉพาะจากพรอมพ์และคำนอกคลังระหว่างดีโคดอัตโนมัติ (`20`–`34` appends, `0` dropped, `mean_refresh_us = 104.46 µs` บน MA) เมื่อผสานกับ `ONLINE-FP8` (`marlin_w8a16`, `gs = 32`) บน `122` ชั้น Target (`-1,237.5 MiB`) และ `16` ชั้น Draft (`-206.2 MiB`) ร่วมกับ `DRAFT-QKV-FP8` ครบทั้ง `5` ชั้น Draft (`-23.4 MiB`, `fused_kv_preserved = 1`) จึงลด Peak VRAM รวมลง `-754.0 MiB` ใน `speed-crown` (`-926.0 MiB` ใน `qa-parity`) เหลือพื้นที่งบประมาณว่าง `1,873.4 MiB` (`3,373.4 MiB` Raw Free ใต้เพดาน `32,141.4 MiB`)

### กลไกที่ 3: MoE-Aware `Adaptive-B` (`B in {4, 8}`, `topk = 1`) และ Suffix Replay Probe

เพื่อลดความสูญเปล่าของ Coupon-Collector MoE ช่วงที่โมเดลไม่มั่นใจโดยไม่ละเมิดสัญญา `topk = 1` ของ `Qwen4` ตัวควบคุมฮิสเทอริซิสแบบ EMA ที่ไร้การซิงก์ข้าม CPU (`shrink_al = 1.95`, `expand_al = 2.25`, `min_dwell_steps = 3`) จะสลับระหว่าง CUDA graph ขนาด `B = 4` และ `B = 8` บน `Pod #65855015` ตัวควบคุมรัน `141` สเต็ป (`27.5%`) ที่ `B = 4` และ `371` สเต็ป (`72.5%`) ที่ `B = 8` จากทั้งหมด `512` สเต็ปที่เก็บโปรไฟล์ (`38` ครั้งการสลับ, `0` overlap fallback, `0` telemetry anomalies)

ขณะเดียวกัน ตัวตรวจ Suffix Replay จากเอาต์พุตจริง `15` ข้อ (`gamma = 7`, `min_ngram = 8`, `min_skip_len = 6`) รันสะอาดบนทั้งสามพอดของ `v16.6` (`PASS_NEGATIVE_CEILINGS`) ทำอัตราตีโดน `22.13%` (`AL = 7.259`) บนหมวด `multiturn_code` เครื่อง MA (`23.73%`, `AL = 7.679` บน MN) โดยคุมกลุ่ม `negative_high_entropy` ให้อยู่ที่ `0.69%` hit / `0.00%` false hit บน MA (`0.00%` / `0.00%` บน MN) จุดสำคัญคือ `live_draft_skips` ยังเป็น `0` ใน `v16.6` (`suffix_live=0` โดยค่าเริ่มต้น) เพราะจุดเชื่อมต่อ overlap-drain ของ scheduler ใน `SGLang 0.5.24` เปลี่ยนแปลงไป จึงเก็บโอกาสข้ามขั้นตอน Draft สดนี้ไว้เปิดเก็บใน `v17`

### กลไกที่ 4: เคอร์เนล `HC4`, `GDN-RMSNorm`, Async Fork-Join และ Rollback `< 10s`

ฝั่ง Target Verify ใช้ `HC4-MIX` (`mode = b2_tma_2k`, `trigger_layer = 36`, `pdl = 1`), `HC4` combine-norm (`H = 2048`, `BF16`), เคอร์เนล CUDA `GDN-RMSNorm` (`pdl = 1`), `tiny_gemm_ba` (`in_proj_ba`, `m = 8`), และ `ASYNC-DFLASH2` (`trigger_layer = 36`, `join_layer = 39`, ลด `draft_aux_append` เหลือ `0.009 ms`) ทั้งระบบแยกตัวร่าง Triton ควบคุมด้วยตัวแปรเดียวที่ย้อนกลับใน `< 10 วินาที` (`SGLANG_HYPERION_V160_DRAFT_TRITON_ATTN=0`) เพื่อคืนเส้นทาง FlashInfer ของ `v16.3` ทันทีโดยไม่แตะต้องไฟล์น้ำหนัก

---

## 4. ผลการวัดเชิงประจักษ์และการพิสูจน์บนซิลิคอน

### 4.1 ตารางเปรียบเทียบข้ามรอบบน RTX 5090

| รอบทดสอบ (โหนด / โปรไฟล์) | คำตัดสิน | Step Wall A -> B (ms) | อัตราเร่ง Step | Decode A -> B (tok/s) | อัตราเร่ง Decode | Peak VRAM Delta | TF-PPL Delta | Draft Post / ช่องว่าง CPU |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `v16.3` `qa-parity` (CA `#65124017`) | `PASS_STAGE2A_QA_PARITY` | `13.300 -> 9.158` | `1.4523×` | `263.75 -> 406.45` | `1.5410×` | `-902.0 MiB` | `-0.0518%` (`0.000%` rep) | `1.421 ms` / `418 µs` |
| `v16.3` `speed-crown` (FI `#65126752`) | `PASS_STAGE2A_SPEED_CROWN` | `9.173 -> 7.808` | `1.1748×` | `337.23 -> 466.03` | `1.3819×` | `-334.0 MiB` | `-0.0840%` | `1.591 ms` / `676 µs` |
| `v16.5` Probe (TX `#65178431`) | `FAIL_INCOMPLETE_ARM` | `9.868 -> 7.343` | `1.3439×` | `347.61 -> 493.54` | `1.4198×` | `-754.0 MiB` | `-0.3560%` | `0.795 ms` / `15 µs` |
| `v16.6` `qa-parity` (IE `#65224371`) | `PASS_STAGE2A_QA_PARITY` | `13.301 -> 8.496` | `1.5656×` | `263.72 -> 413.71` | `1.5688×` | `-926.0 MiB` | `-0.0518%` (`0.000%` rep) | `0.902 ms` / `13 µs` |
| `v16.6` `speed-crown` (MN `#65226531`) | `PASS_STAGE2A_SPEED_CROWN` | `10.967 -> 7.952` | `1.3792×` | `314.21 -> 452.72` | `1.4408×` | `-754.0 MiB` | `-0.7015%` | `0.878 ms` / `9 µs` |
| **`v16.6` High-Clock (MA `#65855015`)** | **`PASS_STAGE2A_SPEED_CROWN`** | **`9.180 -> 6.985`** | **`1.3143×`** | **`325.71 -> 463.53`** | **`1.4232×`** | **`-754.0 MiB`** | **`+0.0622%`** | **`0.770 ms` / `12 µs`** |

หมายเหตุ: รอบ `v16.5` (`Pod #65178431`) เป็นโพรบเดี่ยวที่ระบบตัดตกแบบ fail-closed เฉพาะ witness `v160_draft_triton_glue_fallback_detected` ก่อนแยกแฟล็ก `--enable-draft-triton-attn` ใน `v16.6` สำหรับ `Pod #65855015` (ค่าเช่าประมวลผล `$0.2756`) ความเร็วรายหมวดวัดได้ `639.57 tok/s` (`agentic_code`, `code_01 = 678.62 tok/s`), `633.04 tok/s` (`multiturn_code`, `+17.43%`), `480.87 tok/s` (`math_reasoning`), `340.17 tok/s` (`general_chat`), E2E `439.41 tok/s` (`1.4187×`), และสูงสุดรายข้อ `840.46 tok/s` (`neg_ent_03`; เวลาต่อสเต็ปต่ำสุด `6.378 ms/step` บน `neg_ent_02`)

### 4.2 ข้อพิสูจน์ Hardware Speedup เทียบกับความผันผวนของค่า `AL`

ภายใต้การสุ่มแบบไม่กำหนดตายตัว (`T = 1.0`, `top_k = 20`, `top_p = 0.95`) พรอมพ์แต่ละข้ออาจแกว่งในความยาวคำตอบและค่า `AL` หลักฐาน `3` ชุดบน `Pod #65855015` แยกแยะอัตราเร่งจากซิลิคอนจริงออกจากดวงของค่า `AL` ได้ชัดเจน:

1. **ชนะเวลาต่อสเต็ป `100%` ครบ `15/15` ข้อ:** ทุกโจทย์ทั้ง `9` ข้อมาตรฐาน + `6` ข้อ `mt_neg` ทำงานต่อสเต็ปเร็วขึ้นหมด (`1.252×` ถึง `1.423×`) และชนะด้านความเร็วเดโคด `14/15` ข้อ (เฉพาะ `math_02` ที่เดโคดลดลง `-0.39%` เพราะค่าสุ่ม `AL` หล่นจาก `3.631 -> 2.753` แม้เวลาต่อสเต็ปจะเร็วขึ้น `9.269 -> 7.054 ms/step`) เมื่อรวมชุดจับคู่ MN + IE (`30` ข้อ) และ MA (`15` ข้อ) อัตราชนะต่อสเต็ปอยู่ที่ `45/45` (`100%`)
2. **ความคงตัวในกลุ่มต้านการเดา (`negative_high_entropy`):** ในโจทย์เอนโทรปีสูงที่ออกแบบมาให้เดาโทเคนยาก ค่า `AL` บน MA แทบไม่ขยับ (`2.6667 -> 2.6528`) แต่ความเร็วเดโคดพุ่งถึง **`+35.51%`** (`291.47 -> 394.96 tok/s`, `9.1312 -> 6.7036 ms/step`; และ `+32.49%` บน MN)
3. **คู่ทดสอบที่ `AL` เท่ากันเป๊ะทุกทศนิยม:** โจทย์สามข้อมีค่า `AL` ระหว่าง Arm A และ Arm B ตรงกันพอดีบน `Pod #65855015`: `chat_01` (`AL 2.768 == 2.768`, `299.29 -> 387.24 tok/s`, **`+29.39%`**), `math_03` (`AL 4.785 == 4.785`, `517.47 -> 657.57 tok/s`, **`+27.07%`**), และ `neg_ent_02` (`AL 1.835 == 1.835`, `201.80 -> 287.18 tok/s`, **`+42.31%`**, `9.076 -> 6.378 ms/step`)

### 4.3 การผ่าตัดโปรไฟล์ระดับเคอร์เนล CUPTI (`Pod #65855015`)

การเก็บข้อมูลกิจกรรม CUDA ผ่าน CUPTI ในช่วง warmup replay `3` สเต็ป (`block_size = 8`) บันทึกเวลารวมการทำงานพร้อมกันของเคอร์เนลฝั่ง Target Verify ได้ `8.017 ms/step` (เวลาผนัง `target_verify = 6.257 ms/step`) และ `draft_fwd` อยู่ที่ `0.649 ms/step`

| กลุ่มเคอร์เนล Verify (`8.017 ms/step` Device Sum) | Device ms/step | สัดส่วน | Calls/step | เคอร์เนลหลักและคอขวด Roofline |
|---|---:|---:|---:|---|
| `dense_proj_gemm` | `2.6663` | `33.26%` | `255.0` | Marlin W8A16 (`1.3611 ms`, `123` calls) + `cutlass_80 BF16 lm_head` เดี่ยว (`0.6187 ms`, `7.72%`, `1` call) + `cutlass_80` BF16 GEMMs (`0.3210 ms`, `51` calls) + `tiny_simt` (`0.2463 ms`, `30` calls) + `splitKreduce` (`0.1192 ms`, `50` calls) |
| `moe_nvfp4` | `1.9399` | `24.20%` | `200.0` | Marlin MoE GEMM1 (`1.0628 ms`, `40` calls) + Marlin MoE GEMM2 (`0.6219 ms`, `40` calls) + `_moe_align_small_numel` (`0.1463 ms`, `40` calls) |
| `hc4_norm_residual` | `1.7612` | `21.97%` | `288.0` | `hc4_mix_b2_up_tma` (`0.4981 ms`, `81` calls) + `hc4_mix_b2_down_tma` (`0.4408 ms`, `81` calls) + `gdn_rmsnorm_gated` (`0.5066 ms`, `30` calls) + `hc4_combine_norm_2048` (`0.2687 ms`, `79` calls) |
| `other_cuda` | `0.8238` | `10.28%` | `329.0` | Elementwise activations (`act_and_mul`), `_gemv_kernel` (`0.1166 ms`, `40` calls), `_compact_kv` (`0.1089 ms`, `10` calls) |
| `linear_attn_gdn` | `0.6244` | `7.79%` | `60.0` | `fused_sigmoid_gating_delta_rule_update_kernel` (`0.5398 ms`, `30` calls) + `conv1d` updates |
| `full_attn_qsa` | `0.1014` | `1.26%` | `51.0` | `10` ชั้น sparse full-attention (`FlashInfer`) |
| `copy_and_memset` + `lm_head_and_sampling` + `ple_embed` | `0.0999` | `1.25%` | `86.0` | Copies (`0.0759 ms`), sampling (`0.0157 ms`), `ple_embed` (`0.0083 ms`, `2` calls) |

ส่วนใน `draft_subop_profile` (`0.649 ms/step` ครอบคลุม `44` เคอร์เนลเฉพาะตัว): `draft_mlp_or_fc` กินเวลา `0.3832 ms` (`59.08%`, `Marlin` `0.2404 ms` + `nvjet_sm120` `0.0922 ms` shortlist GEMM), `other_draft` `0.1421 ms` (`21.91%`, รวม Triton `_fwd_kernel` `0.1079 ms`), `copy_and_memset` `0.0462 ms` (`7.12%`), `draft_attn_qkv_o` `0.0312 ms` (`4.81%`), `draft_grouped_conv` `0.0240 ms` (`3.71%`), `radix_topk` `0.0182 ms` (`2.80%`), และ `selector_lattice_walk` `0.0037 ms` (`0.57%`)

### 4.4 หมายเหตุความซื่อสัตย์แบบไม่คาดคะเนค่า

> แทนที่จะคูณปรับสัดส่วน `463.53 × (3.647 / 3.245)` เพื่อเคลมตัวเลขสมมติ `~521 tok/s` เรารายงานค่าที่วัดได้จริง `463.53 tok/s` ตรงๆ และประเมินความก้าวหน้าเชิงสถาปัตยกรรมจากค่า `ms/step` ที่ไม่ขึ้นกับความน่าจะเป็น (`6.9847 ms`), ความเร็วดีเทอร์มินิสติก `qa-parity` (`413.71` vs `406.45 tok/s`), และกลุ่มโจทย์ที่ `AL` คงที่

บน `Pod #65855015` ค่า `decode_only_tps` รวม `9` ข้ออยู่ที่ `463.53 tok/s` (`AL = 3.2445`) ต่ำกว่า `v16.3` ที่ `466.03 tok/s` (`Pod #65126752`, `AL = 3.6470`) อยู่ `-2.50 tok/s` แม้ `v16.6` จะหั่นเวลาผนังต่อสเต็ปลงถึง `-0.8235 ms/step` (`6.9847` vs `7.8082 ms`, `-10.55%`) เพราะ `tok/s` แปรผันตรงกับ `AL / (ms_per_step / 1000)` การที่ค่าสุ่ม `AL` รอบนี้ต่ำลง `-11.0%` จึงหักล้างกับการลดเวลาต่อสเต็ป `-10.55%` ในตัวเลขเฉลี่ยรวม

---

## 5. ผลเชิงลบ บทเรียนข้ามสถาปัตยกรรม `H200` และ PR ต้นน้ำที่เปิดอยู่

วินัยทางวิศวกรรมบังคับให้เราบันทึกผลล้มเหลวด้วยความละเอียดเท่ากับความสำเร็จ:

1. **ดีเทอร์มินิสติกแบบ Bit-Exact บน `H200 SXM` (`SM90a`) เทียบเพดานเวลาแฝง (`Pod #64452816` & `#64608277`):** หลังแก้ guard ชนิดข้อมูลของ workspace และเคอร์เนล `HC4` combine-norm ระบบทำผลลัพธ์ตรงระดับบิต `9/9` (`4,304 / 4,304` โทเคน, `21,520 / 21,520` top-5 FP64 logprobs ที่ `TVD = 0.0`, `TF-PPL 7.617049 == 7.617049`) และในโหมดความเร็ว `B = 8` (`return_logprob = False`, `Pod #64608277`) `H200` แตะ `6.8693 ms/step` (`1.0349×` เทียบ Stock `7.1090 ms`, `443.36 tok/s` E2E, `463.82 tok/s` Decode, ชนะ `9/9` สเต็ป) แต่ CUPTI เผยว่าบน `H200 SM90a` เคอร์เนล Stock `HC4` Triton `_hc_mix_persistent_kernel` (`0.9045 ms`, `14.26%`) ใช้ `132` CTAs หมุนรอ grid barrier ระดับ GPU `acq_rel` สูงถึง `81` ครั้งต่อสเต็ป
2. **เคอร์เนลเฉพาะทาง `v4g_e256` NVFP4 MoE ปิดสถานะ `NO_GO` (`Pod #64710776` & `#64733295`):** บน `H200 SM90a` เคอร์เนล decode NVFP4 MoE แบบยิงครั้งเดียว (`E = 256`, `H = 2048`, `I = 512`, `top_k = 8`) ถูกบีบจาก Run 1 (`16 B` register spill) จนเหลือ **`0 B` stack / `0 B` spill** ครบทั้ง `4` เคอร์เนล (`4` CTAs/SM, ผ่านความถูกต้อง `10/10` ชุด, `cos >= 0.99999571`) แต่เมื่อจับเวลาแบบ `2`-bank L2-cold (`864 MiB >> 60 MiB` L2) ตัวที่ดีที่สุด (`v4g_s3_resv0_pdl0`, `actE = 38`) วัดได้ `50.676 µs` dual-stream (`47.920 µs` isolated, `1.327 TB/s`) ช้ากว่ากลุ่ม Stock Marlin MoE ใน CUPTI ที่ `~43.7 µs/layer` (`1.7478 ms / 40` ชั้นใน `Pod #64608277`, โดยเฉพาะ Marlin GEMM1+GEMM2 `1.4174 ms / 40 = 35.4 µs/layer` บวก `_moe_align` `0.1931 ms` และ `route_warp` `0.0821 ms`) เพราะขนาด tile ต่อผู้เชี่ยวชาญของ `Qwen4` (`H = 2048`, `I = 512`) เล็กกว่างาน `H = 4096`, `I = 1024` ถึง `4×` ทำให้ต้นทุน `__threadfence()` และการรอคิว ticket กินพื้นคงที่ `~33 µs` และ `PDL` บน Hopper บวกภาษีซิงก์อีก `+2.84 µs` เช่นเดียวกับ `cuda_align64` ที่ชนะ Triton `_moe_align` (`2.030` vs `3.439 µs`, `1.69×`) แต่ลดเวลารวมได้เพียง `0.056 ms/step` (`< 1%`) จึงสั่งปิด `NO_GO` ทั้งคู่ ประหยัดงบรัน A/B เต็มระบบไปได้ราว `~$0.91`
3. **การคัดกรอง `v15.0` บน `SM120` (`Pod #64993499`):** ข้อเสนอ `3` รายการบน RTX 5090 ไม่ผ่านด่านซิลิคอนขั้นที่ 1 และถูกคัดออก: การลดขนาด `shared_down_proj` เป็น FP8 ช้าลงเหลือ `0.386×` (`15.637` vs `6.033 µs` BF16), `hc4_mix b3_pers_1k` แพ้ `b2_tma_2k` อยู่ `+0.3137 ms/step`, และ `flashinfer_cutlass` NVFP4 MoE (`M = 8`, `E = 256`) ช้ากว่า Marlin ถึง `1.89×` (`93.864` vs `49.705 µs/layer`)
4. **PR ต้นน้ำใน `sgl-project/sglang` (เปิดอยู่ ณ 2026-12-14):** PR เคอร์เนลและระบบ Speculative `4` ชิ้นจากงานวิจัยนี้ถูกแยกส่งขึ้นต้นน้ำ:
   - **[#55476](https://github.com/sgl-project/sglang/pull/55476):** เคอร์เนล CUDA `selector`/`walk` สำหรับ DFlash2 และ fused unpacked TP merge (`SM80`/`SM89`/`SM90` + `SM100` fallback)
   - **[#55424](https://github.com/sgl-project/sglang/pull/55424):** `moe_align` แบบ warp-aggregated (`__ballot_sync`/`__match_any_sync`) และ `silu_and_mul` แบบ persistent ที่กรองเฉพาะตัวทำงาน (`1.87×–1.91×` บน `H200`, ผ่านเทสต์ `47` เคส)
   - **[#55579](https://github.com/sgl-project/sglang/pull/55579):** การปรับปรุง Marlin scratch-cache (`perf/marlin-scratch-cache`)
   - **[#55576](https://github.com/sgl-project/sglang/pull/55576):** เส้นทาง CuTeDSL `BF16` และ `FP32` ตรงบน `SM90` ใน `muse_spark_router_gemv` (`1.17×–4.56×` บน `1× H200` `E = 256`, `K = 8192`)

---

## 6. ข้อจำกัดของการศึกษาและแผนงาน Two-Tier Roofline ระยะ `v17–v19`

### 6.1 ข้อจำกัดของการวัดผล (Threats to Validity)

- **การประเมินแบบรวมชุด:** `v16.6` ถูกวัดแบบจับคู่ A/B ทั้งชุดเทียบกับ Stock SGLang และยังไม่ได้รันตารางแยกตัวแปร leave-one-out ทั้ง `4` ปัจจัย (`DRAFT-TRITON-ATTN`, `SHORTLIST`, `DRAFT-QKV-FP8`, `Adaptive-B`) บนเครื่องคล็อกเดียวกัน
- **ขนาดชุดทดสอบและภาวะพร้อมกัน:** การวัดผลทั้งหมดใช้ชุดคำสั่ง `15` ข้อ (`9` ข้อมาตรฐาน + `6` ข้อ `mt_neg`, `512` โทเคน) ที่ความพร้อมกัน `cc = 1` บนโมเดลตระกูลเดียว (`Qwen4-35B-A3B`) การขยายผลที่ `cc >= 2` และบริบทที่ยาวกว่า `8K` โทเคนยังไม่ได้วัดผลในรอบนี้
- **ความผันผวนของ `AL` ในโหมดสุ่ม:** แม้เวลาต่อสเต็ปและค่าดีเทอร์มินิสติก `qa-parity` จะคงเส้นคงวาข้ามเครื่อง แต่ความเร็ว `tok/s` ในโหมดสุ่มยังแปรผันตามตัวอย่างค่า `AL` ของแต่ละรอบ (`3.245` บน MA เทียบ `3.608` บน MN)

### 6.2 เหตุใดการจูนฝั่ง Draft จึงจบแล้ว — และจุดมุ่งเป้าของฟิสิกส์ระยะถัดไป (`v17`–`v19`)

เมื่อ `post_verify_and_draft` ถูกบีบเหลือ `0.770 ms` (`10.9%` ของเวลาสเต็ปรวม `7.035 ms`) และช่องว่าง CPU อยู่ที่ `12 µs` การปรับจูนเคอร์เนลฝั่ง Draft เพิ่มเติมชนเพดาน Amdahl แล้ว (เหลือช่องว่างอีกไม่เกิน `<= 0.15 ms`) ในทางกลับกัน `target_verify` กินเวลาถึง `6.257 ms` (`88.9%`) ชี้เป้าคันโยก `Tier-1` (`v17`) 3 รายการ และ `Tier-2` (`v18–v19`) 3 รายการที่ยังไม่ถูกเก็บเกี่ยว:

1. **Quantize `Target lm_head` เป็น FP8 / NVFP4 (`0.6187 ms -> ~0.28 ms` คาดการณ์):** ข้อมูล CUPTI ระบุว่า `cutlass_80_wmma_tensorop_bf16` ที่รัน `BF16` GEMM ขนาด `[248320, 2048]` (`970 MiB`) เพียงตัวเดียวใช้เวลาถึง `0.6187 ms/step` (`7.72%` ของเวลาการ์ด, อิ่มตัว `92%` ของแบนด์วิดท์ GDDR7) การบีบ `target_lm_head` ภายใต้เกตคุณภาพ `TF-PPL <= +0.15%` คาดว่าจะลดเวลาได้ `~0.34 ms/step` และคืน VRAM อีก `~485–500 MiB`
2. **เปิดใช้ `Live Suffix Skip-Draft` + `Adaptive-B {4, 8, 16}` (`live_draft_skips: 0 -> active`):** การซ่อม hook overlap-drain ของ scheduler `0.5.24` จะเปลี่ยนอัตราตีโดนจาก Suffix Replay ใน `mt_code` (`22.13%`–`23.73%`, `AL = 7.259`–`7.679`) ให้เป็นการข้ามขั้น Draft จริง (`-0.770 ms` ต่อครั้งที่ตีโดน) พร้อมเปิดกราฟ `B = 16` ภายใต้พื้นที่งบประมาณ `1,873.4 MiB` (`3,373.4 MiB` Raw Free บวกอีก `~500 MiB` หากลดบิต `lm_head`)
3. **รวมเคอร์เนล `HC4 + GDN` (`348` calls ใน `2.386 ms`; `301` core launches = `2.254 ms`):** การรวมงานใน `hc4_norm_residual` (`1.7612 ms`, `288` calls/step ได้แก่ `81` up + `81` down + `79` combine-norm + `30` `gdn_rmsnorm`) เข้ากับ `linear_attn_gdn` (`0.6244 ms`, `60` calls/step รวม `30` GDN update) คิดเป็นเวลารวม `2.386 ms` (โดย `5` เคอร์เนลแกนหลักคิดเป็น `301` การยิงเคอร์เนลและ `2.254 ms`) การเชื่อมรอยต่อ residual-norm ที่ติดกันจะลดการอ่านเขียนหน่วยความจำซ้ำและช่องว่างระหว่างเคอร์เนล
4. **กรอบเป้าหมาย `v17` (การคาดการณ์ทางแบบจำลอง ยังไม่วัดจริง):** เมื่อรวมสามคันโยก `Tier-1` นี้ ตั้งเป้าที่ `~5.7–6.0 ms/step` (`~550–620 tok/s` เฉลี่ยรวม, `~850–1,000+ tok/s` สำหรับ `multiturn_code` / `agentic_code`)
5. **ขอบฟ้า `Tier-2` ระยะ `v18`–`v19`:** Narrow GDN + PLE Tree Speculation (`W = 8..12`) เพื่อยกระดับ `general_chat` (`AL 2.32`) โดยจำกัดจำนวนกิ่ง `W <= 12` คุม Coupon-Collector MoE บน `E = 256`; On-Policy Draft Distillation / EAGLE-3 Draft Brain (`AL ~3.2 -> 5.0+` ในงานเขียนทั่วไปที่ Suffix Match ต่ำกว่า `<= 1.4%`); และโหมด `Riding Verify` สำหรับผู้ใช้หลายคนพร้อมกัน `cc >= 2..16` เพื่อหารต้นทุน Dense Projection (`33.26%`) และน้ำหนัก MoE (`24.20%`) ร่วมกัน

---

## 7. ความสามารถในการทำซ้ำและภาคผนวก SHA-256

- **ชุดซอฟต์แวร์:** `SGLang 0.5.24.dev1+gcd1dc28`, `PyTorch 2.14.1+cu130`, `CUDA 13.0`, ไดรเวอร์ NVIDIA `610.57.04` (`v16.6` IE/MN/MA), `615.71.09` (`v16.3` CA, `v16.5` TX), `595.99.02` (`v16.3` FI)
- **แฟล็กย้อนกลับใน `< 10s`:** `SGLANG_HYPERION_V160_DRAFT_TRITON_ATTN=0` (ปิดการใช้ Triton ฝั่ง Draft และคืนเส้นทาง FlashInfer ของ `v16.3` ทันทีโดยไม่แก้ไฟล์น้ำหนัก)

| หลักฐานอ้างอิง | SHA-256 Digest | หมายเหตุ |
|---|---|---|
| แพ็กเกจโค้ดดีพลอย `v16.6` (`.tar.gz`) | `257442cf91b763ca4abe29af5ff2af26c91230facf5a34423e4c2087f545de3e` | ตรงกัน 1:1 ข้าม IE `qa-parity`, MN `speed-crown`, และ MA High-Clock |
| รายงาน `v16.6` `qa-parity` (`Pod #65224371`, IE) | `43e41343a95a52f366d793c37ff635329b06be39670e0e4d132ce803396407f2` | `PASS_STAGE2A_QA_PARITY`, `TF-PPL -0.051831%`, `0.000%` self-repeat |
| บัญชี `v16.6` `qa-parity` Ledger (`Pod #65224371`, IE) | `7dda7a28f3e535acd5406c0d22982b2d8c8e5489ba05022e3440cae22c1a3466` | ตรวจครบ `7/7` manifest |
| รายงาน `v16.6` `speed-crown` (`Pod #65226531`, MN) | `27c762a750484ad5c85698fe697205d4b318cd559d59e5a64f13bbe5b7f3628d` | `PASS_STAGE2A_SPEED_CROWN`, `1.4408×` decode, `1.3792×` step |
| บัญชี `v16.6` `speed-crown` Ledger (`Pod #65226531`, MN) | `809c2ba6ff04c2ff20f746188a2c43b2a567b054f2171a3473db714430fe35f2` | ตรวจครบ `8/8` manifest |
| รายงาน `v16.6` High-Clock (`Pod #65855015`, MA) | `d9be06342653549fe95f95b37ae75f053c4bdffbb5a724662299f98e697aaeef` | `PASS_STAGE2A_SPEED_CROWN`, `6.9847 ms/step`, ชนะ `15/15` สเต็ป |
| บัญชี `v16.6` High-Clock Ledger (`Pod #65855015`, MA) | `c2cd60baf111f5fde95476f9262300294ae38fa6c022ad69f2e140c0038895af` | ตรวจครบ `8/8` manifest |
| แพ็กเกจ / รายงาน `v16.3` `qa-parity` (`Pod #65124017`, CA) | `cb1ed29fb980aec49f8e1febedf248874839d2b417570fdd00cf7fba04177486` / `c700ec109888d52eda99a0e77fcc2e6b6d90305dc74b70e7ab598e9be561a3cc` | ชุดอ้างอิง `v16.3` `qa-parity` |
| แพ็กเกจ / รายงาน `v16.3` `speed-crown` (`Pod #65126752`, FI) | `cb1ed29fb980aec49f8e1febedf248874839d2b417570fdd00cf7fba04177486` / `6675eac2d5b0b5e0fb903c66b5c0c019a9f78f25b9b2acded3bf046d762b5977` | ชุดอ้างอิง `v16.3` `466.03 tok/s`, `7.8082 ms/step` |
| แพ็กเกจ / รายงาน `v16.5` โพรบ (`Pod #65178431`, TX) | `e3c0afc778c936baf7b2abc370e0afc72db877aeb1acec8f078eb3bbcf5a0369` / `d371ca374eaccb2dd42f2bac634d0eaa77cdf344325accb4a76814ce0a7502d6` | โพรบเดี่ยว (`493.54 tok/s`, `7.3432 ms/step`) |

---

*วิจัยและพัฒนาโดย **NoHuman Lab** — แล็บอิสระด้านวิศวกรรมระบบ AI, GPU Kernel และ Formal Verification · อ่านต่อ [แฟ้มวิจัย #03 (ตัวตรวจ Lean 4 `--trust=0` 7 ด่าน)](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/), [แฟ้มวิจัย #02 (ทะลุ 1.01 PF/s Hopper SM90 NVFP4 MoE)](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/), [แฟ้มพิสูจน์ผล #01 (กับดัก H100 → H200 งบ $0.14)](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/), หรือดู [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/) · เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียนมันขึ้นมา*

## วิธีอ้างอิงเอกสารวิจัย (NHL-TR-2026-04)

```bibtex
@techreport{nohumanlab2026rtx5090_sub7ms_qwen4_th,
  author      = {{NoHuman Lab}},
  title       = {{ทะลุต่ำกว่า 7 ms/step สำหรับ Qwen4-35B-A3B บน RTX 5090 ใบเดียว: ผ่าซิลิคอนและแผนงาน v17--v19}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-04},
  year        = {2026},
  month       = dec,
  language    = {th},
  url         = {https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/}
}
```
