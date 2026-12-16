<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/ | Language: en | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/ (th) · https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/ (zh-Hans)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# Pre-Registered Anti-False-Discovery Drug Repurposing and 3D Structural Refinement for Mendelian Rare Diseases

**By NoHuman Lab** · December 17, 2026 · [nohumanlab.com](https://nohumanlab.com) · [google-deepmind/science-skills](https://github.com/google-deepmind/science-skills) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/) · [All Research Dossiers](https://nohumanlab.com/posts/)

*Computational drug repurposing for rare Mendelian disorders routinely inflates discovery yields through three silent failure modes: temporal database leakage from undated clinical-trial or literature rows, promiscuous multi-kinase target bias against uncalibrated null distributions, and uncalibrated 3D docking that drops essential cofactors (`ATP`/`ANP`/`Mg2+`). Using a Pure-Rust (`#![forbid(unsafe_code)]`) five-gate discovery harness backed by an append-only hash-chained provenance ledger (`14` immutable triggers), we stripped **`25,694` of `26,461` (`97.1%`)** undated or non-Mendelian OpenTargets evidence rows, contracted Track 1 decoy medians **`2.4x`** (`0.4445 -> 0.1826`, `0/96` Empirical Decoy FPR), and paired statistically significant hits (`q_BH = 0.0016`) with a four-gate 3D structural calibration (`AUROC = 0.9194`, `$0.0526` cloud RTX 4090) transferred to a local NVIDIA Tesla P100 workstation GPU (`$0.00`, `7/7` cross-GPU parity, `16/16` `OpenMM 8.6.1 CUDA` relaxations).*

> **Epistemic Hygiene Notice (`IN-SILICO ONLY`):** Every computational rank, statistical score, binding energy, decoy percentile, selectivity margin, and `OpenMM` relaxation metric reported in this dossier is an **IN-SILICO CANDIDATE ASSESSMENT ONLY — NOT wet-lab binding confirmation, NOT cellular efficacy, NOT clinical proof, and NOT medical advice**. Lead `#11` (`deucravacitinib` for Blau syndrome) failed Track 1 Benjamini-Hochberg FDR significance (`q_BH = 0.3830 > 0.05`) and remains strictly a **Track 1 sub-threshold** exploratory hypothesis. All three `FGFR2` leads (`#3 pemigatinib`, `#4 futibatinib`, `#5 erdafitinib`) carry mandatory **pediatric `PED 8.4` epiphyseal/physeal growth-plate toxicity warnings**, and `binimetinib` (`#2`, `#6`) requires **MEK1/2 class `LVEF`/`RPED`/`RVO`/`CPK`/`ILD` monitoring**.

---

## 1. Five-Gate Anti-False-Discovery Architecture

To block post-hoc threshold tuning and silent data leakage fail-closed, our Pure-Rust (`#![forbid(unsafe_code)]`) harness enforces five sequential gates before any repurposing hypothesis is emitted:

1. **Gate 0 — Biosecurity Allowlist Firewall:** Compile-time SHA-256 denylist blocking non-approved pathogen or toxin queries prior to network collection.
2. **Gate 1 — Deterministic Snapshot & License Provenance:** All upstream open-data collectors (`google-deepmind/science-skills` `v1.4.0`, pinned commit `370f8f33e5bb27dffe8289ea9bdec436686613ce`, Apache 2.0) execute inside an isolated `0700` directory with zero credential files, hashing every response into a verified manifest (`1,094` entries in cohort `v3`, `100% ok = true`).
3. **Gate 2 — Cryptographic Pre-Registration:** Protocol specifications and candidate/decoy rosters are SHA-256-hashed and sealed inside the `14`-trigger append-only ledger strictly prior to evidence collection (`2026-12-14T16:12:32Z` registration timestamp preceding the earliest snapshot at `2026-12-14T16:13:58Z`).
4. **Gate 3 — Orthogonal Evidence, Temporal Blinding & Coupled Bipartite Null:** Candidate pairs (`30` tiered candidates + `96` matched decoys across `24` FDA-approved systemic small molecules and `12` Mendelian rare diseases) are scored on `4` orthogonal axes: `0.30` Mendelian genetics & disambiguated literature, `0.25` ChEMBL MoA-anchored selectivity & inverse promiscuity, `0.25` UniProt-anchored Reactome IDF (`<= 250` entities) plus anti-hub degree-damped 1-hop/2-hop `STRING >= 950` PPI, and `0.20` openFDA systemic route & safety feasibility. Pairs with `< 3` active axes (`>= 0.15`) incur a `0.50` orthogonality penalty. Significance requires `q_BH <= 0.05` (`B = 10,000` Coupled Bipartite Label-Swap Null permutations, `seed = 42`) under the calibrated `Track1AKnownTargetPathway` scope (`FullUnfiltered` remains hard-locked at `ExitCode 4`).
5. **Gate 4 — 5-Source Novelty Audit & Secondary Alias Verification:** Every ranked pair is checked across ClinicalTrials.gov v2, PubMed, OpenAlex, Europe PMC, bioRxiv/medRxiv, ChEMBL indications, and OpenTargets clinical stage, supplemented by a `19`-query `secondary_alias_audit` testing broad disease superclass terms and free-plasma exposure (`C_max,free = C_max * f_u`) against ChEMBL `IC50`/`Kd`.

The `24` drugs (`13` non-kinase) and `12` non-calibration Mendelian diseases span `5` mechanistically orthogonal super-families: `RTK_MAPK` (`5` drugs, `4` diseases), `HEDGEHOG_DEV` (`2` drugs, `1` disease), `IMMUNE_JAK_BTK_PI3K` (`6` drugs, `3` diseases), `GPCR_ION_RENAL_VASCULAR` (`8` drugs, `3` diseases), and `METABOLIC_NUCLEAR_EPIGENETIC` (`3` drugs, `1` disease). The `30` candidates comprise `3` positive controls (`ivacaftor` for cystic fibrosis, `vismodegib` for Gorlin syndrome, `selumetinib` for NF1), `6` `retest_from_p3d` pairs, and `21` `fresh_blind_exploratory` pairs, balanced against `96` cross-family decoys (`4/drug`, `8/disease`, `seed = 202612143`, `100%` satisfying `superfamily(drug) != superfamily(disease)`).

---

## 2. Track 1 Temporal Leakage Audit & Three-Generation Null Contraction

Auditing `26,461` raw OpenTargets disease-evidence rows collected in cohort `v3` stripped **`25,694` (`97.1%`)** non-Mendelian or undated entries (`clinical_precedence = 502`, `europepmc = 8,690`, `impc_exp = 5,014`, `eva_germline = 11,135`, `other = 201`, `undated_dropped = 152`), retaining `767` dated curated Mendelian records with `0` post-`T_cut` (`2026-12-14T23:59:59Z`) leaks.

Across three consecutive pre-registered cohorts (`v1` -> `v2` -> `v3`), replacing unstratified decoys with cross-family pathway-orthogonal decoys eliminated RTK/angiogenesis null-tail inflation without relaxing the `q_BH <= 0.05` threshold:

| Cohort | Null Design | Eligible (`Cand / Decoy`) | Decoy Max | Decoys `>= 0.70` | Decoy Median | Min `q_BH` | Gate 3 Hits | Decoy FPR | Surviving `CandidateNovelInSilico` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`v1`** | Initial engine, unstratified decoys | `119 / 147` (`43 / 76`) | `0.7333` | `3 / 76` (`3.9%`) | `0.3642` | `0.0119` | `1` | `0.0000` (`0/76`) | `0` (sole hit `InClinicalTrial`) |
| **`v2`** | Upgraded engine, unstratified decoys | `172 / 172` (`60 / 112`) | `0.8900` | `11 / 112` (`9.8%`) | `0.4445` | `0.0797` | `0` | `0.0000` (`0/112`) | `0` (null-tail inflation) |
| **`v3`** | **Cross-Family Orthogonal Decoys** | **`126 / 126` (`30 / 96`)** | **`0.7100`** | **`1 / 96` (`1.0%`)** | **`0.1826`** | **`0.0016`** | **`8`** | **`0.0000` (`0/96`)** | **`5` (`retest_from_p3d` tier)** |

Cross-family stratification cut median decoy score **`2.4x`** (`0.4445 -> 0.1826`) and reduced `>= 0.70` decoy tail density **`9.4x`** (`9.8% -> 1.0%`), restoring full `B = 10,000` statistical resolution (`p_perm = 0.0001`, `q_BH = 0.0016`) at **`0.0000` Empirical Decoy FPR (`0/96`)**.

---

## 3. Track 1 Ranked Leads, Free-Plasma PK & Safety Rejections

All `3/3` positive controls were recovered (`#1 ivacaftor` cystic fibrosis `0.9700`, `q_BH = 0.0016`, `ApprovedIndication`; `#8 vismodegib` Gorlin syndrome `0.8392`, `q_BH = 0.0016`, `InClinicalTrial`; `#9 selumetinib` NF1 `0.7051`, `p_perm = 0.0174`, `q_BH = 0.2192`, `ApprovedIndication`). Among `27` non-control candidates, `6` cleared `q_BH <= 0.05` (`q_BH = 0.0016`): `#7 pioglitazone` for familial partial lipodystrophy (`0.8439`, `fresh_blind_exploratory`) was flagged by Gate 4 as `KnownInLiterature` (`14` PubMed / `5` OpenAlex hits), leaving **`5` zero-prior `CandidateNovelInSilico` hypotheses** — **all `5` originating from the `retest_from_p3d` tier**, whereas **`0/21` `fresh_blind_exploratory` pairs cleared `q_BH <= 0.05`**:

| Rank | Candidate (`drug` -> `disease`) | Tier | Score (`q_BH`) | Gate 4 Disposition | ChEMBL `IC50` (`min`/`med`, `n`) | Free-Plasma `C_max,free` & Safety Gate (`IN-SILICO ONLY`) |
| :---: | :--- | :--- | :---: | :--- | :--- | :--- |
| `#1` | `ivacaftor` -> Cystic fibrosis | `control` | `0.9700` (`0.0016`) | `ApprovedIndication` | `CFTR` | Control (`10/16/20/14/10/1/2`); Boxed warning (transaminases) |
| `#2` | `binimetinib` -> CFC syndrome | `retest_from_p3d` | `0.9439` (`0.0016`) | **`CandidateNovelInSilico`** | `MAP2K1` (`12.0/12.0 nM`, `n=1`; `Kd=45.0 nM`) | Oral (`PPB=97%`, `f_u=0.03`, `12.3` omits `C_max`); `PED 8.4` unestablished; MEK1/2 `LVEF`/`RPED`/`RVO`/`CPK`/`ILD` |
| `#3` | `pemigatinib` -> Crouzon syndrome | `retest_from_p3d` | `0.9265` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.24/0.50 nM`, `n=14`) | **`C_max,free = 22.2 nM`** (`92.4x` min / `44.4x` med `FGFR2`); **Severe `PED 8.4` physeal gate** + `RPED` |
| `#4` | `futibatinib` -> Crouzon syndrome | `retest_from_p3d` | `0.9210` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.36/1.30 nM`, `n=23`) | **`C_max,free ~ 17.2 nM`** (`47.8x` min / `13.2x` med `FGFR2`); **Severe `PED 8.4` bone/cartilage gate** + `RPED` |
| `#5` | `erdafitinib` -> Crouzon syndrome | `retest_from_p3d` | `0.9210` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.054/2.50 nM`, `n=19`) | **`C_max,free = 9.4 nM`** (`174.0x` min / `3.8x` med `FGFR2`); **Clinical `PED 8.4` skeletal warning** + `CSR`/`RPED` |
| `#6` | `binimetinib` -> Costello syndrome | `retest_from_p3d` | `0.8624` (`0.0016`) | **`CandidateNovelInSilico`** | `MAP2K1`/`MAP2K2` (downstream of `HRAS`) | Same `binimetinib` PK & MEK1/2 monitoring as `#2`; `0` Costello hits (`5` oncology hits in secondary audit) |
| `#7` | `pioglitazone` -> Familial partial lipodystrophy | `fresh` | `0.8439` (`0.0016`) | `KnownInLiterature` | `PPARG` | Prior literature recall (`14` PubMed hits); Boxed CHF warning |
| `#8` | `vismodegib` -> Gorlin syndrome | `control` | `0.8392` (`0.0016`) | `InClinicalTrial` | `SMO` | Control (`4/14/8/10/1/1/1`); Boxed embryo-fetal + `PED 8.4` |
| `#9` | `selumetinib` -> NF1 | `control` | `0.7051` (`0.2192`) | `ApprovedIndication` | `MAP2K1`/`MAP2K2` | Control (`16/22/19/14/10/2/2`) |
| `#10` | `finerenone` -> Familial hyperaldosteronism | `fresh` | `0.6588` (`0.3830`) | `InsufficientStat` | `NR3C2` (`16.0/18.0 nM`, `n=4`) | **Deprioritized:** `C_max,free = 35.1 nM` (`2.2x` min), `20` `"primary aldosteronism"` hits incl. 2025 RCT (`PMID 39804908`) |
| `#11` | `deucravacitinib` -> Blau syndrome | `fresh` | `0.6516` (**`0.3830`**) | **`Track 1 Sub-Threshold`** | `TYK2` (`5.5/5.7 nM`, `n=5`; `JAK2` `2,300 nM`) | **`C_max,free = 10.7–22.6 nM`** (`1.9–4.1x` `TYK2`); `0` Blau hits (`1` IBD hit); Track 2 selectivity control only |

Two sub-threshold candidates were explicitly **rejected for safety contraindications**: `#16 bexarotene` for familial partial lipodystrophy (`q_BH = 0.3955`, FDA Boxed Warning teratogenicity plus severe hyperlipidemia/pancreatitis risk) and `#20 tazemetostat` for familial partial lipodystrophy (`q_BH = 0.6341`, secondary `T-LBL`/`B-ALL`/`AML`/`MDS` malignancy warning). `#12 eplerenone` (`q_BH = 0.3830`) was likewise deprioritized after returning `20` broad `"primary aldosteronism"` hits.

---

## 4. Track 2 Structural Calibration, Cross-GPU Parity & OpenMM Relaxation

Before any structural refinement was permitted, **Track 2 Calibration (`p4_track2_cal_v2`, `148` pairs / `423` AutoDock-GPU jobs on an ephemeral cloud NVIDIA RTX 4090 `sm_89`, `$0.0526` actual compute spend, instance destroyed post-run)** passed all four fail-closed gates using RDKit `ETKDGv3` (`80` conformers) + `MMFF94s` SMILES-only conformers (`<= 6/ligand`) rescored uniformly with `smina --minimize --scoring vinardo` (or `AutoDock-GPU` AD4 for `5` covalent adducts):

- **`T2-1` Co-Crystal Re-Docking (`15/15 PASS`):** Heavy-atom RMSD ranged from `0.4740 A` (`7WCL`/`pemigatinib`) to `1.2247 A` (`7M0U`/`binimetinib`), all `<= 2.0 A` with `cofactors_ok = true` on `15/15`.
- **`T2-2` Matched-Decoy Discrimination (`4/4` panels + combined `PASS`):** Across `12` actives and `120` Tanimoto-`< 0.35` matched decoys (`30/panel`), combined **`AUROC = 0.9194`** (`EF5% = 7.8571`, `EF10% = 6.2857`, `p_perm = 0.0001`), with per-panel AUROC values of `0.9750` (`MAP2K1`, `p = 0.0003`), `0.9333` (`FGFR2_FGFR1_NEUTRAL`, `p = 0.0178`), `0.9333` (`FGFR2_FGFR1_CATION`, `p = 0.0043`), and `0.8444` (`TYK2_JH2`, `p = 0.0262`).
- **`T2-3` Geometric & Cofactor Gates (`7/7 PASS`):** All `5/5` covalent `Cys491`/`Cys488` adducts formed `1.8274–1.8290 A` bonds (`<= 4.0 A`), pre-reactive `6MZQ` measured `2.6777 A <= 4.0 A`, and `7M0U`/`binimetinib` maintained `min(d_ANP, d_MG) = 2.7748 A <= 3.5 A`.
- **`T2-4` Selectivity Control (`PASS`):** `deucravacitinib` on `TYK2_JH2` `6NZP` (`-10.4784 kcal/mol`) outperformed `JAK2` counter-screens (`4FVQ` `-8.3793`, `5UT3` `-8.0700`, `6VN8` `-6.7709 kcal/mol`).

Gated by `require-p4b-pass`, **Track 2 Structural Refinement (`p4c_track2_refinement_v1`)** executed `137` AutoDock-GPU jobs (`44` target-ligand pairs, `nrun=20`, `seeds=42,1337,7`) plus `16` `OpenMM 8.6.1 CUDA` (`amber14-all.xml`, `NoCutoff`, `6.0 A` flexible pocket shell) relaxations on a **local NVIDIA Tesla P100 workstation GPU (`sm_60`, `$0.00`)**:

1. **Cross-Architecture GPU Parity (`7/7 PASS`):** `sm_60` vs cloud `sm_89` matched within **`RMSD <= 1.5905 A`** (`5EW8`/`erdafitinib` max; `0.4463 A` on `7WCL`/`pemigatinib`), with `max |Delta E| = 0.3000 kcal/mol` on covalent `8W3B`/`futibatinib_cov` and `0.0002–0.0017 kcal/mol` on `8S9A`, `7M0U`, and `6NZP`.
2. **`FGFR2` WT (`7OZY`/`6LVK`/`3RI1`) vs Crouzon `N549H` (`8W3B`) (`C491A` structures blocked):** Neutral `pemigatinib` (`0`) was mutation-insensitive (`-8.6581` WT mean vs `-8.6335 kcal/mol` `8W3B`, `ddG = +0.0246`, `76.7%ile`; `+1` protomer degraded to `13.3–30.0%ile`). By contrast, `futibatinib` engaged `8W3B` strongly at **`-14.0263 kcal/mol` pre-reactive (`100.0%ile`, `30/30` decoys, `z = -4.96`, `TZ0` RMSD `0.7155 A`, `ddG = -4.9429`)** and **`-14.4200 kcal/mol` covalent `Cys491` (`1.8281 A`, `ddG = -5.0233`)**, while `erdafitinib` (`+1`) reached `-10.2441 kcal/mol` (`96.7%ile`, `ddG = -1.3788`).
3. **`MAP2K1` (`7M0U` / `7M0X`, `100%` `ANP`+`MG` retained):** `binimetinib` (`0`) scored **`-12.7987 kcal/mol` on `7M0U` (`100.0%ile`, `d_ANP = 2.7756 A <= 3.5 A`)**, matching anionic hydroxamate `binimetinib__qm1` (`-12.1631 kcal/mol`, `d_ANP = 2.6208 A`). On `4BM`-bound `7M0X`, rigid-grid docking (`-8.5297 kcal/mol`) improved by **`-2.9796 kcal/mol` to `-11.5093 kcal/mol`** after `OpenMM` relieved a local sidechain clash (`pocket_RMSD = 0.2247 A`, `lig_RMSD_post = 0.2255 A`, `d_ANP = 2.6642 A`). Docked `binimetinib` sits **`3.73–4.81 A`** from `CFC3` locus `B:GLY128` (`6.51–7.72 A` from `B:TYR130`; `7.45–8.74 A` from `B:PHE53`), flagging direct variant-sensitivity risk.
4. **`TYK2` vs `JAK2` (`#11 deucravacitinib`, Track 1 Sub-Threshold `q_BH = 0.3830`):** Maintained `TYK2_JH2` mean `-9.7454 kcal/mol` (`6NZP` `-10.4767` [`100.0%ile`], `8S99` `-9.0142` [`50.0%ile`]) with **`+1.4033 kcal/mol`** margin over `JAK2_JH2` WT, **`+1.4531 kcal/mol`** over `JAK2_V617F` (`6G3C`), and **`+3.0396 kcal/mol`** over catalytic `JAK2_JH1` (`6VN8`).
5. **`OpenMM 8.6.1 CUDA` Flexible-Pocket Relaxation (`16/16` Converged):** `dE = -559.43` to `-1384.84 kJ/mol`, pocket heavy-atom `RMSD = 0.1911–0.4887 A`, and `15/16` ligands shifted `<= 0.4989 A` post-minimization (`max = 1.2478 A` on `3RI1`/`pemigatinib`), preserving `6/6` polar contacts on `6NZP`/`deucravacitinib` and `4/4` on `8W3B`/`futibatinib`.

---

## 5. Pediatric `PED 8.4` Safety Gate & Quantitative Wet-Lab Kill Criteria

Because Mendelian craniosynostoses and RASopathies predominantly affect pediatric patients, clinical safety boundaries and explicit Go / No-Go kill criteria govern all downstream proposals (`auto_deploy = false`):

- **Priority 1 — `binimetinib` (`#2` CFC / `#6` Costello):** `PED 8.4` unestablished; requires MEK1/2 class monitoring (`LVEF`, `RPED`, `RVO`, `CPK`, `ILD`) and `MAP2K1` WT vs `F53L`/`G128D`/`Y130C` `TR-FRET` plus isogenic `BRAF` Q257R / `HRAS` G12S iPSC-cardiomyocyte `p-ERK1/2` rescue (`1 nM – 1 uM`, `n >= 3`). **Kill Criterion:** `> 5x` `IC50` loss on `CFC3` mutants (`IC50 > 100 nM`), cellular `p-ERK IC50 > 50 nM`, or `< 25%` hypertrophy rescue at `CellTiter-Glo >= 80%`.
- **Priority 2 — `pemigatinib` (`#3`), `futibatinib` (`#4`), `erdafitinib` (`#5`) in Crouzon Syndrome (`PED 8.4` Severe):** All three carry severe `PED 8.4` epiphyseal/physeal growth-plate toxicity warnings (juvenile animal dysplasia/lesions for `pemigatinib`/`futibatinib`; human pediatric skeletal adverse events for `erdafitinib`) plus `RPED`/`CSR` and hyperphosphatemia. Assay `FGFR2` WT vs `N549H` (`IC50` & `k_inact / K_I` +/- `C491A`) paired with *ex vivo* `Fgfr2^C342Y/+` calvarial suture rescue and metatarsal growth-plate chondrocyte apoptosis counter-screen (`0.3 – 30 nM`). **Kill Criterion:** `N549H IC50 > 50 nM`, failure of `futibatinib` covalent shift vs `C491A`, suture rescue `> 20 nM`, or physeal toxicity at `<= 3x` effective suture-rescue concentration.
- **Priority 3 — `deucravacitinib` (`#11`, Track 1 Sub-Threshold `q_BH = 0.3830`) in Blau Syndrome:** Carries `WARN 5` infection/rhabdomyolysis warnings and unestablished `PED 8.4` safety. Assay `TYK2` JH2 vs `JAK2` JH2/`V617F`/`JH1` `TR-FRET` and primary `NOD2`-mutant Blau PBMC/macrophage `p-STAT4`/`p-STAT1` vs `JAK2` `p-STAT5` (`5 – 200 nM`, `n >= 3` donors). **Kill Criterion:** `< 25%` `STAT4`/IFN-gamma inhibition at `<= 25 nM` or `< 10x` cellular `TYK2` vs `JAK2` selectivity.

---

## 6. Honest Limitations, Upstream Licenses & Cryptographic Provenance

1. **`retest_from_p3d` vs `fresh_blind_exploratory` Yield:** All `5` surviving `CandidateNovelInSilico` leads came from `retest_from_p3d`; `0/21` `fresh_blind_exploratory` pairs cleared `q_BH <= 0.05`.
2. **Residual Decoy Tail (`bosutinib` -> Cystic fibrosis `= 0.7100`):** Even under cross-family stratification, `bosutinib` (`SRC`) shares `5` Reactome pathways (`<= 250` entities) with Orphanet's 10-gene cystic fibrosis set via `CFTR` Autophagy and `RUNX3` modifier pathways.
3. **Gate 4 Narrow-Alias Blind Spot:** Strict disease-name queries for `"familial hyperaldosteronism"` returned `0` hits for `finerenone`/`eplerenone`, whereas `secondary_alias_audit` (`"primary aldosteronism"`) returned `20` hits each including a 2025 RCT (`PMID 39804908`).
4. **Rigid-Grid Initial Docking & Frozen-Ligand `OpenMM` Scope:** Rigid WT `FGFR2` grids yielded `3.59–10.14 A` Kabsch pose divergence relative to `8W3B`, and `OpenMM 8.6.1` relaxed pocket sidechains around frozen docked ligands (`amber14-all.xml`, `NoCutoff`) rather than unconstrained explicit-solvent MD.
5. **Upstream Sources & Attribution:** Collectors via `google-deepmind/science-skills@370f8f33` (Apache 2.0): OpenTargets (`10.1093/nar/gkae1128`), ChEMBL (`10.1093/nar/gkad1004`), PubMed (`10.1093/nar/gkae979`), OpenAlex (`10.5281/zenodo.6936227`), Europe PMC (`10.1093/nar/gkad1085`), ClinicalTrials.gov v2 (`10.1056/nejmsa1012065`), openFDA (`10.1093/jamia/ocv153`), Reactome (`10.1093/nar/gkaf1223`), STRING v12.0 (`10.1093/nar/gkac1000`), and PubChem (`10.1093/nar/gkae1059`). Structural templates from RCSB PDB (`CC0 1.0`, `23` structures; `5` `C491A` blocked), processed with RDKit (`BSD-3-Clause`), AutoDock-GPU (`be06a135`, `LGPL-2.1`/`Apache-2.0`), `smina` (`GPL-2.0`/`Apache-2.0`), and `OpenMM 8.6.1` (`MIT`/`LGPL`).

| Stage / Ledger Record | Verification Scope | SHA-256 Digest |
|---|---|---|
| Track 1 Protocol (`p3_track1a_live_v3`) | `30` candidates + `96` cross-family decoys (`14` triggers) | `b04d71bd95caa7c0fe54a3521ddeeda5b172be746dbb0a8f0cf234174647a720` |
| Track 1 Snapshot & Results | `1,094` blobs (`100% ok`), bit-identical 2x replay | `00298d1496a079cf86cd438f0e3e2061c280ab044082fc7d4139e65887d1d865` |
| Track 2 Calibration (`p4_track2_cal_v2`) | `4/4` gates PASS (`$0.0526` cloud RTX 4090, destroyed) | `ef536ac40a2b1e05ff55e5b6f1d2794769f87e91b0d4d725226301f5ea9eeee3` |
| Track 2 Refinement (`p4c_track2_refinement_v1`) | `137` jobs + `16/16` OpenMM (`$0.00` local Tesla P100) | `e9e9cac2c961f57416292dacbbaeaa8569fff580e1a4704da776371e5526ac23` |

---

*Built at **NoHuman Lab** (`1 · 6 · 1` Architecture — Bangkok, Thailand) · [nohumanlab.com](https://nohumanlab.com) · `hello@nohumanlab.com` · Browse [All Research Dossiers](https://nohumanlab.com/posts/).*

## How to Cite (NHL-TR-2026-06)

```bibtex
@techreport{nohumanlab2026cs_eureka,
  author      = {{NoHuman Lab}},
  title       = {{Pre-Registered 5-Gate Rare-Disease Drug Repurposing and 3D Structural Refinement (IN-SILICO ONLY)}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-06},
  year        = {2026},
  month       = dec,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/}
}
```
