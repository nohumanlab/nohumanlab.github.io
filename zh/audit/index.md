# B2B AI 安全审计与智能体红队测试 | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/zh/audit/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/zh/audit/
- **Alternate Languages:** https://nohumanlab.com/audit/ (en) · https://nohumanlab.com/th/audit/ (th)
- **Updated:** 2026-12-17

- **服务品牌：** NoHuman Lab（`https://nohumanlab.com`）
- **商务接洽：** `hello@nohumanlab.com` · **安全应急 / 熔断开关（Kill-Switch）：** `security@nohumanlab.com`
- **独立首席专家边界：** 由首席专家在已签署双向保密协议（Mutual NDA）、工作说明书（SOW）及故障关闭交战规则（RoE）下直接执行。离线权重扫描强制 `0` 对外遥测、`<= 16 MiB` 流式分块与 `< 512 MiB` 主机常驻内存；Agent/MCP 攻防测试严格限定在隔离的合成预发布环境（`0` 真实客户 PII/PCI/PDPA 数据）。不承接 SI 外包开发、不提供 `24x7` SOC 驻场或人员外包。

## 1. 固定范围安全审计方案（`P1`–`P3`）

在完成需求范围评估并签署双向保密协议（Mutual NDA）后提供固定范围报价方案（SOW 明确交付里程碑，50% 启动 / 50% 验收交付）。

| 方案 | 档位与工期 | 目标范围 | 核心交付物 |
| :--- | :--- | :--- | :--- |
| **P1：模型供应链与权重卫生审计** | `P1-Std`（`5` 个工作日）/ `P1-Ext`（`10` 个工作日） | `.safetensors`（`<= 14B` 标准版；`> 14B` / MoE / 血缘对比扩展版）、`tokenizer.json`、`config.json` | `P1_Weight_Forensics_Report.pdf`、`P1_Thai_Multilingual_XRay_Dossier.pdf`、`P1_Remediation_and_Ingest_Gate_Plan.pdf`、`P1_Executive_Risk_Brief.pdf`、`nohuman-audit-bundle.json`、`60` 分钟高层解读 |
| **P2：智能体 AI 与 MCP 红队测试** | `P2-Std`（`10` 个工作日）/ `P2-Ext`（`15` 个工作日） | `1–3` 个隔离预发布智能体、`1–6` 个 MCP 服务/工具、单/多租户合成 RAG | `P2_Agentic_MCP_RedTeam_Report.pdf`、`P2_Reproducible_PoC_Pack.tar.gz`、`P2_Attack_Path_Blast_Radius_Matrix.pdf`、`nohuman-audit-bundle.json`、`1` 次复测（`30` 天内 `<= 2` 个工作日） |
| **P3：全栈安全审计与故障关闭控制蓝图** | `P3-Std`（`15` 个工作日）/ `P3-Ext`（`20` 个工作日） | `1–2` 个权重检查点 + 智能体/MCP 栈 + 故障关闭运行时蓝图 | `P3_FullStack_AI_Security_Report.pdf`、`P3_FailClosed_Control_Blueprint.pdf` + JSON 清单、`P3_BoT_PDPA_SEC_Readiness_Matrix.pdf`、`90m+60m` 双层解读、`1` 次复测（`30` 天内 `<= 3` 个工作日） |

## 2. 离线安全飞地软件授权（`cs-weight-forensics`）

- **Community（Apache-2.0）：** `$0 (OSS)` — `audit-safety`、`inspect-init`、`ct-scan`、`thai-xray`、`script-xray`、`lineage-diff`、`verify-cert`。
- **WeightSeal Enterprise：** `$12,000 – $48,000 / 年` — 离线 `LicenseV1`（Ed25519 或混合后量子签名），解锁 `sanitize`（Tier A0 / A1 / B，`0.0` active ULP delta）、`keygen`、`moe-audit`、`rsi-watch` 与 `ct-scan --baseline`。
- **Sovereign Pack：** `$75,000 – $150,000+ / 年` — 强制混合 Ed25519 + ML-DSA-65（FIPS 204）签名、`probe-api` 与 `gpu-attest`（`5` 秒 GPU 容器证明）。

## 3. 公开实证基准结果

- **泰语 `\p{M}` 分词器盲区：** 在 `4` 个 `cl100k_blind` 公开模型中发现 `61.42%`（`1,578` 切分 + `1` 不完整 UTF-8 / 共 `2,571` 个泰语 Token）不可达；改用 `[\p{L}\p{M}]` 反事实门控使测试语句 Token 数从 `26 -> 12`（下降 `53.85%`）。合成演示基线成功恢复 `43/162`（`26.54%`，Token 数 `36 -> 17`，下降 `52.78%`）。
- **48 项 JSON-RPC 2.0 回环红队测试：** `NHL-SHOWCASE-2026-VULN`（`CRITICAL`，`12` 项未关闭风险 = `6` P1 + `6` P2，`48/48` 探针绕过）-> `NHL-SHOWCASE-2026-HARD`（`INFO`，`0` 项未关闭风险 / `11` 项验证控制通过，覆盖全部 `6` 类威胁 `48/48` 拦截）。
- **预训练安全警告：** 切勿在已训练完成的权重检查点上直接热修补 `pre_tokenizer.Split` 中的 `\p{M}`（会激活 `cos >= 0.985` 的死槽行）；应将 `script-xray` 用作预训练前门控，或使用 `WeightSeal Tier A1` 洁净室清洗（`0.0` active ULP delta、`Softmax KL = 3.23e-12`，`moe-audit` 最高减少 `95.50%` HBM 显存）。

## 4. 数据边界（`DB-01–DB-07`）与随附 PDF 报告

- **保留期限与安全销毁（NIST SP 800-88）：** 临时工作产物在 `P1` 验收后 `5` 个工作日内销毁，或 `P2`/`P3`（含 `30` 天复测窗口）最长保留不超过 `45` 个自然日，并在 `5` 个工作日内出具签署的 NIST SP 800-88 安全销毁证明。
- **随附客户端安全 PDF 文档：**
  - `https://nohumanlab.com/downloads/audit/01_NoHumanLab_Audit_Overview_EN.pdf` (`104,485` B, `sha256:404a775549dab0c5...`)
  - `https://nohumanlab.com/downloads/audit/02_NoHumanLab_Audit_Overview_TH.pdf` (`124,728` B, `sha256:f86cd4e60f8c8581...`)
  - `https://nohumanlab.com/downloads/audit/NoHumanLab_Showcase_Baseline_Vulnerable_2026.pdf` (`151,548` B, `sha256:802dde59838633f4...`)
  - `https://nohumanlab.com/downloads/audit/NoHumanLab_Showcase_PostRemediation_Hardened_2026.pdf` (`145,214` B, `sha256:c35b651d97028af2...`)
