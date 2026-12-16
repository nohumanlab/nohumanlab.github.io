<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/ (en) · https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/ (th)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# 预注册五门控防伪发现药物重定位与孟德尔罕见病 3D 结构精修

**作者：NoHuman Lab** · 2026 年 12 月 17 日 · [nohumanlab.com](https://nohumanlab.com/zh/) · [google-deepmind/science-skills](https://github.com/google-deepmind/science-skills) · [English (EN)](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/) · [全部研究档案](https://nohumanlab.com/zh/posts/)

*孟德尔罕见病计算药物重定位常因三类隐蔽系统性失效而虚高产出：（1）缺乏时间戳的临床试验或文献条目引发**时间泄漏**；（2）未校准零分布下的**多靶点激酶泛素化偏置**；（3）丢弃关键催化辅因子（`ATP`/`ANP`/`Mg2+`）且缺乏匹配诱饵基准的**未校准 3D 对接**。基于 Pure-Rust（`#![forbid(unsafe_code)]`）五门控发现引擎与受 `14` 个不可变触发器保护的追加式哈希链账本，我们剔除了 **`26,461` 条原始 OpenTargets 证据中的 `25,694` 条（`97.1%`）** 无日期或非孟德尔条目，将 Track 1 诱饵中位数压缩 **`2.4x`**（`0.4445 -> 0.1826`，实证诱饵假阳性率 **`0/96`**），并将统计显著候选（`q_BH = 0.0016`）送入四门控 3D 结构校准（**`AUROC = 0.9194`**，云端 RTX 4090 算力 **`$0.0526`**）与本地工作站 NVIDIA Tesla P100 精修（**`$0.00`**，`7/7` 跨架构 GPU 一致性，`16/16` **`OpenMM 8.6.1 CUDA`** 柔性口袋弛豫）。*

> **认知卫生声明（`IN-SILICO ONLY`）：** 本档案报道的所有计算排名、统计分数、结合能、诱饵百分位、选择性边际及 `OpenMM` 弛豫指标均仅为**计算候选评估（`IN-SILICO ONLY`）——绝非湿实验结合确认、细胞功能疗效、临床证据或医疗建议**。`#11` 候选（`deucravacitinib` 用于 Blau 综合征）未通过 Track 1 Benjamini-Hochberg FDR 显著性检验（**`q_BH = 0.3830 > 0.05`**），仅作为 **Track 1 亚阈值** 探索性对照。全部三款 `FGFR2` 抑制剂（`#3 pemigatinib`、`#4 futibatinib`、`#5 erdafitinib`）均附带强制性**儿科 `PED 8.4` 骺板/骨骺生长板毒性警告**，`binimetinib`（`#2`、`#6`）需执行 MEK1/2 类群安全监测（`LVEF`/`RPED`/`RVO`/`CPK`/`ILD`）。

---

## 1. 五门控防伪发现架构（Fail-Closed）

系统以 Pure Rust（`#![forbid(unsafe_code)]`）强制执行五道顺序门控，杜绝事后调参与静默泄漏：

1. **门控 0 — 生物安全白名单防火墙：** 编译期 SHA-256 黑名单在任何网络采集前拦截非授权病原体或毒素查询。
2. **门控 1 — 确定性快照与许可溯源：** 所有上游开放数据采集器（`google-deepmind/science-skills` `v1.4.0`，锁定提交 `370f8f33e5bb27dffe8289ea9bdec436686613ce`，Apache 2.0）均在零密钥 `0700` 隔离目录中运行，逐响应计算 SHA-256 校验清单（`v3` 队列 `1,094` 条，`100% ok = true`）。
3. **门控 2 — 密码学预注册：** 协议 JSON 与全部候选/诱饵清单在证据采集前写入 `14` 触发器哈希链账本（注册时间 `2026-12-14T16:12:32Z` 严格早于最早快照 `2026-12-14T16:13:58Z`）。
4. **门控 3 — 四轴正交证据、时间盲法与耦合二部零分布：** 对 `24` 种 FDA 获批全身性小分子（含 `13` 种非激酶）与 `12` 种孟德尔罕见病组成的 `30` 个分级候选与 `96` 个跨超家族诱饵进行四轴评分：`0.30` 孟德尔遗传与消歧文献、`0.25` ChEMBL MoA 选择性与反泛素性、`0.25` UniProt 锚定 Reactome IDF（`<= 250` 实体）+ 反枢纽度阻尼 1-hop/2-hop `STRING >= 950` PPI、`0.20` openFDA 全身给药与安全可行性。少于 `3` 个活跃轴（`>= 0.15`）将触发 `0.50` 正交惩罚；显著性要求在已校准的 `Track1AKnownTargetPathway` 范围下满足 `q_BH <= 0.05`（`B = 10,000` 次耦合二部标签置换，`seed = 42`；`FullUnfiltered` 范围保持 `ExitCode 4` 锁定）。
5. **门控 4 — 五源新颖性审计与二级别名核查：** 交叉检索 ClinicalTrials.gov v2、PubMed、OpenAlex、Europe PMC、bioRxiv/medRxiv、ChEMBL 适应症与 OpenTargets 临床分期，并辅以 `19` 项 `secondary_alias_audit` 广义疾病超类别名查询及游离血浆浓度（`C_max,free = C_max * f_u`）与 ChEMBL `IC50`/`Kd` 对比。

`30` 个预注册候选包含 `3` 个阳性对照（`ivacaftor`、`vismodegib`、`selumetinib`）、`6` 个 `retest_from_p3d` 复测对和 `21` 个 `fresh_blind_exploratory` 全新盲测对，与 `96` 个跨超家族诱饵（`100%` 满足 `superfamily(drug) != superfamily(disease)`）形成严格对照。

---

## 2. Track 1 时间泄漏审计与三代零分布收敛

在 `v3` 队列收集的 `26,461` 条原始 OpenTargets 证据行中，系统剥离了 **`25,694` 条（`97.1%`）** 非孟德尔或无日期条目（`clinical_precedence = 502`、`europepmc = 8,690`、`impc_exp = 5,014`、`eva_germline = 11,135`、`other = 201`、`undated_dropped = 152`），仅保留 `767` 条带明确日期的孟德尔遗传记录，实现 `T_cut`（`2026-12-14T23:59:59Z`）后 `0` 泄漏。

横跨三代连续实时队列（`v1` -> `v2` -> `v3`），采用**跨超家族通路正交诱饵**彻底消除了 RTK/血管生成跨通路诱饵尾膨胀：

| 队列版本 | 零分布诱饵设计 | 有效对 (`候选 / 诱饵`) | 诱饵最高分 | 诱饵 `>= 0.70` | 诱饵中位数 | 最小 `q_BH` | 门控 3 命中 | 诱饵假阳性率 | 留存 `CandidateNovelInSilico` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`v1`** | 初版引擎，未分层诱饵 | `119 / 147` (`43 / 76`) | `0.7333` | `3 / 76` (`3.9%`) | `0.3642` | `0.0119` | `1` | `0.0000` (`0/76`) | `0`（唯一命中已在临床） |
| **`v2`** | 升级引擎，未分层诱饵 | `172 / 172` (`60 / 112`) | `0.8900` | `11 / 112` (`9.8%`) | `0.4445` | `0.0797` | `0` | `0.0000` (`0/112`) | `0`（零分布尾膨胀） |
| **`v3`** | **跨超家族正交诱饵** | **`126 / 126` (`30 / 96`)** | **`0.7100`** | **`1 / 96` (`1.0%`)** | **`0.1826`** | **`0.0016`** | **`8`** | **`0.0000` (`0/96`)** | **`5`（均属 `retest_from_p3d`）** |

跨家族分层将诱饵中位分压缩 **`2.4x`**（`0.4445 -> 0.1826`），将 `>= 0.70` 高分诱饵密度降低 **`9.4x`**（`9.8% -> 1.0%`），在保持 **`0.0000` 实证诱饵 FPR（`0/96`）** 的同时恢复了 `B = 10,000` 的全部分辨力（`p_perm = 0.0001`、`q_BH = 0.0016`）。

---

## 3. Track 1 候选排序、游离血浆 PK 与安全剔除

全部 `3/3` 阳性对照成功召回（`#1 ivacaftor` 囊性纤维化 `0.9700`、`#8 vismodegib` Gorlin 综合征 `0.8392`、`#9 selumetinib` NF1 `0.7051`）。在 `27` 个非对照候选中，`6` 个通过 `q_BH <= 0.05`，其中 `#7 pioglitazone` 用于家族性部分脂肪营养不良（`0.8439`）被门控 4 识别为 `KnownInLiterature`（`14` 篇 PubMed），留下 **`5` 个零先验 `CandidateNovelInSilico` 假设**——**全部来自 `retest_from_p3d` 分组，`fresh_blind_exploratory` 分组 `0/21` 通过 `q_BH <= 0.05`**：

| 排名 | 候选对 (`药物` -> `疾病`) | 分组 | 分数 (`q_BH`) | 门控 4 判定 | 靶点与 ChEMBL `IC50` (`min`/`med`, `n`) | 游离浓度 `C_max,free` 与安全门控 (`IN-SILICO ONLY`) |
| :---: | :--- | :--- | :---: | :--- | :--- | :--- |
| `#1` | `ivacaftor` -> 囊性纤维化 | `control` | `0.9700` (`0.0016`) | `ApprovedIndication` | `CFTR` | 对照（`10/16/20/14/10/1/2`）；转氨酶黑框警告 |
| `#2` | `binimetinib` -> CFC 综合征 | `retest_from_p3d` | `0.9439` (`0.0016`) | **`CandidateNovelInSilico`** | `MAP2K1` (`12.0/12.0 nM`, `n=1`; `Kd=45.0 nM`) | 口服（`PPB=97%`, `f_u=0.03`, 标签 `12.3` 缺 `C_max`）；需 MEK1/2 `LVEF`/`RPED`/`RVO`/`CPK`/`ILD` 监测 |
| `#3` | `pemigatinib` -> Crouzon 综合征 | `retest_from_p3d` | `0.9265` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.24/0.50 nM`, `n=14`) | **`C_max,free = 22.2 nM`**（`92.4x` min / `44.4x` med）；**强制 `PED 8.4` 骺板毒性门控** + `RPED` |
| `#4` | `futibatinib` -> Crouzon 综合征 | `retest_from_p3d` | `0.9210` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.36/1.30 nM`, `n=23`) | **`C_max,free ~ 17.2 nM`**（`47.8x` min / `13.2x` med）；**强制 `PED 8.4` 骨/软骨病变门控** + `RPED` |
| `#5` | `erdafitinib` -> Crouzon 综合征 | `retest_from_p3d` | `0.9210` (`0.0016`) | **`CandidateNovelInSilico`** | `FGFR2` (`0.054/2.50 nM`, `n=19`) | **`C_max,free = 9.4 nM`**（`174.0x` min / `3.8x` med）；**临床 `PED 8.4` 儿科骨骼警告** + `CSR`/`RPED` |
| `#6` | `binimetinib` -> Costello 综合征 | `retest_from_p3d` | `0.8624` (`0.0016`) | **`CandidateNovelInSilico`** | `MAP2K1`/`MAP2K2`（`HRAS` 下游） | PK 与 MEK1/2 监测同 `#2`；二级审计 Costello `0` 命中 |
| `#7` | `pioglitazone` -> 家族性脂肪营养不良 | `fresh` | `0.8439` (`0.0016`) | `KnownInLiterature` | `PPARG` | 已有文献报道（`14` 篇 PubMed）；CHF 黑框警告 |
| `#8` | `vismodegib` -> Gorlin 综合征 | `control` | `0.8392` (`0.0016`) | `InClinicalTrial` | `SMO` | 对照（`4/14/8/10/1/1/1`）；胚胎毒性 + `PED 8.4` |
| `#9` | `selumetinib` -> NF1 | `control` | `0.7051` (`0.2192`) | `ApprovedIndication` | `MAP2K1`/`MAP2K2` | 对照（`16/22/19/14/10/2/2`） |
| `#10` | `finerenone` -> 家族性醛固酮增多症 | `fresh` | `0.6588` (`0.3830`) | `InsufficientStat` | `NR3C2` (`16.0/18.0 nM`, `n=4`) | **降级：** `C_max,free = 35.1 nM`，广义别名命中 `20` 篇含 2025 RCT（`PMID 39804908`） |
| `#11` | `deucravacitinib` -> Blau 综合征 | `fresh` | `0.6516` (**`0.3830`**) | **`Track 1 Sub-Threshold`** | `TYK2` (`5.5/5.7 nM`, `n=5`; `JAK2` `2,300 nM`) | **`C_max,free = 10.7–22.6 nM`**（`1.9–4.1x` `TYK2`）；仅用于 Track 2 选择性对照 |

因安全性禁忌直接剔除的亚阈值候选包括：`#16 bexarotene`（`q_BH = 0.3955`，致畸黑框警告及重度高脂血症/胰腺炎风险）与 `#20 tazemetostat`（`q_BH = 0.6341`，继发血液恶性肿瘤警告）。

---

## 4. Track 2 3D 结构校准、跨 GPU 一致性与 OpenMM 弛豫

在开展任何结构精修前，**Track 2 结构校准（`p4_track2_cal_v2`，云端 NVIDIA RTX 4090 `sm_89` 执行 `148` 对 / `423` 个 AutoDock-GPU 作业，实际花费 `$0.0526`，运行后立即销毁实例）** 全部通过四道门控（`RDKit ETKDGv3` + `MMFF94s` 纯 SMILES 构象，`smina --minimize --scoring vinardo` 与共价 `AD4`）：

- **`T2-1` 共晶重对接（`15/15 PASS`）：** 重原子 RMSD 介于 `0.4740 A`（`7WCL`/`pemigatinib`）至 `1.2247 A`（`7M0U`/`binimetinib`），全部 `<= 2.0 A` 且辅因子完整（`15/15`）。
- **`T2-2` 匹配诱饵区分度（`4/4` 子集 + 总计 `PASS`）：** `12` 个活性配体对比 `120` 个 Tanimoto `< 0.35` 诱饵取得 **`AUROC = 0.9194`**（`EF5% = 7.8571`、`EF10% = 6.2857`、`p_perm = 0.0001`；分面板 `MAP2K1 0.9750`、`FGFR2_FGFR1_NEUTRAL 0.9333`、`FGFR2_FGFR1_CATION 0.9333`、`TYK2_JH2 0.8444`）。
- **`T2-3` 共价与辅因子几何（`7/7 PASS`）：** `5/5` `Cys491`/`Cys488` 共价键长 `1.8274–1.8290 A`（`<= 4.0 A`），前共价 `6MZQ` 距离 `2.6777 A`，`7M0U`/`binimetinib` 维持 `d_ANP = 2.7748 A <= 3.5 A`。
- **`T2-4` 选择性对照（`PASS`）：** `deucravacitinib` 对 `TYK2_JH2` `6NZP`（`-10.4784 kcal/mol`）优于 `JAK2` 反筛（`-8.3793`、`-8.0700`、`-6.7709 kcal/mol`）。

随后在本地工作站 NVIDIA Tesla P100（`sm_60`，`$0.00`）运行 **`p4c_track2_refinement_v1`**（`137` 个 AutoDock-GPU 作业 / `44` 对 + `16` 个 `OpenMM 8.6.1 CUDA` `amber14-all.xml` 弛豫）：

1. **跨架构 GPU 一致性（`7/7 PASS`）：** `sm_60` 与 `sm_89` 姿态 **`RMSD <= 1.5905 A`**，共价 `8W3B`/`futibatinib_cov` 能量差仅 `0.3000 kcal/mol`，其余对齐控制差值在 `0.0002–0.0017 kcal/mol`。
2. **`FGFR2` 野生型 vs Crouzon `N549H`（`8W3B`）：** 中性 `pemigatinib` 对突变不敏感（WT 均值 `-8.6581` vs `8W3B` `-8.6335 kcal/mol`，`ddG = +0.0246`），而 `futibatinib` 强效结合 `N549H` 口袋，前共价达 **`-14.0263 kcal/mol`（`100.0%ile`，`TZ0` RMSD `0.7155 A`，`ddG = -4.9429`）**，共价 `Cys491` 达 **`-14.4200 kcal/mol`（`1.8281 A`）**，`erdafitinib`（`+1`）达 `-10.2441 kcal/mol`（`96.7%ile`）。
3. **`MAP2K1`（`7M0U` / `7M0X`，`100%` 保留 `ANP`+`MG`）：** `binimetinib`（`0`）在 `7M0U` 得 **`-12.7987 kcal/mol`（`100.0%ile`，`d_ANP = 2.7756 A <= 3.5 A`）**；在 `7M0X` 中经 `OpenMM` 缓解侧链碰撞后评分优化 **`-2.9796 kcal/mol`（`-8.5297 -> -11.5093 kcal/mol`，`d_ANP = 2.6642 A`）**，距 `CFC3` 突变位点 `B:GLY128` 为 **`3.73–4.81 A`**。
4. **`TYK2` vs `JAK2`（`#11 deucravacitinib`，亚阈值 `q_BH = 0.3830`）：** `TYK2_JH2` 均值 `-9.7454 kcal/mol` 相对 `JAK2_JH2` WT 保持 **`+1.4033 kcal/mol`** 优势，相对 `JAK2_V617F` 为 **`+1.4531 kcal/mol`**，相对 `JAK2_JH1` 为 **`+3.0396 kcal/mol`**。
5. **`OpenMM 8.6.1 CUDA` 柔性弛豫（`16/16` 收敛）：** 口袋重原子 `RMSD = 0.1911–0.4887 A`，`15/16` 配体偏移 `<= 0.4989 A`，保留全部关键极性氢键接触。

---

## 5. 儿科 `PED 8.4` 安全门控与定量湿实验终止标准（Kill Criteria）

- **优先级 1 — `binimetinib`（`#2` CFC / `#6` Costello）：** 儿科 `PED 8.4` 安全性尚未确立；需监测 `LVEF`/`RPED`/`RVO`/`CPK`/`ILD`，并开展 `MAP2K1` WT vs `F53L`/`G128D`/`Y130C` `TR-FRET` 与同基因 iPSC 心肌细胞 `p-ERK1/2` 挽救测试。**终止标准：** `CFC3` 突变体 `IC50` 丧失 `> 5x`（`> 100 nM`）、细胞 `p-ERK IC50 > 50 nM` 或非毒性浓度下肥大挽救 `< 25%`。
- **优先级 2 — `pemigatinib`（`#3`）、`futibatinib`（`#4`）、`erdafitinib`（`#5`）用于 Crouzon（`PED 8.4` 严重警告）：** 测定 `FGFR2` WT vs `N549H`（含 `futibatinib` 对 `C491A` 对照）及 *ex vivo* `Fgfr2^C342Y/+` 颅缝早闭挽救，**同步配对跖骨生长板软骨细胞凋亡反筛**。**终止标准：** `N549H IC50 > 50 nM`、缺乏 `C491` 共价位移、挽救需 `> 20 nM` 或在 `<= 3x` 有效浓度出现生长板毒性。
- **优先级 3 — `deucravacitinib`（`#11`，Track 1 亚阈值 `q_BH = 0.3830`）用于 Blau 综合征：** 检测 `TYK2` JH2 vs `JAK2` JH2/`V617F`/`JH1` 及患者 `NOD2` 突变单核巨噬细胞 `p-STAT4` vs `p-STAT5`。**终止标准：** `<= 25 nM` 下抑制 `< 25%` 或细胞 `TYK2`/`JAK2` 选择性 `< 10x`。

---

## 6. 方法学局限、上游数据许可与密码学溯源

1. 全部 `5` 个 `CandidateNovelInSilico` 命中均源自 `retest_from_p3d`，`fresh_blind_exploratory` 分组 `0/21` 通过 `q_BH <= 0.05`。
2. 跨家族残留诱饵尾（`bosutinib` -> 囊性纤维化 `= 0.7100`）源于 `SRC` 与 Orphanet 囊性纤维化基因集在 `CFTR` 自噬及 `RUNX3` 通路上存在 `5` 条 Reactome 交集。
3. 门控 4 窄词盲区：`secondary_alias_audit` 用 `"primary aldosteronism"` 检出 `20` 篇 `finerenone` 文献（含 2025 年 RCT `PMID 39804908`），而窄词 `"familial hyperaldosteronism"` 返回 `0`。
4. 刚性网格初筛及固定配体隐式框架 `OpenMM`（`amber14-all.xml`, `NoCutoff`）不能替代实验 `IC50` 与体内安全评价。
5. 数据与工具归属（`google-deepmind/science-skills@370f8f33`，Apache 2.0）：OpenTargets（`10.1093/nar/gkae1128`）、ChEMBL（`10.1093/nar/gkad1004`）、PubMed（`10.1093/nar/gkae979`）、OpenAlex（`10.5281/zenodo.6936227`）、Europe PMC（`10.1093/nar/gkad1085`）、ClinicalTrials.gov v2（`10.1056/nejmsa1012065`）、openFDA（`10.1093/jamia/ocv153`）、Reactome（`10.1093/nar/gkaf1223`）、STRING v12.0（`10.1093/nar/gkac1000`）、PubChem（`10.1093/nar/gkae1059`）、RCSB PDB（`CC0 1.0`，`23` 个晶体结构，拦截 `5` 个 `C491A`）、RDKit（`BSD-3-Clause`）、AutoDock-GPU（`be06a135`）、`smina` 与 `OpenMM 8.6.1`。

| 阶段 / 账本记录 | 验证范围 | SHA-256 摘要 |
|---|---|---|
| Track 1 协议（`p3_track1a_live_v3`） | `30` 候选 + `96` 跨家族诱饵（`14` 触发器） | `b04d71bd95caa7c0fe54a3521ddeeda5b172be746dbb0a8f0cf234174647a720` |
| Track 1 结果（`v3`） | `1,094` 条快照（`100% ok`），双次离线比特一致复现 | `00298d1496a079cf86cd438f0e3e2061c280ab044082fc7d4139e65887d1d865` |
| Track 2 校准（`p4_track2_cal_v2`） | `4/4` 门控通过（云端 RTX 4090 `$0.0526`） | `ef536ac40a2b1e05ff55e5b6f1d2794769f87e91b0d4d725226301f5ea9eeee3` |
| Track 2 精修（`p4c_track2_refinement_v1`） | `137` 作业 + `16/16` OpenMM（本地 Tesla P100 `$0.00`） | `e9e9cac2c961f57416292dacbbaeaa8569fff580e1a4704da776371e5526ac23` |

---

*由 **NoHuman Lab** 构建（`1 · 6 · 1` 架构 — 泰国曼谷）· [nohumanlab.com](https://nohumanlab.com/zh/) · `hello@nohumanlab.com` · 浏览 [全部研究档案](https://nohumanlab.com/zh/posts/)*

## 如何引用本技术报告 (NHL-TR-2026-06)

```bibtex
@techreport{nohumanlab2026cs_eureka_zh,
  author      = {{NoHuman Lab}},
  title       = {{预注册五门控防伪发现药物重定位与孟德尔罕见病 3D 结构精修（IN-SILICO ONLY）}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-06},
  year        = {2026},
  month       = dec,
  language    = {zh},
  url         = {https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/}
}
```
