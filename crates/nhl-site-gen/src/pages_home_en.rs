// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! English home page markup with Strict Zero-Inline CSP and explicit zero-CLS image dimensions.

use crate::pages_home::{
    build_99pct_thesis_section, build_audit_receipt, build_bif_hud_html,
    build_collab_scope_section, build_rsi_trajectory_table, INVERSION_TWIN_HTML,
};
use crate::pages_horizons::build_horizons_section;
use crate::posts_catalog::{build_home_dossier_strip, POST_02_EN_PATH};
use crate::ssot::{
    html_text_with_nbsp, BENCH_DFLASH2_LAT_CUT_PCT, BENCH_DFLASH2_MERGE_SPEEDUP,
    BENCH_DFLASH2_SPEEDUP, BENCH_GATE_TAG, BENCH_H200_PROOF, BENCH_LEAN_PROVED_PCT,
    BENCH_LEAN_TAG, BENCH_MOE_LAT_CUT_PCT, BENCH_REPO_URL, BENCH_SCOPE_MOE, BENCH_SCOPE_VRAM_M,
    BENCH_SM90_TAG, BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_ABS, BENCH_VRAM_CUT_PCT, BENCH_VRAM_TAG,
    BIF_EN, GITHUB_ORG_URL, LAB_LOCATION_EN, LAB_MINDS_EN, SECTORS_EN, SGLANG_PR_55424_TAG,
    SGLANG_PR_55424_URL, SGLANG_PR_55476_TAG, SGLANG_PR_55476_URL, WASM_ASSET_PATH,
};
use crate::svg_assets::{
    gauge_3_svg, gauge_4_svg, GAUGE_1_SVG, GAUGE_2_SVG, SCHEMATIC_LOOP_SVG, SCHEMATIC_SIEVE_SVG,
    SCHEMATIC_SIM_SVG,
};

