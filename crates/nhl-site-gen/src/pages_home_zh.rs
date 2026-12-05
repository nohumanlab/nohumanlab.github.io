// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Simplified Chinese home page markup (`/zh/`) with Strict Zero-Inline CSP and zero-CLS dimensions.

use crate::pages_home::{
    build_99pct_thesis_section, build_audit_receipt, build_bif_hud_html,
    build_collab_scope_section, build_rsi_trajectory_table, INVERSION_TWIN_HTML,
};
use crate::pages_horizons::build_horizons_section;
use crate::posts_catalog::{build_home_dossier_strip, POST_02_ZH_PATH};
use crate::ssot::{
    html_text_with_nbsp, BENCH_DFLASH2_LAT_CUT_PCT, BENCH_DFLASH2_MERGE_SPEEDUP,
    BENCH_DFLASH2_SPEEDUP, BENCH_GATE_TAG, BENCH_H200_PROOF, BENCH_LEAN_PROVED_PCT,
    BENCH_LEAN_TAG, BENCH_MOE_LAT_CUT_PCT, BENCH_REPO_URL, BENCH_SCOPE_MOE, BENCH_SCOPE_VRAM_M,
    BENCH_SM90_TAG, BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_ABS, BENCH_VRAM_CUT_PCT, BENCH_VRAM_TAG,
    BIF_ZH, GITHUB_ORG_URL, LAB_LOCATION_ZH, LAB_MINDS_ZH, SECTORS_ZH, SGLANG_PR_55424_TAG,
    SGLANG_PR_55424_URL, SGLANG_PR_55476_TAG, SGLANG_PR_55476_URL, WASM_ASSET_PATH,
};
use crate::svg_assets::{
    gauge_3_svg, gauge_4_svg, GAUGE_1_SVG, GAUGE_2_SVG, SCHEMATIC_LOOP_SVG, SCHEMATIC_SIEVE_SVG,
    SCHEMATIC_SIM_SVG,
};

