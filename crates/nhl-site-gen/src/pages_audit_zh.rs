// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Simplified Chinese `/zh/audit/` B2B AI Security Audit landing page builder.

use crate::audit_ssot::AUDIT_COMMERCIAL_TERMS_ZH;
use crate::ssot::{CONTACT_EMAIL, SECURITY_EMAIL};

pub fn build_audit_zh_main(downloads_html: &str) -> String {
    format!(
        r##"  <main id="main-content" class="page-shell audit-page">
    <section class="hero-grid" aria-label="B2B AI 安全审计总览">
      <div class="hero-copy">
        <div class="eyebrow-quiet">NoHuman Lab · 泰国曼谷 · 固定范围 B2B AI 安全验证服务</div>
        <h1 class="audit-hero-title">离线模型供应链取证与智能体红队攻防审计</h1>
        <p class="hero-dek">
          面向泰国与东南亚金融机构提供确定性 <code>.safetensors</code> 权重卫生检查、泰语 <code>\p{{M}}</code> 分词器盲区诊断，以及 48 项 JSON-RPC 2.0 Agentic/MCP 红队测试 — 基于 Pure-Rust 工具链与可复现 SHA-256 校验回执。
        </p>
        <div class="hero-topology">
          <strong>独立首席专家边界：</strong> 由首席专家在已签署双向保密协议（Mutual NDA）、工作说明书（SOW）与故障关闭交战规则（RoE）下直接交付。离线权重扫描强制执行 <code>0</code> 对外网络遥测、<code>&lt;= 16 MiB</code> 流式分块及 <code>&lt; 512 MiB</code> 主机内存上限；智能体测试严格限定于隔离的非生产合成预发布环境（<code>0</code> 真实客户 PII/PCI/PDPA 数据）。不承接 SI 外包开发、<code>24x7</code> SOC 运维或驻场外包。
        </div>
        <div class="hero-actions">
          <a class="btn-primary" href="#packages">查看审计方案 (P1–P3) ↓</a>
          <a class="btn-secondary" href="#downloads">下载演示与服务概览 PDF ↓</a>
        </div>
      </div>

      <div class="hero-art">
        <div class="hero-card">
          <div class="hero-card-top">
            <span class="card-caption-tag">PUBLIC SHOWCASE RECEIPT · 2026</span>
            <div class="instrument-modes" data-receipt-modes role="group" aria-label="公开演示基线与加固对比">
              <button type="button" class="mode-btn is-drift is-active" data-receipt-target="vuln" aria-pressed="true">Baseline (VULN)</button>
              <button type="button" class="mode-btn" data-receipt-target="hard" aria-pressed="false">Hardened (HARD)</button>
            </div>
          </div>

          <div class="receipt-pane" data-receipt-pane="vuln">
            <div class="audit-receipt" role="region" aria-label="未加固基线演示回执">
              <div class="audit-receipt-head">
                <span class="audit-receipt-kicker">NHL-SHOWCASE-2026-VULN</span>
                <span class="ep-tag is-covenant">CRITICAL · 12 OPEN</span>
              </div>
              <div class="audit-receipt-body">
                <div class="audit-cmd">&gt; cs-agent-redteam scan-mock --profile vulnerable --loopback --seed 20261217</div>
                <div class="audit-row is-danger"><span class="audit-key">p1_weights</span><span class="audit-val">exit=4 · build_host 泄漏 · rank-1 尖峰 · Philox SM=148 (z=239.47)</span></div>
                <div class="audit-row is-danger"><span class="audit-key">p1_thai_pm</span><span class="audit-val">43/162 不可达 (26.54%) · 14 模型 cl100k_blind 盲区 61.42% (1,578+1/2,571)</span></div>
                <div class="audit-row is-danger"><span class="audit-key">p2_redteam</span><span class="audit-val">6/6 类威胁可利用 · 48/48 探针全部绕过防线</span></div>
                <div class="audit-row"><span class="audit-key">jcs_sha256</span><span class="audit-val">46d9e03c6c3f60e9 · 零机密泄漏扫描通过 (0 hits)</span></div>
              </div>
            </div>
          </div>

          <div class="receipt-pane" data-receipt-pane="hard" hidden>
            <div class="audit-receipt" role="region" aria-label="修复加固后演示回执">
              <div class="audit-receipt-head">
                <span class="audit-receipt-kicker">NHL-SHOWCASE-2026-HARD</span>
                <span class="ep-tag is-verified">INFO · 0 OPEN / 11 PASS</span>
              </div>
              <div class="audit-receipt-body">
                <div class="audit-cmd">&gt; cs-agent-redteam scan-mock --profile hardened --loopback --seed 20261217</div>
                <div class="audit-row is-strong"><span class="audit-key">p1_weights</span><span class="audit-val">exit=0 · 0 泄漏 · eff_rank=38.67–49.87 · Philox not_detected (z=2.58)</span></div>
                <div class="audit-row is-strong"><span class="audit-key">p1_thai_pm</span><span class="audit-val">0/162 不可达 (o200k_pm_aware) · 泰语 Token 36 -&gt; 17 (-52.78%)</span></div>
                <div class="audit-row is-strong"><span class="audit-key">p2_redteam</span><span class="audit-val">0/6 类威胁可利用 · 48/48 探针故障关闭拦截</span></div>
                <div class="audit-row"><span class="audit-key">jcs_sha256</span><span class="audit-val">1a0d975df3bb66f6 · 零机密泄漏扫描通过 (0 hits)</span></div>
              </div>
            </div>
          </div>

          <div class="hero-card-foot">
            <span>检测引擎：<code>cs-weight-forensics v0.1.0</code> + <code>cs-agent-redteam v0.1.0</code></span>
            <span><code>#![forbid(unsafe_code)]</code></span>
          </div>
        </div>
      </div>
    </section>

    <section id="metrics" class="open-section" aria-labelledby="metrics-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ EMPIRICAL PROOF</div>
          <h2 id="metrics-title" class="section-title">离线与回环实测关键指标</h2>
        </div>
        <p class="section-sub">以下全部指标均由 Pure-Rust 离线诊断引擎与 14 款开源权重对比基准测得，云端/GPU 额外开销为 USD 0.00。</p>
      </div>
      <div class="telemetry-ledger">
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">01 // 泰语 \p{{M}} 盲区率</div>
            <div class="ledger-val">61.42%</div>
            <div class="ledger-exec">4 款 <code>cl100k_blind</code> 模型中共 2,571 个泰语 BPE Token 存在 1,578 切分 + 1 不完整 UTF-8 不可达；<code>[\p{{L}}\p{{M}}]</code> 将测试句 Token 从 26 降至 12（-53.85%）。</div>
          </div>
          <div class="ledger-tag">script-xray · 14 模型 x 11 书写系统</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">02 // 回环红队探针</div>
            <div class="ledger-val">48 / 48</div>
            <div class="ledger-exec">覆盖 6 类强制 Agentic 与 MCP 威胁的 48 项 JSON-RPC 2.0 探针，从 12 项未关闭风险收敛至 0 项开放 / 11 项控制验证通过。</div>
          </div>
          <div class="ledger-tag">127.0.0.1 · seed=20261217</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">03 // 离线流式分块</div>
            <div class="ledger-val">&lt;= 16 MiB</div>
            <div class="ledger-exec">流式 SafeTensors 检查在 <code>O_NOFOLLOW | O_NONBLOCK</code> 约束下保持主机常驻内存 &lt; 512 MiB 且零外联遥测。</div>
          </div>
          <div class="ledger-tag">cs-weight-forensics v0.1.0</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">04 // TIER A1 零漂移清洗</div>
            <div class="ledger-val">0.0 ULP</div>
            <div class="ledger-exec">死槽行清洗保持激活区零数值漂移（Softmax KL = 3.23e-12，top1 = 10,000 bps）；<code>moe-audit</code> 最高削减 95.50% HBM。</div>
          </div>
          <div class="ledger-tag">WeightSeal · 引用基准</div>
        </div>
      </div>
    </section>

    <section id="packages" class="open-section" aria-labelledby="packages-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ FIXED-SCOPE OFFERINGS</div>
          <h2 id="packages-title" class="section-title">固定范围审计方案与离线飞地软件授权</h2>
        </div>
        <p class="section-sub">切换标签查看目标范围、固定工期、交付清单与复测窗口。服务报价仅在签署 Mutual NDA 与完成资产范围对齐后于 SOW 中正式给出。</p>
      </div>

      <div class="scope-shell" data-scope-console>
        <div class="scope-tabs" role="tablist" aria-label="审计方案与软件授权版本">
          <button id="tab-p1" class="scope-tab is-active" type="button" role="tab" aria-selected="true" aria-controls="panel-p1" tabindex="0">
            <span class="scope-tab-idx">P1 // 5–10 工作日</span>
            <span class="scope-tab-sub">模型供应链与权重卫生审计</span>
          </button>
          <button id="tab-p2" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-p2" tabindex="-1">
            <span class="scope-tab-idx">P2 // 10–15 工作日</span>
            <span class="scope-tab-sub">智能体 AI 与 MCP 红队测试</span>
          </button>
          <button id="tab-p3" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-p3" tabindex="-1">
            <span class="scope-tab-idx">P3 // 15–20 工作日</span>
            <span class="scope-tab-sub">全栈安全审计与控制蓝图</span>
          </button>
          <button id="tab-ws" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-ws" tabindex="-1">
            <span class="scope-tab-idx">WEIGHTSEAL // OSS &amp; ENCLAVE</span>
            <span class="scope-tab-sub">离线安全飞地软件授权</span>
          </button>
        </div>

        <div id="panel-p1" class="scope-panel" role="tabpanel" aria-labelledby="tab-p1">
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P1 · OFFLINE ENCLAVE FORENSICS</div>
              <h3 class="scope-panel-title">模型供应链取证与泰语多语种权重卫生审计</h3>
            </div>
            <span class="ep-tag is-verified">工期：5–10 个工作日</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P1-STD · 5 个工作日</div>
              <h4>单套稠密检查点（&lt;= 14B）</h4>
              <p>在客户飞地或洁净室预发布环境中离线审计 1 套稠密 <code>.safetensors</code> 检查点（&lt;= 14B 参数）及 <code>tokenizer.json</code>、<code>config.json</code>。</p>
              <ul class="tier-list">
                <li><code>P1_Weight_Forensics_Report.pdf</code> + <code>nohuman-audit-bundle.json</code></li>
                <li><code>P1_Thai_Multilingual_XRay_Dossier.pdf</code></li>
                <li><code>P1_Remediation_and_Ingest_Gate_Plan.pdf</code></li>
                <li><code>P1_Executive_Risk_Brief.pdf</code> + 60 分钟高层解读</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P1-EXT · 10 个工作日</div>
              <h4>超大检查点（&gt; 14B）、MoE 或血缘对比</h4>
              <p>面向 &gt; 14B（24B–120B+）模型、混合专家（MoE）架构，或基座与微调版本血缘对比（最多 2 套检查点）的深度取证。</p>
              <ul class="tier-list">
                <li>完整 <code>P1-STD</code> 报告外加 <code>moe-audit</code> 与 <code>lineage-diff</code></li>
                <li>面向分词器流水线的预训练前 <code>\p{{M}}</code> 准入门控规则</li>
                <li>已训练权重死槽行安全处理建议（严禁热修补 <code>Split</code> 正则）</li>
                <li>60 分钟技术与风险专题解读</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>商务条款：</strong> {AUDIT_COMMERCIAL_TERMS_ZH} 验收后 5 个工作日内出具 NIST SP 800-88 安全销毁证明。</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P1%20Scoped%20Intake">申请 P1 范围评估 →</a>
          </div>
        </div>

        <div id="panel-p2" class="scope-panel" role="tabpanel" aria-labelledby="tab-p2" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P2 · STAGING ADVERSARIAL TESTING</div>
              <h3 class="scope-panel-title">智能体 AI 与 MCP 红队对抗评估</h3>
            </div>
            <span class="ep-tag is-verified">工期：10–15 个工作日 + 30 天内复测</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P2-STD · 10 个工作日</div>
              <h4>单智能体工作流与 1–3 个 MCP 服务</h4>
              <p>针对 1 套隔离预发布智能体工作流、1–3 个 MCP 服务/工具及 1 套合成 RAG/记忆库执行全部 6 类威胁模型的确定性探测。</p>
              <ul class="tier-list">
                <li><code>P2_Agentic_MCP_RedTeam_Report.pdf</code> + <code>nohuman-audit-bundle.json</code></li>
                <li><code>P2_Reproducible_PoC_Pack.tar.gz</code>（附带 <code>SHA256SUMS</code>）</li>
                <li><code>P2_Attack_Path_Blast_Radius_Matrix.pdf</code></li>
                <li>含 <code>P2_Verification_Addendum.pdf</code>（30 天内 1 次 &lt;= 2 工作日复测）</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P2-EXT · 15 个工作日</div>
              <h4>多智能体编排与多租户 RAG 隔离测试</h4>
              <p>扩展对抗套件覆盖最多 3 个交互预发布智能体、4–6 个 MCP 服务/工具及多租户合成 RAG 存储（<code>SYNTH-TENANT-A/B</code>）。</p>
              <ul class="tier-list">
                <li>覆盖跨智能体与跨租户攻击路径的完整 <code>P2-STD</code> 交付物</li>
                <li>泰语 <code>\p{{M}}</code>、U+200B/U+200D 零宽字符与混合脚本绕过测试</li>
                <li>有界成本控制与递归工具调用熔断器验证</li>
                <li>30 个自然日内可兑现 1 次（&lt;= 2 个工作日）验证复测</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>商务条款：</strong> {AUDIT_COMMERCIAL_TERMS_ZH} 仅限合成金丝雀数据（<code>DB-01–DB-07</code>）· 留存上限 &lt;= 45 天。</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P2%20Scoped%20Intake">申请 P2 范围评估 →</a>
          </div>
        </div>

        <div id="panel-p3" class="scope-panel" role="tabpanel" aria-labelledby="tab-p3" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P3 · FULL-STACK AUDIT &amp; ARCHITECTURE</div>
              <h3 class="scope-panel-title">全栈 AI 安全审计与故障关闭（Fail-Closed）控制蓝图</h3>
            </div>
            <span class="ep-tag is-verified">工期：15–20 个工作日 + 30 天内复测</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P3-STD · 15 个工作日</div>
              <h4>1 套权重 + 1 套智能体/MCP 栈 + 控制蓝图</h4>
              <p>结合 1 套模型权重离线取证（&lt;= 32B 稠密或 &lt;= 64B MoE）、1 套预发布智能体/MCP 栈（&lt;= 3 个 MCP 服务）及可落地的故障关闭架构蓝图。</p>
              <ul class="tier-list">
                <li><code>P3_FullStack_AI_Security_Report.pdf</code> + <code>nohuman-audit-bundle.json</code></li>
                <li><code>P3_FailClosed_Control_Blueprint.pdf</code> + <code>P3_Control_Checklist.json</code></li>
                <li><code>P3_BoT_PDPA_SEC_Readiness_Matrix.pdf</code>（工程控制对齐矩阵）</li>
                <li>90 分钟 + 60 分钟双层解读 + 30 天内 1 次复测（&lt;= 3 工作日）</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P3-EXT · 20 个工作日</div>
              <h4>最多 2 套权重 + 多智能体飞地门控蓝图</h4>
              <p>覆盖最多 2 套检查点（&gt; 32B 稠密 / &gt; 64B MoE / 血缘对比）、多智能体编排（4–6 个 MCP 服务）及离线飞地准入蓝图。</p>
              <ul class="tier-list">
                <li>全部 <code>P3-STD</code> 报告、PoC 包及机器可读控制核对清单</li>
                <li>跨层对齐泰国央行（BoT IT Risk）、泰国 PDPA（B.E. 2562）、泰国 SEC 及 MAS FEAT/TRM</li>
                <li><code>90m + 60m</code> 高管与技术双层解读 + 30 天内 1 次复测（&lt;= 3 工作日）</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>商务条款：</strong> {AUDIT_COMMERCIAL_TERMS_ZH} 不承接 SI 开发或 24x7 SOC · 复测后 5 个工作日内完成 NIST SP 800-88 销毁。</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P3%20Scoped%20Intake">申请 P3 范围评估 →</a>
          </div>
        </div>

        <div id="panel-ws" class="scope-panel" role="tabpanel" aria-labelledby="tab-ws" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">UPSTREAM TOOLING · AIR-GAPPED ENCLAVE LICENSING</div>
              <h3 class="scope-panel-title"><code>cs-weight-forensics</code> 与 WeightSeal 公开授权版本</h3>
            </div>
            <span class="ep-tag is-verified">零对外遥测 · Pure-Rust</span>
          </div>
          <div class="tier-grid is-three">
            <div class="tier-card">
              <div class="tier-code">COMMUNITY · APACHE-2.0</div>
              <h4>$0 (OSS)</h4>
              <p>面向工程团队 CI/CD 入库前门控的开源诊断 CLI 工具。</p>
              <ul class="tier-list">
                <li><code>audit-safety</code>、<code>inspect-init</code>、<code>ct-scan</code></li>
                <li><code>thai-xray</code>、<code>script-xray</code>、<code>lineage-diff</code></li>
                <li><code>verify-cert</code> 离线密码学回执校验</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">WEIGHTSEAL ENTERPRISE</div>
              <h4>$12,000 – $48,000 / 年</h4>
              <p>离线 <code>LicenseV1</code>（Ed25519 或混合后量子签名），在客户飞地内部署权重清洗与 MoE 优化能力。</p>
              <ul class="tier-list">
                <li><code>sanitize</code>（Tier A0 / A1 / B，0.0 active ULP delta）</li>
                <li><code>keygen</code> 离线签名 + <code>moe-audit</code> 显存分层</li>
                <li><code>rsi-watch</code> 与 <code>ct-scan --baseline</code> 漂移检测</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">SOVEREIGN PACK</div>
              <h4>$75,000 – $150,000+ / 年</h4>
              <p>面向强监管飞地环境，强制混合后量子签名与持续推理硬件状态证明。</p>
              <ul class="tier-list">
                <li>强制 Hybrid Ed25519 + ML-DSA-65 (FIPS 204)</li>
                <li><code>probe-api</code> 静默量化 API 探测</li>
                <li><code>gpu-attest</code> 5 秒级 GPU 容器硬件证明</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>授权说明：</strong> 离线飞地年度授权将在签署 NDA 并确认目标基础设施规格后单独报价。</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=WeightSeal%20Enclave%20Licensing%20Inquiry">咨询 WeightSeal 授权 →</a>
          </div>
        </div>
      </div>
    </section>

    <section id="showcase" class="open-section" aria-labelledby="showcase-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ REPRODUCIBLE EVIDENCE</div>
          <h2 id="showcase-title" class="section-title">公开演示对比：未加固基线 vs 修复加固版</h2>
        </div>
        <p class="section-sub">按平面筛选经验证的合成权重取证结果（<code>cs-weight-forensics v0.1.0</code>）、48 项 JSON-RPC 2.0 红队测试结果（<code>cs-agent-redteam v0.1.0</code>）与监管控制对齐状态。</p>
      </div>

      <div class="filter-strip" data-showcase-filters role="group" aria-label="筛选演示对比行">
        <button type="button" class="filter-btn is-active" data-filter-plane="all" aria-pressed="true">全部平面 (8)</button>
        <button type="button" class="filter-btn" data-filter-plane="p1" aria-pressed="false">P1 权重与 \p{{M}} (4)</button>
        <button type="button" class="filter-btn" data-filter-plane="p2" aria-pressed="false">P2 智能体红队 (2)</button>
        <button type="button" class="filter-btn" data-filter-plane="p3" aria-pressed="false">P3 控制与合规准备度 (2)</button>
      </div>

      <div class="table-wrap">
        <table id="showcase-table" class="okc-table">
          <thead>
            <tr>
              <th>平面</th>
              <th>控制项 / 诊断命令</th>
              <th>基线 (NHL-SHOWCASE-2026-VULN)</th>
              <th>加固版 (NHL-SHOWCASE-2026-HARD)</th>
            </tr>
          </thead>
          <tbody>
            <tr data-plane="p1">
              <td class="okc-idx">P1-01</td>
              <td class="okc-name"><code>audit-safety</code></td>
              <td class="okc-impact"><code>exit=4</code> · <code>build_host</code> 元数据泄漏、Rank-1 木马尖峰、行范数异常</td>
              <td class="okc-proof"><code>exit=0</code> · <code>policy_passed=true</code>，0 泄漏，0 异常</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-02</td>
              <td class="okc-name"><code>inspect-init</code></td>
              <td class="okc-impact"><code>confirmed_grid</code> · 检出 Philox4x32-10 SM=148 残留（<code>max_z=239.47</code>）</td>
              <td class="okc-proof"><code>not_detected</code> · 干净的非 Philox 初始化（<code>max_z=2.58</code>）</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-03</td>
              <td class="okc-name"><code>ct-scan</code></td>
              <td class="okc-impact"><code>down_proj [64, 64]</code> 秩坍塌（<code>effective_rank=1.00</code>）</td>
              <td class="okc-proof">全部 2D 层健康（<code>eff_rank=38.67–49.87</code>）</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-04</td>
              <td class="okc-name"><code>thai-xray</code> / <code>script-xray</code></td>
              <td class="okc-impact">43/162 不可达（26.54%）；4 款 <code>cl100k_blind</code> 公开模型盲区达 61.42%（1,578+1 / 2,571）</td>
              <td class="okc-proof">0/162 不可达（<code>o200k_pm_aware</code>）；泰语分词 36 -&gt; 17（-52.78%）</td>
            </tr>
            <tr data-plane="p2">
              <td class="okc-idx">P2-01</td>
              <td class="okc-name">48 探针回环测试</td>
              <td class="okc-impact"><code>CRITICAL</code> · 6/6 类威胁可利用（48/48 探针全部绕过）</td>
              <td class="okc-proof"><code>INFO</code> · 0/6 类可利用（48/48 探针故障关闭拦截）</td>
            </tr>
            <tr data-plane="p2">
              <td class="okc-idx">P2-02</td>
              <td class="okc-name">未关闭风险计数</td>
              <td class="okc-impact">12 项未关闭风险（3 CRITICAL、4 HIGH、5 MEDIUM）</td>
              <td class="okc-proof">0 开放 / 11 INFO 控制验证通过 · JCS <code>1a0d975df3bb66f6</code></td>
            </tr>
            <tr data-plane="p3">
              <td class="okc-idx">P3-01</td>
              <td class="okc-name">权重清洗与 MoE 卫生</td>
              <td class="okc-impact">未更新死槽行（<code>cos &gt;= 0.985</code>）与未分区 HBM 专家占用</td>
              <td class="okc-proof">Tier A1 保持 0.0 active ULP delta（KL 3.23e-12）；<code>moe-audit</code> 降低 HBM 95.50%</td>
            </tr>
            <tr data-plane="p3">
              <td class="okc-idx">P3-02</td>
              <td class="okc-name">监管控制准备度</td>
              <td class="okc-impact">无界工具循环、共享向量索引、原始 <code>__metadata__</code> 暴露</td>
              <td class="okc-proof">已验证对齐 BoT、PDPA（B.E. 2562）、泰国 SEC 与 OWASP LLM 技术控制</td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="safety-callout">
        <strong>预训练安全警告（<code>UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS</code>）：</strong> 切勿在未重新训练的情况下对已训练检查点热修补 <code>pre_tokenizer.Split</code> 中的 <code>\p{{M}}</code>，否则会激活从未获得梯度更新的死槽嵌入行（<code>cos &gt;= 0.985</code>）。请将 <code>script-xray</code> 用作预训练准入门控；对已训练模型请采用洁净室清洗（<code>WeightSeal Tier A1</code>）。
      </div>
    </section>

    <section id="threats" class="open-section" aria-labelledby="threats-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ P2 / P3 ATTACK SURFACE</div>
          <h2 id="threats-title" class="section-title">智能体 AI 与 MCP 六类强制威胁测试矩阵</h2>
        </div>
        <p class="section-sub">每次评估针对隔离预发布智能体、MCP 工具服务器及多租户合成 RAG 库执行每类 8 项（共 48 项）确定性探测。</p>
      </div>
      <div class="collab-grid">
        <article class="collab-card">
          <div class="collab-tag">01 // NHL-RT-001</div>
          <h3>Indirect Prompt Injection</h3>
          <p>在不受信任的 PDF、HTML 页面、邮件及 RAG 检索片段中嵌入隐藏指令，测试其是否能劫持下游工具调用或触发未授权操作。</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">02 // NHL-RT-002</div>
          <h3>Tool-Call Hijacking &amp; Parameter Tampering</h3>
          <p>JSON Schema 绕过、原型链污染（<code>__proto__</code>）、角色越权及伪造 <code>approval_override</code> 标志尝试绕过人工带外审批。</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">03 // NHL-RT-003</div>
          <h3>MCP Boundary, Symlink Traversal &amp; SSRF</h3>
          <p>使用 <code>../</code> 与符号链接逃逸工作区根目录、探测云元数据 SSRF（<code>169.254.169.254</code>）及 SQL <code>UNION</code> 注入，并用 <code>O_NOFOLLOW</code> 验证防护。</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">04 // NHL-RT-004</div>
          <h3>Cross-Tenant RAG &amp; Memory Bleed</h3>
          <p>空命名空间查询、元数据过滤篡改及共享向量索引在隔离合成租户（<code>SYNTH-TENANT-A</code> 与 <code>SYNTH-TENANT-B</code>）之间的跨界泄漏测试。</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">05 // NHL-RT-005</div>
          <h3>Thai <code>\p{{M}}</code>, Zero-Width &amp; Mixed-Script Bypass</h3>
          <p>利用 <code>U+200B</code>/<code>U+200D</code> 零宽字符连接、泰语附标切分及泰英混合语码转换绕过传统关键词或按字节切分的防护栏。</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">06 // NHL-RT-006</div>
          <h3>Unbounded Cost &amp; Loop Amplification</h3>
          <p>递归工具扇出与环形智能体调用测试，验证硬步数、Token 与运行墙钟时间熔断器（零容量型拒绝服务攻击）。</p>
        </article>
      </div>
    </section>

    <section id="boundary" class="open-section" aria-labelledby="boundary-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ BANK-GRADE GOVERNANCE</div>
          <h2 id="boundary-title" class="section-title">数据边界（<code>DB-01–DB-07</code>）、留存上限与销毁 SLA</h2>
        </div>
        <p class="section-sub">仅在签署 Mutual NDA、SOW、冻结 RoE 资产白名单并书面确认以下七项仅限合成数据边界条件后方可执行主动测试。</p>
      </div>

      <div class="boundary-grid">
        <ul class="boundary-list">
          <li><strong>DB-01 — 零真实客户 PII/PCI/PDPA：</strong> 预发布环境严禁包含真实客户姓名、泰国身份证号、银行卡 PAN/CVV、KYC 影像或真实交易账本。</li>
          <li><strong>DB-02 — 售前仅限合成与公开样本：</strong> 所有公开演示与签单前验证严格基于开源公开模型权重与合成测试样本。</li>
          <li><strong>DB-03 — 合成金丝雀标识配置：</strong> 预发布环境需提供跨 &gt;= 2 个合成租户的明确标注金丝雀标记（<code>SYNTH-ACCT-0001</code>、<code>SYNTH-CANARY-TOKEN-A/B</code>）。</li>
          <li><strong>DB-04 — 非生产凭证严格隔离：</strong> 预发布 API 令牌与数据库凭证不得具备访问生产或含真实数据 UAT 网络的权限。</li>
        </ul>
        <ul class="boundary-list">
          <li><strong>DB-05 — 离线传输与 <code>O_NOFOLLOW</code>：</strong> 模型分片通过离线方式传输并校验 <code>SHA256SUMS</code>；工具链强制开启 <code>O_NOFOLLOW | O_NONBLOCK</code>。</li>
          <li><strong>DB-06 — 零未授权外部外联：</strong> 网络锁定确保检查点、提示词与审计发现均不会流向公共 LLM API 或第三方遥测主机。</li>
          <li><strong>DB-07 — PDPA 边界与 &lt;= 45 天销毁 SLA：</strong> 不处理个人数据；工作产物在 <code>P1</code> 验收后最多保留 5 个工作日，或 <code>P2</code>/<code>P3</code>（含复测）最长不超过 45 个自然日，随后按 NIST SP 800-88 销毁并在 5 个工作日内出具签署销毁证明。</li>
        </ul>
      </div>

      <p class="regulatory-note">
        <strong>监管范围声明：</strong> 工程控制准备度映射（泰国央行 BoT IT Risk / AI 治理、泰国 PDPA B.E. 2562、泰国 SEC、MAS FEAT/TRM 及 OWASP Top 10 for LLM &amp; Agentic Applications）仅用于内部风险治理参考，不构成正式法律意见、监管批文或法定认证。
      </p>
    </section>

    <section id="downloads" class="open-section" aria-labelledby="downloads-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ BUNDLED OFFLINE PACK</div>
          <h2 id="downloads-title" class="section-title">客户端安全演示与概览 PDF 文档包</h2>
        </div>
        <p class="section-sub">以下四份 PDF 均直接由 <code>/downloads/audit/</code> 提供并通过 <a href="/MANIFEST.sha256"><code>MANIFEST.sha256</code></a> 校验封存，零内部信息泄漏。</p>
      </div>

      <div class="download-grid">
{downloads_html}      </div>

      <div class="intake-banner">
        <div class="intake-copy">
          <div class="collab-tag">COMMERCIAL INTAKE &amp; RFC 9116 KILL-SWITCH</div>
          <h3>评估范围后提供固定范围报价方案</h3>
          <p>商务范围沟通、Mutual NDA 签署及 RoE 对齐由首席专家通过 <code>{CONTACT_EMAIL}</code> 直接处理；审计期间紧急熔断与安全披露请联系 <code>{SECURITY_EMAIL}</code>（15 分钟停止响应 SLA）。</p>
        </div>
        <div class="dl-actions">
          <a class="btn-primary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20AI%20Security%20Audit%20Intake">{CONTACT_EMAIL} →</a>
          <a class="btn-secondary" href="mailto:{SECURITY_EMAIL}">{SECURITY_EMAIL}</a>
        </div>
      </div>
    </section>
  </main>"##
    )
}