pub(crate) fn build_home_en_main() -> String {
    let g3 = gauge_3_svg();
    let g4 = gauge_4_svg();
    let horizons_html = build_horizons_section("en");
    let audit_receipt = build_audit_receipt("en");
    let s3_code = html_text_with_nbsp(SECTORS_EN[2].code);
    let s3_href = SECTORS_EN[2].href;
    let bif_hud_html = build_bif_hud_html(&BIF_EN);
    let rsi_trajectory_table = build_rsi_trajectory_table("en");
    let dossier_strip = build_home_dossier_strip("en");
    let thesis_99_html = build_99pct_thesis_section("en");
    let collab_scope = build_collab_scope_section("en");

    format!(
        r##"  <main id="main-content" class="page-shell">
    <section class="hero-grid" aria-label="Sovereign Creed and Outcome Instrument">
      <div class="hero-copy">
        <div class="eyebrow-quiet">NoHuman Lab · {LAB_LOCATION_EN} · Bounded Recursive Self-Improvement</div>
        <h1 class="hero-display" data-terminal-creed data-terminal-trigger="load" data-lead="We do not predict the future." data-strong="We author it." title="Click to replay terminal typing"><span class="creed-ghost"><span class="creed-prompt" aria-hidden="true">&gt; </span>We do not predict the future. <strong>We author it.</strong></span><span class="creed-live" aria-hidden="true"></span></h1>
        <p class="hero-dek">
          Autonomous code and kernel evolution locked behind split-trust silicon and Lean 4 (--trust=0) verifiers — compounding 1.01 PF/s Hopper SM90 speed and -39% scratch VRAM without reward hacking.
        </p>
        <p class="hero-topology">
          <strong>{LAB_LOCATION_EN} · 1 · 6 · 1 Lab Topology:</strong> Operated by <strong>1 Human Principal</strong> (research direction &amp; offline Ed25519 sign-off), <strong>{LAB_MINDS_EN}</strong> (2 core cortexes + 4 hardware-isolated specialist cartridges across GPU kernels, adversarial QA, deep research, and host operations), and <strong>1 Split-Trust Reality Engine (<code>Rehoboam</code>)</strong> — a non-agentic deterministic system enforcing bare-metal silicon and <code>Lean 4 (--trust=0)</code> verification outside agent reach. <a class="hero-topology-link" href="/chronicle/#why-nohuman">V-Prism Mark (1 · 6 · 1) →</a>
        </p>
        <div class="hero-actions">
          <a class="btn-primary" href="#research">Read Case Study #01 ↓</a>
          <a class="btn-secondary" href="#open-source">CTO Technical Audit →</a>
        </div>
      </div>

      <div class="hero-art">
        <div id="hero-card-box" class="hero-card">
          <div class="hero-card-top">
            <span class="card-caption-tag">REHOBOAM · WASM</span>
            <div class="instrument-modes" role="group" aria-label="Rehoboam enforcement mode">
              <button id="mode-drift" class="mode-btn is-drift" type="button" aria-pressed="false">Unchecked</button>
              <button id="mode-enforce" class="mode-btn is-active" type="button" aria-pressed="true">Enforced</button>
            </div>
          </div>

          <div class="ring-stage">
            <canvas id="rehoboam-canvas" tabindex="0" role="button" data-wasm-src="{WASM_ASSET_PATH}" aria-label="Rehoboam outcome enforcement instrument. Press Enter or Space to toggle mode, Arrow keys to switch sector."></canvas>
            <noscript>
              <img class="noscript-img" src="/assets/og-card.svg" width="1200" height="630" alt="NoHuman Lab outcome architecture"/>
            </noscript>
          </div>

          <div class="sector-mobile-strip" role="group" aria-label="Sector Telemetry Selector">
            <button class="sector-chip" type="button" data-sector-idx="0" aria-pressed="false">01 · Simulation</button>
            <button class="sector-chip" type="button" data-sector-idx="1" aria-pressed="false">02 · Governance</button>
            <button class="sector-chip is-selected" type="button" data-sector-idx="2" aria-pressed="true">03 · Execution</button>
            <button class="sector-chip" type="button" data-sector-idx="3" aria-pressed="false">04 · Certainty</button>
          </div>

          <div class="hero-card-foot">
            <span id="sector-readout" aria-live="off">{s3_code}</span>
            <a id="sector-jump-link" class="sector-jump-btn" href="{s3_href}">Inspect →</a>
          </div>
        </div>
      </div>
    </section>

    <section class="open-section" aria-label="Verified Outcomes">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">01 · Verified Foundation (Today’s 1%)</div>
          <h2 class="section-title">Horizon I Point-Proofs — Necessary, Never Sufficient</h2>
          <p class="section-sub">Single-kernel prefill throughput (M=8192), scratch-VRAM reductions, formal proofs, and clean-room gates form our 1% admission ticket against self-deception — anchoring the 99% system architecture below.</p>
        </div>
      </div>
      <div class="telemetry-ledger">
        <div class="ledger-cell" data-reveal>
          <div>
            <div class="ledger-idx">01 · SM90 Kernel Speed</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_SPEEDUP_NUM}" data-count-decimals="2">{BENCH_SPEEDUP_NUM}</span><span class="ledger-unit">×</span></div>
            <div class="ledger-exec">{BENCH_SCOPE_MOE} vs Marlin (H200, {BENCH_SCOPE_VRAM_M})</div>
          </div>
          {GAUGE_1_SVG}
          <div class="ledger-tag">{BENCH_SM90_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d1" data-reveal>
          <div>
            <div class="ledger-idx">02 · Workspace VRAM</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_VRAM_CUT_ABS}" data-count-prefix="-" data-count-decimals="1">-{BENCH_VRAM_CUT_ABS}</span><span class="ledger-unit">%</span></div>
            <div class="ledger-exec">Peak MoE scratch VRAM cut ({BENCH_SCOPE_VRAM_M})</div>
          </div>
          {GAUGE_2_SVG}
          <div class="ledger-tag">{BENCH_VRAM_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d2" data-reveal>
          <div>
            <div class="ledger-idx">03 · Zero Blind Trust</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_LEAN_PROVED_PCT}" data-count-decimals="0">{BENCH_LEAN_PROVED_PCT}</span><span class="ledger-unit">%</span></div>
            <div class="ledger-exec">Mathematically proved — 0 guesswork</div>
          </div>
          {g3}
          <div class="ledger-tag">{BENCH_LEAN_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d3" data-reveal>
          <div>
            <div class="ledger-idx">04 · Risk Shield</div>
            <div class="ledger-val"><span class="ledger-num">10</span><span class="ledger-slash">/</span><span class="ledger-num">10</span></div>
            <div class="ledger-exec">False AI wins caught pre-launch</div>
          </div>
          {g4}
          <div class="ledger-tag">{BENCH_GATE_TAG}</div>
        </div>
      </div>
    </section>

    <section id="pipeline-trace" class="open-section" aria-label="Interactive Trajectory Gate">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">02 · Interactive Risk Simulator</div>
          <h2 class="section-title">What Happens Without an Outcome Gate</h2>
        </div>
        <div class="instrument-modes" role="group" aria-label="Trajectory gate mode">
          <button id="gate-open-btn" class="mode-btn is-drift" type="button" aria-pressed="false">Unchecked</button>
          <button id="gate-lock-btn" class="mode-btn is-active" type="button" aria-pressed="true">Enforced</button>
        </div>
      </div>
{bif_hud_html}
      <div class="bifurcation-stage reveal-d2" data-reveal>
        <canvas id="bifurcation-canvas" tabindex="0" role="button" aria-label="Interactive trajectory bifurcation simulator. Press Enter or Space to toggle outcome gate."></canvas>
      </div>
    </section>

    <section id="capabilities" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">03 · Bounded Recursive Self-Improvement</div>
          <h2 class="section-title">How Split-Trust Loops Compound Without Reward Hacking</h2>
          <p class="section-sub">Unbounded self-improving agents optimize for illusions and game their own tests. Our loop isolates verification on bare silicon and Lean 4, rescues Pareto stepping-stones, and purges drift before each new generation.</p>
        </div>
      </div>
      <div class="ledger-grid-3">
        <div class="instrument-card" data-reveal>
          <div class="inst-head"><span>01 · Mutate &amp; Pre-Sim</span><span>Offline Worlds</span></div>
          <div class="inst-schematic">{SCHEMATIC_SIM_SVG}</div>
          <div class="inst-foot">
            <h3>Propose &amp; Prune Failing Branches</h3>
            <p class="inst-caption">Searches candidate kernels and runs counterfactual pre-mortems before touching live silicon.</p>
          </div>
        </div>
        <div class="instrument-card reveal-d2" data-reveal>
          <div class="inst-head"><span>02 · Split-Trust Sieve</span><span>Lean 4 + H200</span></div>
          <div class="inst-schematic">{SCHEMATIC_SIEVE_SVG}</div>
          <div class="inst-foot">
            <h3>External Verifier Outside AI Reach</h3>
            <p class="inst-caption">Locks hardware physics and Lean 4 (--trust=0) gates outside the agent so it can never game its own metric.</p>
          </div>
        </div>
        <div class="instrument-card reveal-d4" data-reveal>
          <div class="inst-head"><span>03 · Compound Loop</span><span>Pareto + Purge</span></div>
          <div class="inst-schematic">{SCHEMATIC_LOOP_SVG}</div>
          <div class="inst-foot">
            <h3>Rescue Stepping-Stones &amp; Advance</h3>
            <p class="inst-caption">Saves verified mechanisms like -39% scratch VRAM from rejected runs and strips drift before the next generation.</p>
          </div>
        </div>
      </div>
{rsi_trajectory_table}
    </section>

    <section id="research" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">04 · Case Study #01</div>
          <h2 class="section-title">Catching an AI’s “Fake +28% Win” Before Production</h2>
        </div>
      </div>
      <div class="dossier-split reveal-d1" data-reveal>
        <div class="dossier-meta-pane">
          <div>
            <div class="post-meta">
              <span>2026-11-24</span>
              <span class="badge-intercept">Prevented -12.5% Loss</span>
              <span class="badge-sealed">Audit Cost: $0.14</span>
            </div>
            <h3>
              <a href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/">How Our Outcome Gate Rejected an AI’s +28% Lab Claim After Exposing a -12.5% Live Production Regression</a>
            </h3>
            <p class="dossier-exec-note">Even advanced AI optimizes for lab illusions. Our independent hardware gate exposed a hidden -12.53% production slowdown and 3.0 GiB memory leak before deployment.</p>
          </div>
          <div class="dossier-actions">
            <a class="btn-primary" href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/">Read Full Postmortem →</a>
            <a class="btn-secondary" href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/">อ่านภาษาไทย →</a>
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
          <div class="section-kicker">05 · For Your CTO &amp; Engineering Team</div>
          <h2 class="section-title">Publicly Auditable Proofs</h2>
          <p class="section-sub">Hardware telemetry, PTXAS resource logs, and SHA-256 manifests are live today — engineered as production-grade upstream SGLang kernels with explicit benchmark scopes, zero register spills, and kill-switch parity.</p>
        </div>
        <a class="pill-btn" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">github.com/nohumanlab ↗</a>
      </div>
      <table class="okc-table reveal-d1" data-reveal>
        <thead>
          <tr>
            <th>#</th>
            <th>Artifact</th>
            <th>Verified Scope &amp; Impact</th>
            <th>Cryptographic &amp; Hardware Proof</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">01</td>
            <td class="okc-name"><a href="{BENCH_REPO_URL}" target="_blank" rel="noopener noreferrer">hopper-nvfp4-moe-bench ↗</a> <span class="ep-tag is-verified">H200 SM90 · VERIFIED</span></td>
            <td class="okc-impact">{BENCH_SPEEDUP_NUM}× NVFP4 MoE Kernel vs Marlin · {BENCH_VRAM_CUT_PCT} Scratch VRAM</td>
            <td class="okc-proof">{BENCH_H200_PROOF}</td>
            <td><a class="pill-btn" href="{POST_02_EN_PATH}">Dossier #02 →</a></td>
          </tr>
          <tr>
            <td class="okc-idx">02</td>
            <td class="okc-name"><a href="{SGLANG_PR_55424_URL}" target="_blank" rel="noopener noreferrer">moe_align &amp; silu_and_mul ↗</a> <span class="ep-tag is-verified">{SGLANG_PR_55424_TAG}</span></td>
            <td class="okc-impact">-{BENCH_MOE_LAT_CUT_PCT} Kernel Latency (Warp-Aligned MoE Ops)</td>
            <td class="okc-proof">SGLang PR #55424 · H200 SXM · max_err = 0.0 · All MoE Models</td>
            <td><a class="pill-btn" href="{SGLANG_PR_55424_URL}" target="_blank" rel="noopener noreferrer">PR #55424 ↗</a></td>
          </tr>
          <tr>
            <td class="okc-idx">03</td>
            <td class="okc-name"><a href="{SGLANG_PR_55476_URL}" target="_blank" rel="noopener noreferrer">dflash2-lattice-selector ↗</a> <span class="ep-tag is-verified">{SGLANG_PR_55476_TAG}</span></td>
            <td class="okc-impact">-{BENCH_DFLASH2_LAT_CUT_PCT} ({BENCH_DFLASH2_SPEEDUP}) Selector+Walk · {BENCH_DFLASH2_MERGE_SPEEDUP} Fused TP Merge</td>
            <td class="okc-proof">SGLang PR #55476 · RTX 4000 Ada SM89 (1.14× H200) · 35/35 CUDA Tests</td>
            <td><a class="pill-btn" href="{SGLANG_PR_55476_URL}" target="_blank" rel="noopener noreferrer">PR #55476 ↗</a></td>
          </tr>
        </tbody>
      </table>
    </section>

{thesis_99_html}

{horizons_html}

{collab_scope}

    <section class="sovereign-epigraph" aria-label="Sovereign Creed">
      <div class="epigraph-kicker" data-reveal>NoHuman Lab · Sovereign Creed</div>
      <blockquote class="epigraph-quote reveal-d1" data-reveal data-terminal-creed data-terminal-trigger="view" data-lead="We do not predict the future." data-strong="We author it." title="Click to replay terminal typing"><span class="creed-ghost"><span class="creed-prompt" aria-hidden="true">&gt; </span>We do not predict the future. <strong>We author it.</strong></span><span class="creed-live" aria-hidden="true"></span></blockquote>
      <nav class="epigraph-next reveal-d2" data-reveal aria-label="Continue reading verified monographs">
        <a class="btn-primary" href="{POST_02_EN_PATH}">Read Dossier #02: 1.01 PF/s NVFP4 (8 min) →</a>
        <a class="btn-secondary" href="/posts/">All Research Dossiers →</a>
        <a class="btn-secondary" href="/chronicle/">Origin Chronicle (4 min) →</a>
        <a class="btn-secondary" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">Audit GitHub Proofs ↗</a>
      </nav>
    </section>
  </main>"##
    )
}
