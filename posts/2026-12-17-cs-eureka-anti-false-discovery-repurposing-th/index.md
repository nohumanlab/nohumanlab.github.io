<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/ | Language: th | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/ (en) · https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/ (zh-Hans)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# ระบบสืบค้นยารักษาโรคหายากแบบลงทะเบียนล่วงหน้า 5 ด่าน และการจำลองโครงสร้าง 3 มิติเพื่อตัดการหลอกตัวเอง

**โดย NoHuman Lab** · 17 ธันวาคม 2026 · [nohumanlab.com](https://nohumanlab.com/th/) · [google-deepmind/science-skills](https://github.com/google-deepmind/science-skills) · [Read in English (EN)](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/) · [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)

*งานค้นคว้าการนำยาเดิมมาใช้ใหม่ (Drug Repurposing) สำหรับโรคพันธุกรรมหายาก (Mendelian Rare Diseases) มักได้ผลลวงสูงเกินจริงจาก 3 ช่องโหว่เงียบ: การรั่วไหลของข้อมูลข้ามเวลา (Temporal Leakage) จากแถวงานวิจัยหรือการทดลองทางคลินิกที่ไม่ระบุวันที่, อคติของยายับยั้งหลายเป้าหมาย (Promiscuous Kinase Bias) บนฐาน Null ที่ไม่สมดุล, และการจำลอง 3 มิติ (Docking) ที่ตัดโคแฟกเตอร์จำเป็น (`ATP`/`ANP`/`Mg2+`) ทิ้งโดยไม่เทียบมาตรฐานควบคุม เราจึงสร้างเอนจิน **Pure Rust (`#![forbid(unsafe_code)]`)** 5 ด่านที่ล็อกหลักฐานในสมุดบัญชีแบบ Append-Only (`14` Immutable Triggers) คัดทิ้งข้อมูล OpenTargets ที่รั่วข้ามเวลาและไม่ตรงนิยามโรคพันธุกรรมออกถึง **`25,694` จาก `26,461` แถว (`97.1%`)** ลดค่ามัธยฐานกลุ่มหลอกลง **`2.4x`** (`0.4445 -> 0.1826`, **`0/96` Empirical Decoy FPR**) และจับคู่ผลลัพธ์ระดับ **`q_BH = 0.0016`** เข้ากับด่านจำลองโครงสร้าง 3 มิติ 4 ชั้น (**`AUROC = 0.9194`**, งบคลาวด์ RTX 4090 เพียง **`$0.0526`**) ก่อนถ่ายทอดมาประมวลผลต่อบนเวิร์กสเตชัน NVIDIA Tesla P100 ภายในแล็บ (**`$0.00`**, ผ่าน Parity **`7/7`**, และคลายโครงสร้างด้วย **`OpenMM 8.6.1 CUDA` ครบ `16/16` ชุด**)*

> **คำเตือนเชิงความจริงทางวิทยาศาสตร์ (`IN-SILICO ONLY`):** อันดับ คะแนนทางสถิติ พลังงานจับคู่ เปอร์เซ็นไทล์เทียบคู่หลอก ส่วนต่างความจำเพาะ และค่าจากการคลายโครงสร้าง `OpenMM` ทั้งหมดในแฟ้มวิจัยนี้เป็นเพียง **สมมติฐานเชิงคำนวณ (`IN-SILICO ONLY`) — ไม่ใช่การยืนยันการจับระดับหลอดทดลอง ไม่ใช่หลักฐานประสิทธิภาพระดับเซลล์ ไม่ใช่หลักฐานทางคลินิก และไม่ใช่คำแนะนำทางการแพทย์** โดยตัวเลือก `#11` (`deucravacitinib` สำหรับโรค Blau) **ไม่ผ่านเกณฑ์นัยสำคัญ BH-FDR (`q_BH = 0.3830 > 0.05`)** จึงเป็นเพียงสมมติฐานสำรวจระดับ Sub-Threshold เท่านั้น ส่วนกลุ่มยายับยั้ง `FGFR2` ทั้ง 3 ตัว (`#3 pemigatinib`, `#4 futibatinib`, `#5 erdafitinib`) มี **คำเตือนพิษต่อแผ่นการเจริญเติบโตของกระดูกในเด็ก (`PED 8.4`) ระดับรุนแรง** และ `binimetinib` (`#2`, `#6`) ต้องเฝ้าระวังผลข้างเคียงกลุ่ม MEK1/2 (`LVEF`/`RPED`/`RVO`/`CPK`/`ILD`) อย่างเคร่งครัด

---

## 1. สถาปัตยกรรมสกัดการหลอกตัวเอง 5 ด่าน (Fail-Closed)

เพื่อป้องกันการปรับเกณฑ์ย้อนหลังและการรั่วไหลของข้อมูล เอนจิน Pure Rust (`#![forbid(unsafe_code)]`) บังคับตรวจผ่าน 5 ด่านตามลำดับก่อนออกรายงาน:

1. **ด่าน 0 — Biosecurity Allowlist Firewall:** ตรวจจับและบล็อกคำค้นเชื้อโรคหรือสารพิษนอกบัญชีอนุญาตด้วย SHA-256 ตั้งแต่ขั้นคอมไพล์
2. **ด่าน 1 — Deterministic Snapshot & License Provenance:** ตัวเก็บข้อมูลเปิด (`google-deepmind/science-skills` `v1.4.0`, commit `370f8f33e5bb27dffe8289ea9bdec436686613ce`, Apache 2.0) รันในสภาพแวดล้อมปิดสิทธิ์ `0700` ที่ไร้ไฟล์ความลับ พร้อมคำนวณ SHA-256 ครบทุกไฟล์ (`1,094` รายการในชุด `v3`, `100% ok = true`)
3. **ด่าน 2 — Cryptographic Pre-Registration:** ลงทะเบียน JSON แผนวิจัยและรายชื่อคู่ทดสอบทั้งหมดลงในสมุดบัญชีถาวร (`14` Triggers) **ก่อน** เริ่มดึงข้อมูลจริง (`2026-12-14T16:12:32Z` ก่อน Snapshot แรกที่ `2026-12-14T16:13:58Z`)
4. **ด่าน 3 — หลักฐาน 4 แกนอิสระ, การปิดตาข้ามเวลา และ Coupled Bipartite Null:** ประเมิน `30` คู่เป้าหมาย + `96` คู่หลอกสมดุล (จาก `24` ยา FDA ที่ออกฤทธิ์ทั่วร่างกาย `13` ตัวเป็น Non-Kinase × `12` โรคพันธุกรรมหายาก) ข้าม 4 แกน: พันธุศาสตร์เมนเดเลียน & วรรณกรรม (`0.30`), ความจำเพาะระดับโมเลกุล ChEMBL (`0.25`), เครือข่าย Reactome IDF `<= 250` + `STRING >= 950` 1-hop/2-hop (`0.25`), และความปลอดภัยช่องทางให้ยา openFDA (`0.20`) หากคู่ใดมีแกนที่ทำงาน `< 3` แกน (`>= 0.15`) จะถูกหักคะแนน `0.50` และต้องผ่าน `q_BH <= 0.05` (`B = 10,000` รอบสุ่ม `seed = 42`) ในขอบเขต `Track1AKnownTargetPathway` (ขอบเขต `FullUnfiltered` ถูกล็อกตาย `ExitCode 4`)
5. **ด่าน 4 — ตรวจความแปลกใหม่ 5 แหล่ง & ตรวจคำพ้องโรค (`Secondary Alias Audit`):** ตรวจสอบกับ ClinicalTrials.gov v2, PubMed, OpenAlex, Europe PMC, bioRxiv/medRxiv, ChEMBL และ OpenTargets พร้อมชุดสืบค้นคำพ้องโรค `19` รายการ และเทียบความเข้มข้นยาอิสระในพลาสมา (`C_max,free = C_max * f_u`) กับค่า `IC50`/`Kd`

ชุดทดสอบ `v3` แบ่งเป็น 5 ซูเปอร์แฟมิลีอิสระทางกลไก (`RTK_MAPK`, `HEDGEHOG_DEV`, `IMMUNE_JAK_BTK_PI3K`, `GPCR_ION_RENAL_VASCULAR`, `METABOLIC_NUCLEAR_EPIGENETIC`) ประกอบด้วยคู่ควบคุมบวก `3` คู่ (`ivacaftor` -> Cystic fibrosis, `vismodegib` -> Gorlin, `selumetinib` -> NF1), คู่ทดสอบซ้ำจากรุ่นก่อน `6` คู่ (`retest_from_p3d`), และคู่สำรวจใหม่แบบปิดตา `21` คู่ (`fresh_blind_exploratory`) เทียบกับคู่หลอกข้ามแฟมิลี `96` คู่ (`superfamily(drug) != superfamily(disease)` ครบ `100%`)

---

## 2. การล้างข้อมูลรั่วข้ามเวลา Track 1 และการบีบหางกลุ่มหลอกข้าม 3 รุ่น

จากการตรวจสอบข้อมูลดิบ OpenTargets ทั้งหมด `26,461` แถวในชุด `v3` ระบบตัดแถวที่รั่วข้ามเวลาหรือไม่ใช่งานพันธุกรรมเมนเดเลียนออกถึง **`25,694` แถว (`97.1%`)** (`clinical_precedence = 502`, `europepmc = 8,690`, `impc_exp = 5,014`, `eva_germline = 11,135`, `other = 201`, `undated_dropped = 152`) เหลือเพียง `767` แถวที่มีวันที่กำกับชัดเจนและ `0` แถวที่หลุดหลังเส้นแบ่งเวลา `T_cut` (`2026-12-14T23:59:59Z`)

เมื่อเปรียบเทียบผลลัพธ์ข้าม 3 รุ่น (`v1` -> `v2` -> `v3`) การเปลี่ยนมาใช้ **คู่หลอกข้ามซูเปอร์แฟมิลี (Cross-Family Orthogonal Decoys)** ช่วยกำจัดปัญหาหางกลุ่มหลอกที่บวมจากกลุ่ม RTK/Angiogenesis โดยไม่ต้องลดมาตรฐาน `q_BH <= 0.05`:

| รุ่นชุดทดสอบ | การออกแบบกลุ่มหลอก | คู่ที่เข้าเกณฑ์ | ค่าสูงสุดกลุ่มหลอก | กลุ่มหลอก `>= 0.70` | ค่ามัธยฐานกลุ่มหลอก | `q_BH` ต่ำสุด | ผ่านด่าน 3 | Decoy FPR | คู่ใหม่ `CandidateNovelInSilico` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`v1`** | เอนจินแรก, กลุ่มหลอกไม่แยกสาย | `119 / 147` (`43 / 76`) | `0.7333` | `3 / 76` (`3.9%`) | `0.3642` | `0.0119` | `1` | `0.0000` (`0/76`) | `0` (พบในคลินิกแล้ว) |
| **`v2`** | เอนจินใหม่, กลุ่มหลอกไม่แยกสาย | `172 / 172` (`60 / 112`) | `0.8900` | `11 / 112` (`9.8%`) | `0.4445` | `0.0797` | `0` | `0.0000` (`0/112`) | `0` (หางกลุ่มหลอกบวม) |
| **`v3`** | **กลุ่มหลอกข้ามแฟมิลี** | **`126 / 126` (`30 / 96`)** | **`0.7100`** | **`1 / 96` (`1.0%`)** | **`0.1826`** | **`0.0016`** | **`8`** | **`0.0000` (`0/96`)** | **`5` (สาย `retest_from_p3d`)** |

ผลลัพธ์คือค่ามัธยฐานกลุ่มหลอกลดลง **`2.4x`** (`0.4445 -> 0.1826`) และความหนาแน่นของกลุ่มหลอกที่คะแนน `>= 0.70` ลดลง **`9.4x`** (`9.8% -> 1.0%`) คืนความละเอียดทางสถิติ `B = 10,000` (`p_perm = 0.0001`, `q_BH = 0.0016`) ที่ค่า **`Empirical Decoy FPR = 0.0000` (`0/96`)**

---

## 3. อันดับคู่ยาด่าน Track 1, เภสัชจลนศาสตร์ และรายการที่ถูกคัดตก

คู่ควบคุมบวกผ่านครบทั้ง `3/3` (`#1 ivacaftor` `0.9700`, `q_BH = 0.0016`; `#8 vismodegib` `0.8392`, `q_BH = 0.0016`; `#9 selumetinib` `0.7051`, `q_BH = 0.2192`) ในกลุ่มทดลอง `27` คู่ มี `6` คู่ผ่าน `q_BH <= 0.05` โดย `#7 pioglitazone` สำหรับโรค Familial partial lipodystrophy (`0.8439`) ถูกด่าน 4 จับได้ว่าเคยมีรายงานแล้ว (`KnownInLiterature`, `14` บทความ PubMed) เหลือ **`5` สมมติฐาน `CandidateNovelInSilico` ที่ไม่มีประวัติตีพิมพ์มาก่อน** — **ทั้งหมดมาจากชุด `retest_from_p3d` ส่วนกลุ่ม `fresh_blind_exploratory` ผ่าน `0/21` คู่**:

| อันดับ | คู่ยาและโรค (`drug` -> `disease`) | กลุ่ม | คะแนน (`q_BH`) | สถานะด่าน 4 | เป้าหมาย & `IC50` (`min`/`med`, `n`) | `C_max,free` และเกณฑ์ความปลอดภัย (`IN-SILICO ONLY`) |
| :---: | :--- | :--- | :---: | :--- | :--- | :--- |
| `#1` | `ivacaftor` -> Cystic fibrosis | `control` | `0.9700` (`0.0016`) | `ApprovedIndication` | `CFTR` | คู่ควบคุม (`10/16/20/14/10/1/2`); Boxed warning ตับ |
| `#2` | `binimetinib` -> CFC syndrome | `retest_from_p3d` | `0.9439` (`0.0016`) | **`CandidateNovelInSilico`** | `MAP2K1` (`12.0/12.0 nM`, `n=1`; `Kd=45.0 nM`) | ยากิน (`PPB=97%`, `f_u=0.03`, ฉลาก `12.3` ไม่ระบุ `C_max`); เฝ้าระวัง MEK1/2 (`LVEF`/`RPED`/`RVO`/`CPK`/`ILD`) |
| `#3` | `pemigatinib` -> Crouzon syndrome | `retest_from_p3d` | `0.9265` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.24/0.50 nM`, `n=14`) | **`C_max,free = 22.2 nM`** (`92.4x` min / `44.4x` med `FGFR2`); **ด่าน `PED 8.4` พิษแผ่นกระดูกเด็กรุนแรง** + `RPED` |
| `#4` | `futibatinib` -> Crouzon syndrome | `retest_from_p3d` | `0.9210` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.36/1.30 nM`, `n=23`) | **`C_max,free ~ 17.2 nM`** (`47.8x` min / `13.2x` med `FGFR2`); **ด่าน `PED 8.4` รอยโรคกระดูก/กระดูกอ่อน** + `RPED` |
| `#5` | `erdafitinib` -> Crouzon syndrome | `retest_from_p3d` | `0.9210` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.054/2.50 nM`, `n=19`) | **`C_max,free = 9.4 nM`** (`174.0x` min / `3.8x` med `FGFR2`); **คำเตือน `PED 8.4` กระดูกเด็กในคลินิก** + `CSR`/`RPED` |
| `#6` | `binimetinib` -> Costello syndrome | `retest_from_p3d` | `0.8624` (`0.0016`) | **`CandidateNovelInSilico`** | `MAP2K1`/`MAP2K2` (ปลายสาย `HRAS`) | เกณฑ์ PK และเฝ้าระวัง MEK1/2 เดียวกับ `#2`; `0` รายงาน Costello |
| `#7` | `pioglitazone` -> Familial partial lipodystrophy | `fresh` | `0.8439` (`0.0016`) | `KnownInLiterature` | `PPARG` | พบงานเดิมแล้ว (`14` PubMed hits); Boxed warning หัวใจล้มเหลว |
| `#8` | `vismodegib` -> Gorlin syndrome | `control` | `0.8392` (`0.0016`) | `InClinicalTrial` | `SMO` | คู่ควบคุม (`4/14/8/10/1/1/1`); Boxed embryo-fetal + `PED 8.4` |
| `#9` | `selumetinib` -> NF1 | `control` | `0.7051` (`0.2192`) | `ApprovedIndication` | `MAP2K1`/`MAP2K2` | คู่ควบคุม (`16/22/19/14/10/2/2`) |
| `#10` | `finerenone` -> Familial hyperaldosteronism | `fresh` | `0.6588` (`0.3830`) | `InsufficientStat` | `NR3C2` (`16.0/18.0 nM`, `n=4`) | **ลดอันดับ:** `C_max,free = 35.1 nM`, พบ `20` รายงาน `"primary aldosteronism"` รวม RCT ปี 2025 (`PMID 39804908`) |
| `#11` | `deucravacitinib` -> Blau syndrome | `fresh` | `0.6516` (**`0.3830`**) | **`Track 1 Sub-Threshold`** | `TYK2` (`5.5/5.7 nM`, `n=5`; `JAK2` `2,300 nM`) | **`C_max,free = 10.7–22.6 nM`** (`1.9–4.1x` `TYK2`); ใช้ศึกษาความจำเพาะใน Track 2 เท่านั้น |

นอกจากนี้ `#16 bexarotene` (`q_BH = 0.3955`) และ `#20 tazemetostat` (`q_BH = 0.6341`) สำหรับโรค Familial partial lipodystrophy ถูก **คัดตกด้วยเหตุผลความปลอดภัย** (เสี่ยงทารกพิการ/ไขมันสูงตับอ่อนอักเสบ และมะเร็งเม็ดเลือดขาวทุติยภูมิ)

---

## 4. การสอบเทียบโครงสร้าง 3 มิติ Track 2, Cross-GPU Parity และ OpenMM Relaxation

ก่อนเริ่มจำลองสมมติฐานใหม่ ด่านสอบเทียบ **Track 2 (`p4_track2_cal_v2`, `148` คู่ / `423` งาน AutoDock-GPU บนคลาวด์ NVIDIA RTX 4090 `sm_89`, ค่าใช้จ่ายจริง `$0.0526` และทำลายอินสแตนซ์ทันทีหลังจบ)** ผ่านครบทั้ง 4 เกณฑ์ด้วย Conformer จาก SMILES (`RDKit ETKDGv3` + `MMFF94s`) และคำนวณคะแนนด้วย `smina --minimize --scoring vinardo` (และ `AD4` สำหรับพันธะโควาเลนต์ `5` คู่):

- **`T2-1` Re-Docking (`15/15 PASS`):** ค่าเบี่ยงเบน heavy-atom RMSD อยู่ระหว่าง `0.4740 A` (`7WCL`/`pemigatinib`) ถึง `1.2247 A` (`7M0U`/`binimetinib`) ผ่านเกณฑ์ `<= 2.0 A` และคงโคแฟกเตอร์ครบ `15/15`
- **`T2-2` การแยกสารจริงจาก Decoy (`4/4` กลุ่ม + รวม `PASS`):** เทียบ `12` สารจริงกับ `120` สารหลอก (Tanimoto `< 0.35`) ได้ **`AUROC รวม = 0.9194`** (`EF5% = 7.8571`, `EF10% = 6.2857`, `p_perm = 0.0001`; แยกกลุ่ม: `MAP2K1 0.9750`, `FGFR2_FGFR1_NEUTRAL 0.9333`, `FGFR2_FGFR1_CATION 0.9333`, `TYK2_JH2 0.8444`)
- **`T2-3` ระยะเรขาคณิต & โคแฟกเตอร์ (`7/7 PASS`):** พันธะโควาเลนต์ `Cys491`/`Cys488` ทั้ง `5/5` ชุดอยู่ที่ `1.8274–1.8290 A` (`<= 4.0 A`), `6MZQ` อยู่ที่ `2.6777 A`, และ `7M0U`/`binimetinib` คงระยะ `ANP`/`MG` `2.7748 A <= 3.5 A`
- **`T2-4` Selectivity Control (`PASS`):** `deucravacitinib` จับ `TYK2_JH2` `6NZP` (`-10.4784 kcal/mol`) ดีกว่า `JAK2` (`4FVQ` `-8.3793`, `5UT3` `-8.0700`, `6VN8` `-6.7709 kcal/mol`)

เมื่อย้ายท่อประมวลผล (`p4c_track2_refinement_v1`) มารันต่อบน **เวิร์กสเตชัน NVIDIA Tesla P100 (`sm_60`) ภายในแล็บ (`$0.00`, `137` งาน AutoDock-GPU / `44` คู่ + `16` การคลายโครงสร้างด้วย `OpenMM 8.6.1 CUDA` `amber14-all.xml`)**:

1. **Cross-GPU Parity (`7/7 PASS`):** ผลบน `sm_60` ตรงกับ `sm_89` ภายใน **`RMSD <= 1.5905 A`** (`max |Delta E| = 0.3000 kcal/mol` สำหรับโควาเลนต์ `8W3B`/`futibatinib_cov` และ `0.0002–0.0017 kcal/mol` บน `8S9A`, `7M0U`, `6NZP`)
2. **`FGFR2` WT (`7OZY`/`6LVK`/`3RI1`) vs Crouzon `N549H` (`8W3B`):** `pemigatinib` (`0`) ไม่ไวต่อการกลายพันธุ์ (`-8.6581` WT vs `-8.6335 kcal/mol` `8W3B`, `ddG = +0.0246`, `76.7%ile`) ในขณะที่ `futibatinib` จับช่องกลายพันธุ์ `8W3B` แน่นมากที่ **`-14.0263 kcal/mol` ก่อนสร้างพันธะ (`100.0%ile`, `30/30` decoys, `TZ0` RMSD `0.7155 A`, `ddG = -4.9429`)** และ **`-14.4200 kcal/mol` แบบโควาเลนต์ `Cys491` (`1.8281 A`)** ส่วน `erdafitinib` (`+1`) ได้ `-10.2441 kcal/mol` (`96.7%ile`, `ddG = -1.3788`)
3. **`MAP2K1` (`7M0U` / `7M0X`, คง `ANP`+`MG` `100%`):** `binimetinib` (`0`) ทำคะแนน **`-12.7987 kcal/mol` บน `7M0U` (`100.0%ile`, `d_ANP = 2.7756 A <= 3.5 A`)** และบน `7M0X` การคลายกระเป๋าด้วย `OpenMM` ลดแรงชนด้านข้างจนคะแนนดีขึ้น **`-2.9796 kcal/mol` (`-8.5297 -> -11.5093 kcal/mol`, `d_ANP = 2.6642 A`)** โดยโมเลกุล `binimetinib` อยู่ห่างตำแหน่งกลายพันธุ์ `CFC3` `B:GLY128` เพียง **`3.73–4.81 A`**
4. **`TYK2` vs `JAK2` (`#11 deucravacitinib`, Sub-Threshold `q_BH = 0.3830`):** คงส่วนต่างความจำเพาะ `TYK2_JH2` (`-9.7454 kcal/mol` เฉลี่ย) เหนือกว่า `JAK2_JH2` WT **`+1.4033 kcal/mol`**, `JAK2_V617F` **`+1.4531 kcal/mol`**, และ `JAK2_JH1` **`+3.0396 kcal/mol`**
5. **`OpenMM 8.6.1 CUDA` (`16/16` Converged):** พลังงานลดลง `-559.43` ถึง `-1384.84 kJ/mol`, `pocket_RMSD = 0.1911–0.4887 A`, และ `15/16` ลิแกนด์ขยับ `<= 0.4989 A` หลังคลายตัว

---

## 5. ด่านความปลอดภัยเด็ก `PED 8.4` และเกณฑ์ยุติการทดลองเชิงปริมาณ (Kill Criteria)

- **ลำดับ 1 — `binimetinib` (`#2` CFC / `#6` Costello):** `PED 8.4` ยังไม่ยืนยันในเด็ก ต้องเฝ้าระวัง MEK1/2 (`LVEF`, `RPED`, `RVO`, `CPK`, `ILD`) ทดสอบ `MAP2K1` WT vs `F53L`/`G128D`/`Y130C` (`TR-FRET`) และเซลล์กล้ามเนื้อหัวใจ iPSC (`BRAF` Q257R / `HRAS` G12S) **เกณฑ์ตัดทิ้ง (Kill):** `IC50` เพี้ยน `> 5x` บน `CFC3` (`> 100 nM`), `p-ERK IC50 > 50 nM`, หรือกู้คืน Hypertrophy `< 25%` ที่ระดับไม่เป็นพิษ
- **ลำดับ 2 — `pemigatinib` (`#3`), `futibatinib` (`#4`), `erdafitinib` (`#5`) ใน Crouzon (`PED 8.4` รุนแรง):** ทดสอบ `FGFR2` WT vs `N549H` (+/- `C491A` สำหรับ `futibatinib`) ควบคู่การเพาะเลี้ยงกระดูกกะโหลก `Fgfr2^C342Y/+` และ **การตรวจความเป็นพิษต่อเซลล์กระดูกอ่อนแผ่นการเจริญเติบโต (Metatarsal Growth-Plate Counter-Screen)** **เกณฑ์ตัดทิ้ง:** `N549H IC50 > 50 nM`, ไม่พบความแตกต่างโควาเลนต์เทียบ `C491A`, หรือเกิดพิษต่อกระดูกอ่อนที่ความเข้มข้น `<= 3x` ของขนาดรักษา
- **ลำดับ 3 — `deucravacitinib` (`#11`, Sub-Threshold `q_BH = 0.3830`) ใน Blau Syndrome:** ทดสอบ `TYK2` JH2 vs `JAK2` JH2/`V617F`/`JH1` และเซลล์เม็ดเลือดขาวผู้ป่วย `NOD2` **เกณฑ์ตัดทิ้ง:** ยับยั้ง `p-STAT4`/IFN-gamma `< 25%` ที่ `<= 25 nM` หรือความจำเพาะระดับเซลล์ `< 10x`

---

## 6. ข้อจำกัดทางระเบียบวิธี, สัญญาอนุญาตต้นทาง และรหัสตรวจสอบ

1. ผู้ผ่านเกณฑ์ `CandidateNovelInSilico` ทั้ง `5` คู่มาจากชุด `retest_from_p3d` ส่วนคู่สำรวจใหม่แบบปิดตา `fresh_blind_exploratory` ผ่าน `0/21` คู่
2. หางกลุ่มหลอกที่เหลือ (`bosutinib` -> Cystic fibrosis `= 0.7100`) เกิดจากเป้าหมาย `SRC` มีวิถี Reactome (`<= 250`) ร่วมกับยีนปรับแต่ง `RUNX3` และ Autophagy ของ `CFTR`
3. การทดสอบคำพ้องโรค (`secondary_alias_audit`) พบว่าคำค้น `"primary aldosteronism"` ดึงงานวิจัย `finerenone` ได้ `20` เรื่อง (รวม RCT ปี 2025 `PMID 39804908`) ขณะที่คำแคบ `"familial hyperaldosteronism"` คืนค่า `0`
4. การคัดกรองเบื้องต้นแบบ Rigid Grid และการคลายตัว `OpenMM` (`amber14-all.xml`, `NoCutoff`) รอบลิแกนด์ที่ตรึงตำแหน่ง ไม่สามารถทดแทนผลทดสอบความเข้มข้น `IC50` และการศึกษาความปลอดภัยในสิ่งมีชีวิตจริงได้
5. แหล่งข้อมูลเปิดผ่าน `google-deepmind/science-skills@370f8f33` (Apache 2.0): OpenTargets (`10.1093/nar/gkae1128`), ChEMBL (`10.1093/nar/gkad1004`), PubMed (`10.1093/nar/gkae979`), OpenAlex (`10.5281/zenodo.6936227`), Europe PMC (`10.1093/nar/gkad1085`), ClinicalTrials.gov v2 (`10.1056/nejmsa1012065`), openFDA (`10.1093/jamia/ocv153`), Reactome (`10.1093/nar/gkaf1223`), STRING v12.0 (`10.1093/nar/gkac1000`), PubChem (`10.1093/nar/gkae1059`), โครงสร้างผลึกจาก RCSB PDB (`CC0 1.0`, `23` โครงสร้าง; บล็อก `C491A` `5` โครงสร้าง), RDKit (`BSD-3-Clause`), AutoDock-GPU (`be06a135`), `smina`, และ `OpenMM 8.6.1`

| ขั้นตอน / บันทึกถาวร | ขอบเขตการตรวจรับรอง | SHA-256 Digest |
|---|---|---|
| โปรโตคอล Track 1 (`p3_track1a_live_v3`) | `30` คู่เป้าหมาย + `96` คู่หลอกข้ามแฟมิลี (`14` Triggers) | `b04d71bd95caa7c0fe54a3521ddeeda5b172be746dbb0a8f0cf234174647a720` |
| ผลลัพธ์ Track 1 (`v3`) | `1,094` ไฟล์ (`100% ok`), ทำซ้ำแบบ Offline ตรงกันระดับบิต | `00298d1496a079cf86cd438f0e3e2061c280ab044082fc7d4139e65887d1d865` |
| ใบรับรอง Track 2 (`p4_track2_cal_v2`) | ผ่านครบ `4/4` เกณฑ์ (`$0.0526` คลาวด์ RTX 4090) | `ef536ac40a2b1e05ff55e5b6f1d2794769f87e91b0d4d725226301f5ea9eeee3` |
| ผลโครงสร้าง Track 2 (`p4c_track2_refinement_v1`) | `137` งาน + `16/16` OpenMM (`$0.00` Tesla P100) | `e9e9cac2c961f57416292dacbbaeaa8569fff580e1a4704da776371e5526ac23` |

---

*พัฒนาและตรวจสอบโดย **NoHuman Lab** (`1 · 6 · 1` Architecture — กรุงเทพฯ, ประเทศไทย) · [nohumanlab.com](https://nohumanlab.com/th/) · `hello@nohumanlab.com` · ดู [คลังแฟ้มวิจัยทั้งหมด](https://nohumanlab.com/th/posts/)*

## วิธีอ้างอิงเอกสารวิจัย (NHL-TR-2026-06)

```bibtex
@techreport{nohumanlab2026cs_eureka_th,
  author      = {{NoHuman Lab}},
  title       = {{ระบบสืบค้นยารักษาโรคหายากแบบลงทะเบียนล่วงหน้า 5 ด่าน และการจำลอง 3 มิติ (IN-SILICO ONLY)}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-06},
  year        = {2026},
  month       = dec,
  language    = {th},
  url         = {https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/}
}
```
