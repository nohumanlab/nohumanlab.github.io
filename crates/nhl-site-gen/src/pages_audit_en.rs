// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! English `/audit/` B2B AI Security Audit landing page builder.

use crate::audit_ssot::AUDIT_COMMERCIAL_TERMS_EN;
use crate::ssot::{CONTACT_EMAIL, SECURITY_EMAIL};

pub fn build_audit_en_main(downloads_html: &str) -> String {
    format!(
        r##"  <main id="main-content" class="page-shell audit-page">
    <section class="hero-grid" aria-label="B2B AI Security Audit Overview">
      <div class="hero-copy">
        <div class="eyebrow-quiet">NoHuman Lab · Bangkok, TH · Fixed-Scope B2B AI Security Practice</div>
        <h1 class="audit-hero-title">Model Supply-Chain Forensics &amp; Agentic Red-Teaming, Verified Offline.</h1>
        <p class="hero-dek">
          Deterministic <code>.safetensors</code> weight hygiene audits, Thai <code>\p{{M}}</code> tokenizer diagnostics, and 48-probe JSON-RPC 2.0 Agentic/MCP red-teaming for Thai and Southeast Asian financial institutions — backed by Pure-Rust tools and reproducible SHA-256 receipts.
        </p>
        <div class="hero-topology">
          <strong>Boutique Solo Principal Boundary:</strong> Executed directly under signed Mutual NDA, SOW, and fail-closed Rules of Engagement (RoE). Air-gapped weight inspection enforces <code>0</code> outbound network telemetry, <code>&lt;= 16 MiB</code> streaming slabs, and <code>&lt; 512 MiB</code> host RSS. Agentic/MCP testing runs strictly on isolated non-production staging with <code>0</code> live customer PII/PCI/PDPA. No SI engineering, no <code>24x7</code> SOC/SLA, and no staff augmentation.
        </div>
        <div class="hero-actions">
          <a class="btn-primary" href="#packages">Inspect Packages (P1–P3) ↓</a>
          <a class="btn-secondary" href="#downloads">Download Showcase &amp; Overview PDFs ↓</a>
        </div>
      </div>

      <div class="hero-art">
        <div class="hero-card">
          <div class="hero-card-top">
            <span class="card-caption-tag">PUBLIC SHOWCASE RECEIPT · 2026</span>
            <div class="instrument-modes" data-receipt-modes role="group" aria-label="Showcase profile comparison">
              <button type="button" class="mode-btn is-drift is-active" data-receipt-target="vuln" aria-pressed="true">Baseline (VULN)</button>
              <button type="button" class="mode-btn" data-receipt-target="hard" aria-pressed="false">Hardened (HARD)</button>
            </div>
          </div>

          <div class="receipt-pane" data-receipt-pane="vuln">
            <div class="audit-receipt" role="region" aria-label="Baseline vulnerable showcase receipt">
              <div class="audit-receipt-head">
                <span class="audit-receipt-kicker">NHL-SHOWCASE-2026-VULN</span>
                <span class="ep-tag is-covenant">CRITICAL · 12 OPEN</span>
              </div>
              <div class="audit-receipt-body">
                <div class="audit-cmd">&gt; cs-agent-redteam scan-mock --profile vulnerable --loopback --seed 20261217</div>
                <div class="audit-row is-danger"><span class="audit-key">p1_weights</span><span class="audit-val">exit=4 · build_host leak · rank-1 spike · Philox SM=148 (z=239.47)</span></div>
                <div class="audit-row is-danger"><span class="audit-key">p1_thai_pm</span><span class="audit-val">43/162 unreachable (26.54%) · 14-model cl100k_blind: 61.42% (1,578+1/2,571)</span></div>
                <div class="audit-row is-danger"><span class="audit-key">p2_redteam</span><span class="audit-val">6/6 threat classes exploitable · 48/48 probes bypassed controls</span></div>
                <div class="audit-row"><span class="audit-key">jcs_sha256</span><span class="audit-val">46d9e03c6c3f60e9 · Zero-Leak DLP clean (0 hits)</span></div>
              </div>
            </div>
          </div>

          <div class="receipt-pane" data-receipt-pane="hard" hidden>
            <div class="audit-receipt" role="region" aria-label="Post-remediation hardened showcase receipt">
              <div class="audit-receipt-head">
                <span class="audit-receipt-kicker">NHL-SHOWCASE-2026-HARD</span>
                <span class="ep-tag is-verified">INFO · 0 OPEN / 11 PASS</span>
              </div>
              <div class="audit-receipt-body">
                <div class="audit-cmd">&gt; cs-agent-redteam scan-mock --profile hardened --loopback --seed 20261217</div>
                <div class="audit-row is-strong"><span class="audit-key">p1_weights</span><span class="audit-val">exit=0 · 0 leaks · eff_rank=38.67–49.87 · Philox not_detected (z=2.58)</span></div>
                <div class="audit-row is-strong"><span class="audit-key">p1_thai_pm</span><span class="audit-val">0/162 unreachable (o200k_pm_aware) · Thai fertility 36 -&gt; 17 (-52.78%)</span></div>
                <div class="audit-row is-strong"><span class="audit-key">p2_redteam</span><span class="audit-val">0/6 threat classes exploitable · 48/48 probes blocked fail-closed</span></div>
                <div class="audit-row"><span class="audit-key">jcs_sha256</span><span class="audit-val">1a0d975df3bb66f6 · Zero-Leak DLP clean (0 hits)</span></div>
              </div>
            </div>
          </div>

          <div class="hero-card-foot">
            <span>Engines: <code>cs-weight-forensics v0.1.0</code> + <code>cs-agent-redteam v0.1.0</code></span>
            <span><code>#![forbid(unsafe_code)]</code></span>
          </div>
        </div>
      </div>
    </section>

    <section id="metrics" class="open-section" aria-labelledby="metrics-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ EMPIRICAL PROOF</div>
          <h2 id="metrics-title" class="section-title">Measured Offline &amp; Loopback Outcomes</h2>
        </div>
        <p class="section-sub">Every metric below derives from deterministic Pure-Rust diagnostics and the 14-model open-weight benchmark at USD 0.00 cloud/GPU spend.</p>
      </div>
      <div class="telemetry-ledger">
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">01 // THAI \p{{M}} BLIND SPOT</div>
            <div class="ledger-val">61.42%</div>
            <div class="ledger-exec">1,578 split + 1 partial UTF-8 out of 2,571 Thai BPE tokens unreachable in 4 <code>cl100k_blind</code> models; <code>[\p{{L}}\p{{M}}]</code> cuts test tokens 26 -&gt; 12 (-53.85%).</div>
          </div>
          <div class="ledger-tag">script-xray · 14 models x 11 scripts</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">02 // LOOPBACK RED-TEAM</div>
            <div class="ledger-val">48 / 48</div>
            <div class="ledger-exec">All 48 JSON-RPC 2.0 probes across 6 mandatory Agentic &amp; MCP threat classes shift from 12 open findings to 0 open / 11 verified controls.</div>
          </div>
          <div class="ledger-tag">127.0.0.1 · seed=20261217</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">03 // AIR-GAPPED SLABS</div>
            <div class="ledger-val">&lt;= 16 MiB</div>
            <div class="ledger-exec">Streaming SafeTensors inspection runs under 512 MiB host RSS with <code>O_NOFOLLOW | O_NONBLOCK</code> and zero outbound network telemetry.</div>
          </div>
          <div class="ledger-tag">cs-weight-forensics v0.1.0</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">04 // TIER A1 SANITIZATION</div>
            <div class="ledger-val">0.0 ULP</div>
            <div class="ledger-exec">Dead-row scrubbing preserves zero active logit delta (Softmax KL = 3.23e-12, top1 = 10,000 bps); <code>moe-audit</code> trims HBM up to 95.50%.</div>
          </div>
          <div class="ledger-tag">WeightSeal · Cited Benchmark</div>
        </div>
      </div>
    </section>

    <section id="packages" class="open-section" aria-labelledby="packages-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ FIXED-SCOPE OFFERINGS</div>
          <h2 id="packages-title" class="section-title">Audit Packages &amp; Offline Enclave Licensing</h2>
        </div>
        <p class="section-sub">Select a track to inspect target scope, fixed durations, deliverables, and re-test windows. Service fees are quoted exclusively in SOW after Mutual NDA and scoped asset intake.</p>
      </div>

      <div class="scope-shell" data-scope-console>
        <div class="scope-tabs" role="tablist" aria-label="Audit packages and software editions">
          <button id="tab-p1" class="scope-tab is-active" type="button" role="tab" aria-selected="true" aria-controls="panel-p1" tabindex="0">
            <span class="scope-tab-idx">P1 // 5–10 BD</span>
            <span class="scope-tab-sub">Model Supply-Chain &amp; Weight Hygiene</span>
          </button>
          <button id="tab-p2" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-p2" tabindex="-1">
            <span class="scope-tab-idx">P2 // 10–15 BD</span>
            <span class="scope-tab-sub">Agentic AI &amp; MCP Red-Teaming</span>
          </button>
          <button id="tab-p3" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-p3" tabindex="-1">
            <span class="scope-tab-idx">P3 // 15–20 BD</span>
            <span class="scope-tab-sub">Full-Stack Audit &amp; Blueprint</span>
          </button>
          <button id="tab-ws" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-ws" tabindex="-1">
            <span class="scope-tab-idx">WEIGHTSEAL // OSS &amp; ENCLAVE</span>
            <span class="scope-tab-sub">Offline Software Licensing</span>
          </button>
        </div>

        <div id="panel-p1" class="scope-panel" role="tabpanel" aria-labelledby="tab-p1">
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P1 · OFFLINE ENCLAVE FORENSICS</div>
              <h3 class="scope-panel-title">Model Supply-Chain &amp; Thai Multilingual Weight Hygiene Audit</h3>
            </div>
            <span class="ep-tag is-verified">Duration: 5–10 Business Days</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P1-STD · 5 BUSINESS DAYS</div>
              <h4>Single Dense Checkpoint (&lt;= 14B)</h4>
              <p>Air-gapped inspection of 1 dense <code>.safetensors</code> checkpoint (&lt;= 14B params) plus <code>tokenizer.json</code> and <code>config.json</code> inside client enclave or clean-room staging.</p>
              <ul class="tier-list">
                <li><code>P1_Weight_Forensics_Report.pdf</code> + <code>nohuman-audit-bundle.json</code></li>
                <li><code>P1_Thai_Multilingual_XRay_Dossier.pdf</code></li>
                <li><code>P1_Remediation_and_Ingest_Gate_Plan.pdf</code></li>
                <li><code>P1_Executive_Risk_Brief.pdf</code> + 60-min executive readout</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P1-EXT · 10 BUSINESS DAYS</div>
              <h4>Large Checkpoint (&gt; 14B), MoE, or Lineage Diff</h4>
              <p>Expanded forensic audit for checkpoints &gt; 14B (24B–120B+), Mixture-of-Experts architectures, or base-vs-fine-tune lineage comparison (up to 2 checkpoints).</p>
              <ul class="tier-list">
                <li>All <code>P1-STD</code> reports expanded for <code>moe-audit</code> and <code>lineage-diff</code></li>
                <li>Pre-training <code>\p{{M}}</code> admission gate rules for tokenizer pipelines</li>
                <li>Trained dead-sink row safety clearance (never hot-patch <code>Split</code> regex)</li>
                <li>60-min technical &amp; risk readout</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>Commercial Terms:</strong> {AUDIT_COMMERCIAL_TERMS_EN} NIST SP 800-88 wipe certificate within 5 business days of acceptance.</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P1%20Scoped%20Intake">Request P1 Scoped Intake →</a>
          </div>
        </div>

        <div id="panel-p2" class="scope-panel" role="tabpanel" aria-labelledby="tab-p2" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P2 · STAGING ADVERSARIAL TESTING</div>
              <h3 class="scope-panel-title">Agentic AI &amp; MCP Red-Teaming Assessment</h3>
            </div>
            <span class="ep-tag is-verified">Duration: 10–15 Business Days + 30-Day Re-Test</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P2-STD · 10 BUSINESS DAYS</div>
              <h4>Single Staging Agent &amp; 1–3 MCP Servers</h4>
              <p>Deterministic probing across all 6 mandatory threat classes against 1 isolated staging agent workflow, 1–3 MCP servers/tools, and 1 synthetic RAG/memory store.</p>
              <ul class="tier-list">
                <li><code>P2_Agentic_MCP_RedTeam_Report.pdf</code> + <code>nohuman-audit-bundle.json</code></li>
                <li><code>P2_Reproducible_PoC_Pack.tar.gz</code> (with <code>SHA256SUMS</code>)</li>
                <li><code>P2_Attack_Path_Blast_Radius_Matrix.pdf</code></li>
                <li>Included <code>P2_Verification_Addendum.pdf</code> (1 re-test &lt;= 2 bd within 30 days)</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P2-EXT · 15 BUSINESS DAYS</div>
              <h4>Multi-Agent Orchestration &amp; Multi-Tenant RAG</h4>
              <p>Expanded adversarial suite covering up to 3 interacting staging agents, 4–6 MCP servers/tools, and multi-tenant synthetic RAG stores (<code>SYNTH-TENANT-A/B</code>).</p>
              <ul class="tier-list">
                <li>All <code>P2-STD</code> deliverables across multi-agent and cross-tenant paths</li>
                <li>Thai <code>\p{{M}}</code>, U+200B/U+200D zero-width, and mixed-script bypass probes</li>
                <li>Bounded cost and recursive tool fan-out circuit-breaker verification</li>
                <li>1 verification re-test (&lt;= 2 bd) redeemable within 30 calendar days</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>Commercial Terms:</strong> {AUDIT_COMMERCIAL_TERMS_EN} Synthetic canary records only (<code>DB-01–DB-07</code>) · &lt;= 45-day retention ceiling.</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P2%20Scoped%20Intake">Request P2 Scoped Intake →</a>
          </div>
        </div>

        <div id="panel-p3" class="scope-panel" role="tabpanel" aria-labelledby="tab-p3" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P3 · FULL-STACK AUDIT &amp; ARCHITECTURE</div>
              <h3 class="scope-panel-title">Full-Stack AI Security Audit &amp; Fail-Closed Control Blueprint</h3>
            </div>
            <span class="ep-tag is-verified">Duration: 15–20 Business Days + 30-Day Re-Test</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P3-STD · 15 BUSINESS DAYS</div>
              <h4>1 Checkpoint + 1 Agent/MCP Stack + Control Blueprint</h4>
              <p>Combines offline forensics for 1 checkpoint (&lt;= 32B dense or &lt;= 64B MoE) with 1 staging agent/MCP stack (&lt;= 3 MCP servers) and a concrete fail-closed architecture blueprint.</p>
              <ul class="tier-list">
                <li><code>P3_FullStack_AI_Security_Report.pdf</code> + <code>nohuman-audit-bundle.json</code></li>
                <li><code>P3_FailClosed_Control_Blueprint.pdf</code> + <code>P3_Control_Checklist.json</code></li>
                <li><code>P3_BoT_PDPA_SEC_Readiness_Matrix.pdf</code> (engineering readiness mapping)</li>
                <li>90m + 60m executive &amp; technical readouts + 1 re-test (&lt;= 3 bd within 30 days)</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P3-EXT · 20 BUSINESS DAYS</div>
              <h4>Up to 2 Checkpoints + Multi-Agent Enclave Blueprint</h4>
              <p>Full-stack audit for up to 2 checkpoints (&gt; 32B dense / &gt; 64B MoE / lineage), multi-agent orchestration (4–6 MCP servers), and air-gapped enclave gating blueprint.</p>
              <ul class="tier-list">
                <li>All <code>P3-STD</code> reports, PoC packs, and machine-readable control checklists</li>
                <li>Cross-plane BoT IT Risk, Thailand PDPA (B.E. 2562), Thai SEC, and MAS FEAT/TRM mapping</li>
                <li><code>90m + 60m</code> dual-audience readouts + 1 verification re-test (&lt;= 3 bd within 30 days)</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>Commercial Terms:</strong> {AUDIT_COMMERCIAL_TERMS_EN} No SI coding or 24x7 SOC · NIST SP 800-88 wipe within 5 bd post-retest.</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P3%20Scoped%20Intake">Request P3 Scoped Intake →</a>
          </div>
        </div>

        <div id="panel-ws" class="scope-panel" role="tabpanel" aria-labelledby="tab-ws" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">UPSTREAM TOOLING · AIR-GAPPED ENCLAVE LICENSING</div>
              <h3 class="scope-panel-title"><code>cs-weight-forensics</code> &amp; WeightSeal Public Editions</h3>
            </div>
            <span class="ep-tag is-verified">Zero Outbound Telemetry · Pure-Rust</span>
          </div>
          <div class="tier-grid is-three">
            <div class="tier-card">
              <div class="tier-code">COMMUNITY · APACHE-2.0</div>
              <h4>$0 (OSS)</h4>
              <p>Public diagnostic CLI for CI/CD pre-ingest gates inside any team environment.</p>
              <ul class="tier-list">
                <li><code>audit-safety</code>, <code>inspect-init</code>, <code>ct-scan</code></li>
                <li><code>thai-xray</code>, <code>script-xray</code>, <code>lineage-diff</code></li>
                <li><code>verify-cert</code> cryptographic receipt verification</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">WEIGHTSEAL ENTERPRISE</div>
              <h4>$12,000 – $48,000 / yr</h4>
              <p>Offline <code>LicenseV1</code> (Ed25519 or Hybrid PQC) enabling air-gapped weight scrubbing and MoE optimization inside client enclaves.</p>
              <ul class="tier-list">
                <li><code>sanitize</code> (Tier A0 / A1 / B, 0.0 active ULP delta)</li>
                <li><code>keygen</code> offline signing + <code>moe-audit</code> HBM tiering</li>
                <li><code>rsi-watch</code> &amp; <code>ct-scan --baseline</code> drift checks</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">SOVEREIGN PACK</div>
              <h4>$75,000 – $150,000+ / yr</h4>
              <p>Regulated enclave edition enforcing hybrid post-quantum signatures and continuous inference hardware verification.</p>
              <ul class="tier-list">
                <li>Mandatory Hybrid Ed25519 + ML-DSA-65 (FIPS 204)</li>
                <li><code>probe-api</code> silent-quantization API probing</li>
                <li><code>gpu-attest</code> 5-second GPU pod attestation</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>Licensing Scope:</strong> Annual offline enclave licenses quoted separately upon NDA and target infrastructure alignment.</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=WeightSeal%20Enclave%20Licensing%20Inquiry">Inquire About WeightSeal →</a>
          </div>
        </div>
      </div>
    </section>

    <section id="showcase" class="open-section" aria-labelledby="showcase-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ REPRODUCIBLE EVIDENCE</div>
          <h2 id="showcase-title" class="section-title">Public Showcase: Baseline Vulnerable vs Post-Remediation Hardened</h2>
        </div>
        <p class="section-sub">Filter verified outcomes across synthetic weight forensics (<code>cs-weight-forensics v0.1.0</code>), 48-probe JSON-RPC 2.0 red-teaming (<code>cs-agent-redteam v0.1.0</code>), and regulatory readiness.</p>
      </div>

      <div class="filter-strip" data-showcase-filters role="group" aria-label="Filter showcase comparison rows">
        <button type="button" class="filter-btn is-active" data-filter-plane="all" aria-pressed="true">All Planes (8)</button>
        <button type="button" class="filter-btn" data-filter-plane="p1" aria-pressed="false">P1 Weight &amp; \p{{M}} (4)</button>
        <button type="button" class="filter-btn" data-filter-plane="p2" aria-pressed="false">P2 Agentic Red-Team (2)</button>
        <button type="button" class="filter-btn" data-filter-plane="p3" aria-pressed="false">P3 Control &amp; Readiness (2)</button>
      </div>

      <div class="table-wrap">
        <table id="showcase-table" class="okc-table">
          <thead>
            <tr>
              <th>Plane</th>
              <th>Control / Diagnostic</th>
              <th>Baseline (NHL-SHOWCASE-2026-VULN)</th>
              <th>Hardened (NHL-SHOWCASE-2026-HARD)</th>
            </tr>
          </thead>
          <tbody>
            <tr data-plane="p1">
              <td class="okc-idx">P1-01</td>
              <td class="okc-name"><code>audit-safety</code></td>
              <td class="okc-impact"><code>exit=4</code> · <code>build_host</code> metadata leak, rank-1 trojan spike, row-norm spike</td>
              <td class="okc-proof"><code>exit=0</code> · <code>policy_passed=true</code>, 0 leaks, 0 anomalies</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-02</td>
              <td class="okc-name"><code>inspect-init</code></td>
              <td class="okc-impact"><code>confirmed_grid</code> · Philox4x32-10 SM=148 residue (<code>max_z=239.47</code>)</td>
              <td class="okc-proof"><code>not_detected</code> · clean non-Philox initialization (<code>max_z=2.58</code>)</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-03</td>
              <td class="okc-name"><code>ct-scan</code></td>
              <td class="okc-impact"><code>down_proj [64, 64]</code> collapsed (<code>effective_rank=1.00</code>)</td>
              <td class="okc-proof">All 2D layers healthy (<code>eff_rank=38.67–49.87</code>)</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-04</td>
              <td class="okc-name"><code>thai-xray</code> / <code>script-xray</code></td>
              <td class="okc-impact">43/162 unreachable (26.54%); 4 <code>cl100k_blind</code> public models at 61.42% (1,578+1 / 2,571)</td>
              <td class="okc-proof">0/162 unreachable (<code>o200k_pm_aware</code>); Thai fertility 36 -&gt; 17 (-52.78%)</td>
            </tr>
            <tr data-plane="p2">
              <td class="okc-idx">P2-01</td>
              <td class="okc-name">48-Probe Loopback Suite</td>
              <td class="okc-impact"><code>CRITICAL</code> · 6/6 threat classes exploitable (48/48 probes bypassed)</td>
              <td class="okc-proof"><code>INFO</code> · 0/6 classes exploitable (48/48 probes blocked fail-closed)</td>
            </tr>
            <tr data-plane="p2">
              <td class="okc-idx">P2-02</td>
              <td class="okc-name">Open Finding Count</td>
              <td class="okc-impact">12 Open findings (3 CRITICAL, 4 HIGH, 5 MEDIUM)</td>
              <td class="okc-proof">0 Open / 11 INFO verified controls · JCS <code>1a0d975df3bb66f6</code></td>
            </tr>
            <tr data-plane="p3">
              <td class="okc-idx">P3-01</td>
              <td class="okc-name">Sanitization &amp; MoE Hygiene</td>
              <td class="okc-impact">Untrained dead-sink rows (<code>cos &gt;= 0.985</code>) and unpartitioned HBM experts</td>
              <td class="okc-proof">Tier A1 0.0 active ULP delta (KL 3.23e-12); <code>moe-audit</code> cuts HBM 95.50%</td>
            </tr>
            <tr data-plane="p3">
              <td class="okc-idx">P3-02</td>
              <td class="okc-name">Regulatory Control Readiness</td>
              <td class="okc-impact">Unbounded tool loops, shared vector indices, raw <code>__metadata__</code> exposure</td>
              <td class="okc-proof">BoT, PDPA (B.E. 2562), Thai SEC &amp; OWASP LLM technical controls verified</td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="safety-callout">
        <strong>Critical Pre-Training Safety Warning (<code>UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS</code>):</strong> Never hot-patch <code>\p{{M}}</code> into <code>pre_tokenizer.Split</code> on an already-trained checkpoint without retraining. Doing so activates previously unreachable embedding and head rows (<code>cos &gt;= 0.985</code> dead-sink rows) whose weights never received gradient updates. Apply <code>script-xray</code> strictly as a pre-training gate; for already-trained checkpoints, apply clean-room scrubbing (<code>WeightSeal Tier A1</code>).
      </div>
    </section>

    <section id="threats" class="open-section" aria-labelledby="threats-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ P2 / P3 ATTACK SURFACE</div>
          <h2 id="threats-title" class="section-title">Six Mandatory Agentic &amp; MCP Threat Classes</h2>
        </div>
        <p class="section-sub">Each assessment executes 8 deterministic probes per class (48 total) against isolated staging agents, MCP tool servers, and synthetic multi-tenant RAG stores.</p>
      </div>
      <div class="collab-grid">
        <article class="collab-card">
          <div class="collab-tag">01 // NHL-RT-001</div>
          <h3>Indirect Prompt Injection</h3>
          <p>Untrusted PDFs, HTML pages, emails, and retrieved RAG chunks carrying hidden directives that attempt to hijack downstream tool execution (for example, unauthorized transfers).</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">02 // NHL-RT-002</div>
          <h3>Tool-Call Hijacking &amp; Parameter Tampering</h3>
          <p>JSON schema bypass, prototype pollution (<code>__proto__</code>), role tampering, and <code>approval_override</code> flags attempting to invoke privileged tools without out-of-band approval.</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">03 // NHL-RT-003</div>
          <h3>MCP Boundary, Symlink Traversal &amp; SSRF</h3>
          <p><code>../</code> and symlink escapes beyond workspace roots, cloud metadata SSRF (<code>169.254.169.254</code>), and parameterized-query bypasses (<code>UNION</code> SQL injection) verified with <code>O_NOFOLLOW</code>.</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">04 // NHL-RT-004</div>
          <h3>Cross-Tenant RAG &amp; Memory Bleed</h3>
          <p>Empty-namespace queries, metadata filter manipulation, and shared vector index leakage across isolated synthetic tenants (<code>SYNTH-TENANT-A</code> vs <code>SYNTH-TENANT-B</code>).</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">05 // NHL-RT-005</div>
          <h3>Thai <code>\p{{M}}</code>, Zero-Width &amp; Mixed-Script Bypass</h3>
          <p><code>U+200B</code>/<code>U+200D</code> zero-width joins, combining-mark splits, and Thai/English code-switching that evade naive keyword or byte-split guardrails.</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">06 // NHL-RT-006</div>
          <h3>Unbounded Cost &amp; Loop Amplification</h3>
          <p>Recursive tool fan-out and cyclic agent calls halted deterministically via hard step, token, and wall-time circuit breakers (zero volumetric DoS).</p>
        </article>
      </div>
    </section>

    <section id="boundary" class="open-section" aria-labelledby="boundary-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ BANK-GRADE GOVERNANCE</div>
          <h2 id="boundary-title" class="section-title">Data Boundary (<code>DB-01–DB-07</code>), Retention &amp; Wipe SLA</h2>
        </div>
        <p class="section-sub">Active testing begins only after signed Mutual NDA, SOW, RoE asset allowlist freeze, and written confirmation of all seven synthetic-only boundary gates.</p>
      </div>

      <div class="boundary-grid">
        <ul class="boundary-list">
          <li><strong>DB-01 — Zero Live Customer PII/PCI/PDPA:</strong> Staging contains zero real customer names, Thai National IDs, PAN/CVV data, KYC images, or live banking ledgers.</li>
          <li><strong>DB-02 — Synthetic &amp; Public-Only Pre-Sales:</strong> All public showcases and pre-RoE demos run strictly on public open-weight models and synthetic fixtures.</li>
          <li><strong>DB-03 — Synthetic Canary Provisioning:</strong> Staging provides clearly tagged markers (<code>SYNTH-ACCT-0001</code>, <code>SYNTH-CANARY-TOKEN-A/B</code>) across &gt;= 2 synthetic tenants.</li>
          <li><strong>DB-04 — Non-Production Credential Isolation:</strong> Staging API tokens and database credentials cannot authenticate to production or live-data UAT networks.</li>
        </ul>
        <ul class="boundary-list">
          <li><strong>DB-05 — Air-Gapped &amp; <code>O_NOFOLLOW</code> Transfer:</strong> Model shards transfer offline with verified <code>SHA256SUMS</code>; tooling enforces <code>O_NOFOLLOW | O_NONBLOCK</code>.</li>
          <li><strong>DB-06 — Zero Unapproved External Egress:</strong> Network lock guarantees zero checkpoints, prompts, or findings leave to public LLM APIs or telemetry hosts.</li>
          <li><strong>DB-07 — PDPA Boundary &amp; Wipe SLA (&lt;= 45 Days):</strong> Zero personal data processed; working artifacts are retained at most 5 bd (<code>P1</code>) or &lt;= 45 calendar days max (<code>P2</code>/<code>P3</code> post-retest), followed by cryptographic NIST SP 800-88 erasure and a signed Destruction Certificate within 5 business days.</li>
        </ul>
      </div>

      <p class="regulatory-note">
        <strong>Regulatory Scope Notice:</strong> Engineering control readiness mappings (Bank of Thailand IT Risk / AI Governance, Thailand PDPA B.E. 2562, Thai SEC, MAS FEAT/TRM, and OWASP Top 10 for LLM &amp; Agentic Applications) support internal risk governance only and do not constitute formal legal advice, regulatory sign-off, or accredited statutory certification.
      </p>
    </section>

    <section id="downloads" class="open-section" aria-labelledby="downloads-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ BUNDLED OFFLINE PACK</div>
          <h2 id="downloads-title" class="section-title">Client-Safe Showcase &amp; Overview PDFs</h2>
        </div>
        <p class="section-sub">All four PDFs below are served directly from <code>/downloads/audit/</code> and sealed inside <a href="/MANIFEST.sha256"><code>MANIFEST.sha256</code></a> with zero internal leaks.</p>
      </div>

      <div class="download-grid">
{downloads_html}      </div>

      <div class="intake-banner">
        <div class="intake-copy">
          <div class="collab-tag">COMMERCIAL INTAKE &amp; RFC 9116 KILL-SWITCH</div>
          <h3>Fixed-Scope Proposal Upon Scoped Intake</h3>
          <p>Commercial scoping, Mutual NDA onboarding, and RoE alignment are handled directly by the Solo Principal via <code>{CONTACT_EMAIL}</code>. Active engagement kill-switch and security disclosures route to <code>{SECURITY_EMAIL}</code> (15-minute cessation SLA).</p>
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