pub(crate) fn build_home_zh_main() -> String {
    let g3 = gauge_3_svg();
    let g4 = gauge_4_svg();
    let horizons_html = build_horizons_section("zh-Hans");
    let audit_receipt = build_audit_receipt("zh-Hans");
    let s3_code = html_text_with_nbsp(SECTORS_ZH[2].code);
    let s3_href = SECTORS_ZH[2].href;
    let bif_hud_html = build_bif_hud_html(&BIF_ZH);
    let rsi_trajectory_table = build_rsi_trajectory_table("zh-Hans");
    let dossier_strip = build_home_dossier_strip("zh-Hans");
    let thesis_99_html = build_99pct_thesis_section("zh-Hans");
    let collab_scope = build_collab_scope_section("zh-Hans");

    format!(
        r##"  <main id="main-content" class="page-shell">
    <section class="hero-grid" aria-label="主权信条与结果强制仪表盘">
      <div class="hero-copy">
        <div class="eyebrow-quiet">NoHuman Lab · {LAB_LOCATION_ZH} · Bounded Recursive Self-Improvement</div>
        <p class="hero-display" data-terminal-creed data-terminal-trigger="load" data-lead="We do not predict the future." data-strong="We author it." title="点击重播终端打字效果"><span class="creed-ghost"><span class="creed-prompt" aria-hidden="true">&gt; </span>We do not predict the future. <strong>We author it.</strong></span><span class="creed-live" aria-hidden="true"></span></p>
        <h1 class="hero-sub-motto">我们不预测未来，我们执笔未来。</h1>
        <p class="hero-dek">
          将自主代码与 GPU 算子演进锁定于分权裸金属硅片实测与 Lean 4 (--trust=0) 形式化验证之后——在 Hopper SM90 上实现 1.01 PF/s 有效算力与 -39% 临时显存开销，彻底杜绝奖励劫持。
        </p>
        <p class="hero-topology">
          <strong>{LAB_LOCATION_ZH} · 1 · 6 · 1 实验室拓扑：</strong>由 <strong>1 位人类首席架构师</strong>（把控研究方向并持有离线 Ed25519 签名密钥）、<strong>{LAB_MINDS_ZH}</strong>（2 个核心皮层 + 4 个硬件隔离专项卡匣，覆盖 GPU 算子、对抗质检、深度研究与宿主机运维）以及 <strong>1 座分权现实验证引擎（<code>Rehoboam</code> — Split-Trust Reality Engine）</strong> 协同运转——该确定性引擎独立于智能体权限之外，仅依据裸金属硅片实测与 <code>Lean 4 (--trust=0)</code> 证明裁决结果。 <a class="hero-topology-link" href="/zh/chronicle/#why-nohuman">V-Prism 标识拓扑（1 · 6 · 1） →</a>
        </p>
        <div class="hero-actions">
          <a class="btn-primary" href="#research">查看实证案例 #01 ↓</a>
          <a class="btn-secondary" href="#open-source">CTO 技术审计证据 →</a>
        </div>
      </div>

      <div class="hero-art">
        <div id="hero-card-box" class="hero-card">
          <div class="hero-card-top">
            <span class="card-caption-tag">REHOBOAM · WASM</span>
            <div class="instrument-modes" role="group" aria-label="切换 Rehoboam 门控模式">
              <button id="mode-drift" class="mode-btn is-drift" type="button" aria-pressed="false">Unchecked</button>
              <button id="mode-enforce" class="mode-btn is-active" type="button" aria-pressed="true">Enforced</button>
            </div>
          </div>

          <div class="ring-stage">
            <canvas id="rehoboam-canvas" tabindex="0" role="button" data-wasm-src="{WASM_ASSET_PATH}" aria-label="Rehoboam 结果强制仪表环。按 Enter 或 Space 切换模式，按方向键切换扇区。"></canvas>
            <noscript>
              <img class="noscript-img" src="/assets/og-card.svg" width="1200" height="630" alt="NoHuman Lab 结果强制架构图"/>
            </noscript>
          </div>

          <div class="sector-mobile-strip" role="group" aria-label="扇区遥测选择">
            <button class="sector-chip" type="button" data-sector-idx="0" aria-pressed="false">01 · 离线推演</button>
            <button class="sector-chip" type="button" data-sector-idx="1" aria-pressed="false">02 · 宪章锁死</button>
            <button class="sector-chip is-selected" type="button" data-sector-idx="2" aria-pressed="true">03 · 硅片实测</button>
            <button class="sector-chip" type="button" data-sector-idx="3" aria-pressed="false">04 · 形式证明</button>
          </div>

          <div class="hero-card-foot">
            <span id="sector-readout" aria-live="off">{s3_code}</span>
            <a id="sector-jump-link" class="sector-jump-btn" href="{s3_href}">查看详情 →</a>
          </div>
        </div>
      </div>
    </section>

    <section class="open-section" aria-label="经密码学与硬件实证的核心成果">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">01 · Verified Foundation (Today’s 1%)</div>
          <h2 class="section-title">第一重已验证基石（今日之 1%）— 必要起点，绝非终局</h2>
          <p class="section-sub">单算子预填充吞吐（M=8192）、临时显存削减、形式化证明与洁净室门控是杜绝自欺的 1% 入场券，为下方 99% 五维系统闭环奠定物理基线。</p>
        </div>
      </div>
      <div class="telemetry-ledger">
        <div class="ledger-cell" data-reveal>
          <div>
            <div class="ledger-idx">01 · SM90 算子吞吐</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_SPEEDUP_NUM}" data-count-decimals="2">{BENCH_SPEEDUP_NUM}</span><span class="ledger-unit">×</span></div>
            <div class="ledger-exec">{BENCH_SCOPE_MOE} 对比 Marlin（H200, {BENCH_SCOPE_VRAM_M}）</div>
          </div>
          {GAUGE_1_SVG}
          <div class="ledger-tag">{BENCH_SM90_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d1" data-reveal>
          <div>
            <div class="ledger-idx">02 · 临时显存降耗</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_VRAM_CUT_ABS}" data-count-prefix="-" data-count-decimals="1">-{BENCH_VRAM_CUT_ABS}</span><span class="ledger-unit">%</span></div>
            <div class="ledger-exec">MoE 峰值临时显存削减（{BENCH_SCOPE_VRAM_M}）</div>
          </div>
          {GAUGE_2_SVG}
          <div class="ledger-tag">{BENCH_VRAM_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d2" data-reveal>
          <div>
            <div class="ledger-idx">03 · 零盲目信任</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_LEAN_PROVED_PCT}" data-count-decimals="0">{BENCH_LEAN_PROVED_PCT}</span><span class="ledger-unit">%</span></div>
            <div class="ledger-exec">形式化数学实证 — 零臆测</div>
          </div>
          {g3}
          <div class="ledger-tag">{BENCH_LEAN_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d3" data-reveal>
          <div>
            <div class="ledger-idx">04 · 线上回归拦截</div>
            <div class="ledger-val"><span class="ledger-num">10</span><span class="ledger-slash">/</span><span class="ledger-num">10</span></div>
            <div class="ledger-exec">上线前截获全部 AI 虚假加速与漏洞</div>
          </div>
          {g4}
          <div class="ledger-tag">{BENCH_GATE_TAG}</div>
        </div>
      </div>
    </section>

    <section id="pipeline-trace" class="open-section" aria-label="交互式轨迹风险模拟器">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">02 · Interactive Risk Simulator</div>
          <h2 class="section-title">当 AI 缺乏独立结果门控直接上线时，会发生什么</h2>
        </div>
        <div class="instrument-modes" role="group" aria-label="切换轨迹门控模式">
          <button id="gate-open-btn" class="mode-btn is-drift" type="button" aria-pressed="false">Unchecked</button>
          <button id="gate-lock-btn" class="mode-btn is-active" type="button" aria-pressed="true">Enforced</button>
        </div>
      </div>
{bif_hud_html}
      <div class="bifurcation-stage reveal-d2" data-reveal>
        <canvas id="bifurcation-canvas" tabindex="0" role="button" aria-label="交互式轨迹分叉风险模拟器。按 Enter 或 Space 切换门控状态。"></canvas>
      </div>
    </section>

    <section id="capabilities" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">03 · Bounded Recursive Self-Improvement</div>
          <h2 class="section-title">分权闭环如何在零奖励劫持下复利演进</h2>
          <p class="section-sub">无边界自我改进智能体极易为实验室假象优化并操纵评测指标。我们的闭环将验证器完全隔离在裸金属硅片与 Lean 4 之上，从被拦截分支中抢救帕累托垫脚石，并在进入下一代前清除漂移代码。</p>
        </div>
      </div>
      <div class="ledger-grid-3">
        <div class="instrument-card" data-reveal>
          <div class="inst-head"><span>01 · Mutate &amp; Pre-Sim</span><span>Offline Worlds</span></div>
          <div class="inst-schematic">{SCHEMATIC_SIM_SVG}</div>
          <div class="inst-foot">
            <h3>提出候选并预剪枝失败分支</h3>
            <p class="inst-caption">在触碰真实集群前，先搜索候选算子并运行反事实事前推演，淘汰高危方案。</p>
          </div>
        </div>
        <div class="instrument-card reveal-d2" data-reveal>
          <div class="inst-head"><span>02 · Split-Trust Sieve</span><span>Lean 4 + H200</span></div>
          <div class="inst-schematic">{SCHEMATIC_SIEVE_SVG}</div>
          <div class="inst-foot">
            <h3>验证器完全隔离于 AI 权限之外</h3>
            <p class="inst-caption">将硅片物理实测与 Lean 4 (--trust=0) 门控锁死在外部，彻底封堵智能体篡改评分通道。</p>
          </div>
        </div>
        <div class="instrument-card reveal-d4" data-reveal>
          <div class="inst-head"><span>03 · Compound Loop</span><span>Pareto + Purge</span></div>
          <div class="inst-schematic">{SCHEMATIC_LOOP_SVG}</div>
          <div class="inst-foot">
            <h3>抢救帕累托垫脚石并向下一代复利</h3>
            <p class="inst-caption">从被拒方案中提取经验证的 -39% 显存优化机制，并在开启新代次前剥离漂移负担。</p>
          </div>
        </div>
      </div>
{rsi_trajectory_table}
    </section>

    <section id="research" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">04 · Case Study #01</div>
          <h2 class="section-title">在上线前以 $0.14 识破 AI 声称的“+28% 虚假加速”</h2>
        </div>
      </div>
      <div class="dossier-split reveal-d1" data-reveal>
        <div class="dossier-meta-pane">
          <div>
            <div class="post-meta">
              <span>2026-11-24</span>
              <span class="badge-intercept">拦截 -12.5% 回归</span>
              <span class="badge-sealed">审计成本：$0.14</span>
            </div>
            <h3>
              <a href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/">我们的结果门控如何以 $0.14 识破 H100 +28% 实验室假象并阻止 H200 线上 -12.5% 倒退</a>
            </h3>
            <p class="dossier-exec-note">即便是前沿 AI 也会针对代理芯片产生过拟合幻觉。我们的独立目标硅片门控在上线前截获了隐藏的 -12.53% 生产降速与 3.0 GiB 显存泄漏。</p>
          </div>
          <div class="dossier-actions">
            <a class="btn-primary" href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/">阅读完整复盘报告 →</a>
            <a class="btn-secondary" href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/">English →</a>
          </div>
        </div>
        <div class="dossier-visual-pane">
          {INVERSION_TWIN_HTML}
          {audit_receipt}
        </div>
      </div>
{dossier_strip}
    </section>

    <section id="open-source" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">05 · 面向 CTO、架构师与技术尽调团队</div>
          <h2 class="section-title">公开可审计的工程与硅片证据</h2>
          <p class="section-sub">硬件遥测日志、PTXAS 寄存器审计记录与 SHA-256 校验清单现已公开——以生产级上游 SGLang 算子标准交付，明确界定基准适用范围，确保零寄存器溢出与确定性对等复现。</p>
        </div>
        <a class="pill-btn" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">github.com/nohumanlab ↗</a>
      </div>
      <table class="okc-table reveal-d1" data-reveal>
        <thead>
          <tr>
            <th>#</th>
            <th>公开代码与产物</th>
            <th>已验证适用范围与收益</th>
            <th>密码学与硬件实证回执</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">01</td>
            <td class="okc-name"><a href="{BENCH_REPO_URL}" target="_blank" rel="noopener noreferrer">hopper-nvfp4-moe-bench ↗</a> <span class="ep-tag is-verified">H200 SM90 · 已验证</span></td>
            <td class="okc-impact">NVFP4 MoE 算子较 Marlin 加速 {BENCH_SPEEDUP_NUM}× · 临时显存 {BENCH_VRAM_CUT_PCT}</td>
            <td class="okc-proof">{BENCH_H200_PROOF}</td>
            <td><a class="pill-btn" href="{POST_02_ZH_PATH}">档案 #02 →</a></td>
          </tr>
          <tr>
            <td class="okc-idx">02</td>
            <td class="okc-name"><a href="{SGLANG_PR_55424_URL}" target="_blank" rel="noopener noreferrer">moe_align &amp; silu_and_mul ↗</a> <span class="ep-tag is-verified">{SGLANG_PR_55424_TAG}</span></td>
            <td class="okc-impact">MoE 算子延迟降低 {BENCH_MOE_LAT_CUT_PCT}（Warp 聚合对齐）</td>
            <td class="okc-proof">SGLang PR #55424 · H200 SXM · max_err = 0.0 · 覆盖全系 MoE 模型</td>
            <td><a class="pill-btn" href="{SGLANG_PR_55424_URL}" target="_blank" rel="noopener noreferrer">PR #55424 ↗</a></td>
          </tr>
          <tr>
            <td class="okc-idx">03</td>
            <td class="okc-name"><a href="{SGLANG_PR_55476_URL}" target="_blank" rel="noopener noreferrer">dflash2-lattice-selector ↗</a> <span class="ep-tag is-verified">{SGLANG_PR_55476_TAG}</span></td>
            <td class="okc-impact">Selector+Walk 降延 {BENCH_DFLASH2_LAT_CUT_PCT}（{BENCH_DFLASH2_SPEEDUP}）· 融合 TP Merge {BENCH_DFLASH2_MERGE_SPEEDUP}</td>
            <td class="okc-proof">SGLang PR #55476 · RTX 4000 Ada SM89（H200 1.14×）· 35/35 CUDA 测试通过</td>
            <td><a class="pill-btn" href="{SGLANG_PR_55476_URL}" target="_blank" rel="noopener noreferrer">PR #55476 ↗</a></td>
          </tr>
        </tbody>
      </table>
    </section>

{thesis_99_html}

{horizons_html}

{collab_scope}

    <section class="sovereign-epigraph" aria-label="实验室主权信条">
      <div class="epigraph-kicker" data-reveal>NoHuman Lab · Sovereign Creed</div>
      <blockquote class="epigraph-quote reveal-d1" data-reveal data-terminal-creed data-terminal-trigger="view" data-lead="We do not predict the future." data-strong="We author it." title="点击重播终端打字效果"><span class="creed-ghost"><span class="creed-prompt" aria-hidden="true">&gt; </span>We do not predict the future. <strong>We author it.</strong></span><span class="creed-live" aria-hidden="true"></span></blockquote>
      <p class="epigraph-sub reveal-d2" data-reveal>我们不预测未来，我们执笔未来。</p>
      <nav class="epigraph-next reveal-d3" data-reveal aria-label="继续阅读经验证的研究专论">
        <a class="btn-primary" href="{POST_02_ZH_PATH}">阅读档案 #02：1.01 PF/s NVFP4 算子（8 分钟） →</a>
        <a class="btn-secondary" href="/zh/posts/">浏览全部研究档案 →</a>
        <a class="btn-secondary" href="/zh/chronicle/">阅读起源与架构纪要（4 分钟） →</a>
        <a class="btn-secondary" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">审计 GitHub 实证代码 ↗</a>
      </nav>
    </section>
  </main>"##
    )
}
