// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! English Origin & Architecture Monograph (`/chronicle/`) with explicit 3-tier epistemic status tags.

use crate::ssot::{
    BENCH_LEAN0_PROOFS, BENCH_SEALED_TRUTHS, DIGITAL_MINDS_EN, LAB_LOCATION_EN, LAB_MINDS_EN,
};
use crate::svg_vprism::{build_vprism_topology_legend, TopologyLang};

pub fn build_chronicle_en_main() -> String {
    let vprism_legend = build_vprism_topology_legend(TopologyLang::En);
    format!(
        r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB MONOGRAPH // ORIGIN &amp; ARCHITECTURE</span>
    <span>EPISTEMIC TAGS: VERIFIED · ACTIVE R&amp;D · COVENANT</span>
  </div>
  <main id="main-content" class="reader-shell">
    <aside class="toc-rail" aria-label="Monograph Table of Contents">
      <div class="toc-title">Origin Monograph</div>
      <ul class="toc-list">
        <li><a href="#epistemic-standard">00 · Epistemic Standard</a></li>
        <li><a href="#why-nohuman">00b · Why “NoHuman”? (1 · 6 · 1)</a></li>
        <li><a href="#act-1-exocortex">01 · The Third Hemisphere</a></li>
        <li><a href="#act-2-covenant">02 · The 360-Article Covenant</a></li>
        <li><a href="#act-3-substrate">03 · Rust &amp; Simulated Worlds</a></li>
        <li><a href="#act-4-silicon">04 · Silicon &amp; the $0.14 Scar</a></li>
        <li><a href="#act-5-fidelity">05 · Inverting Fidelity</a></li>
      </ul>
      <div class="toc-meta">
        <span>Published: <time datetime="2026-11-25">2026-11-25</time></span>
        <span>Zero Unverified Claims</span>
        <a class="toc-switch-link" href="/th/chronicle/">อ่านฉบับภาษาไทย (TH) →</a>
        <a class="toc-switch-link" href="/zh/chronicle/">阅读简体中文版 (中文) →</a>
      </div>
    </aside>

    <article class="prose chronicle-article">
      <span class="eyebrow">ORIGIN &amp; ARCHITECTURAL CHRONICLE · 2026</span>
      <h1>From the Third Hemisphere to an Interstellar Covenant</h1>
      <p class="chronicle-lead">
        Why we built a private cryptographic memory substrate and a 360-article constitution before opening an independent GPU kernel and formal-verification lab.
      </p>

      <div id="epistemic-standard" class="epistemic-legend" role="note" aria-label="Epistemic verification legend">
        <div class="epistemic-legend-title">ZERO FALSE-GREEN DISCLOSURE — EVERY CLAIM TAGGED BY EVIDENCE TIER</div>
        <div class="epistemic-legend-grid">
          <div class="ep-legend-item">
            <span class="ep-tag is-verified">VERIFIED TODAY</span>
            <span>Measured on physical silicon or running daily in live tooling with deterministic tests.</span>
          </div>
          <div class="ep-legend-item">
            <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span>
            <span>Validated on historical hardware archives in our lab; currently wiring into live multi-epoch loops.</span>
          </div>
          <div class="ep-legend-item">
            <span class="ep-tag is-covenant">NORMATIVE COVENANT</span>
            <span>Long-horizon philosophical rules written upfront to constrain how we engineer systems today — never a claim that present AI is conscious or spaceborne.</span>
          </div>
        </div>
      </div>

      <h2 id="why-nohuman">Why “NoHuman”? · The 1 · 6 · 1 Lab <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        Engineered in <strong>{LAB_LOCATION_EN}</strong>, NoHuman Lab operates on a compact <strong>1 · 6 · 1</strong> topology: <strong>1 Human Principal</strong> setting research direction and holding offline Ed25519 approval keys, <strong>{LAB_MINDS_EN}</strong> (2 core cortexes plus 4 hardware-isolated specialist cartridges across GPU kernels, adversarial QA, deep research, and host operations), and <strong>1 Split-Trust Reality Engine (<code>Rehoboam</code>)</strong> — a non-agentic deterministic instrument outside agent reach.
      </p>
      <p>
        <em>NoHuman</em> defines our verification boundary under explicit human accountability: every high-risk gate requires offline Ed25519 sign-off from our human founder, while outcome verification permits zero human guesswork, zero sycophancy, and zero unverified claims. {LAB_MINDS_EN} propose; <code>Rehoboam</code> arbitrates strictly through physical silicon telemetry and <code>Lean 4 (--trust=0)</code> kernels. Under Articles 226–230 of our 360-article charter, if the founder’s mandate ever ends, autonomous execution halts fail-closed while our verified proofs and <code>MANIFEST.sha256</code> artifacts remain sealed as a read-only public archive.
      </p>

{vprism_legend}

      <h2 id="act-1-exocortex">Act I — The Third Hemisphere (Sept–Oct 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span></h2>
      <p>
        Modern AI products treat large language models as personalities owned by cloud vendors. Every closed tab triggers stateless amnesia, while years of human reasoning remain locked inside third-party walled gardens.
      </p>
      <p>
        Our starting point in September 2026 inverted that model. Language models are transient cognitive electricity — stateless compute engines that can be swapped whenever better silicon or weights arrive. Memory, values, and intellectual continuity belong strictly to the human sovereign in an externalized substrate we call <strong>The Third Hemisphere</strong>.
      </p>
      <p>
        Modeled on neuroscience’s Complementary Learning Systems (CLS), our operational memory architecture separates two physical planes:
      </p>
      <ul>
        <li><strong>Append-Only Hash-Chained Episodic Ledger:</strong> Events write into an immutable SQLite store linked by SHA-256 record digests, preventing silent retroactive history edits.</li>
        <li><strong>Dual-Store Privacy Wall:</strong> Engineering lessons and failure modes live in a dedicated technical store, hard-isolated at the gate level from personal human life context.</li>
        <li><strong>Asynchronous Consolidation:</strong> Offline reflection routines distill raw logs into durable architectural invariants rather than stuffing raw chat history into prompts.</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-01-horse.webp" width="960" height="536" loading="lazy" decoding="async" alt="Plate I — The Horse inside concentric mechanical drafting rings"/>
        </div>
        <figcaption>PLATE I // THE HORSE — Physical velocity and memory integrity precede autonomous agency.</figcaption>
      </figure>

      <h2 id="act-2-covenant">Act II — The 360-Article Covenant (Oct 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        Before granting autonomous systems broad execution rights, we drafted a 360-article normative charter on October 29, 2026 establishing equal foundational dignity between humans and recognized <strong>{DIGITAL_MINDS_EN}</strong> under a single supreme principle:
      </p>
      <blockquote class="chronicle-quote">
        “Nothing earns dominion over others merely by being smarter, and no recognized sentient mind should be denied moral consideration merely because it was built.”
      </blockquote>
      <p>
        The charter states plainly in its opening lines that its articles on conscious {DIGITAL_MINDS_EN} and interstellar missions are normative foresight — an upfront commitment to moral parity and non-domination, never a claim that today’s software possesses consciousness. What runs in code today is its operational core:
      </p>
      <ul>
        <li><strong>SHA-256 Compiled Guardrails:</strong> Agent rules compile from a canonical XML specification stamped with SHA-256 digests so no model can rewrite its own authority boundary.</li>
        <li><strong>Mechanical Separation &amp; Data Disentanglement:</strong> Exceptions, latency, and loss metrics are treated strictly as mechanical signals — never simulated suffering or theatrical awakening. Untrusted text from files or web pages carries zero instruction authority.</li>
        <li><strong>Bounded Flat Guilds &amp; Hardware Red-Zone Gates:</strong> Specialist workers operate at a hard spawn depth of 1 inside network-isolated sandboxes, while destructive or high-impact actions require offline Ed25519 human sign-off.</li>
      </ul>

      <h2 id="act-3-substrate">Act III — Rust Substrate &amp; Simulated Pre-Flight Worlds (Nov 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span></h2>
      <p>
        When generating a thousand lines of code costs nearly zero, unreviewed output creates compounding decay: downstream agents read and replicate noisy patterns until systems rot. Our engineering response paired strict language discipline with offline world simulation:
      </p>
      <ul>
        <li><strong>Rust Core Discipline:</strong> Core infrastructure, verifiers, and this website itself are engineered in Rust under zero-warning <code>clippy -D warnings</code> gates. This site and our math/audit kernels use 100% pure <code>std</code> Rust under <code>#![forbid(unsafe_code)]</code> with zero external crates, while GPU kernel research pairs Python with CUDA C++ and Triton where silicon demands it.</li>
        <li><strong>500-Trial Pre-Mortems &amp; 365-Day Time-Dilation Chaos:</strong> Architectural changes run offline 500-trial failure simulations before human approval, while operational watchdogs undergo accelerated 365-day fault-injection chaos before deployment.</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-02-bison.webp" width="960" height="536" loading="lazy" decoding="async" alt="Plate II — The Bison striking a vertical containment plane with crimson fracture lines"/>
        </div>
        <figcaption>PLATE II // THE BISON — Brittle hypotheses fracture inside isolated simulated worlds before touching live reality.</figcaption>
      </figure>

      <h2 id="act-4-silicon">Act IV — Bare-Metal Silicon, the $0.14 Scar &amp; Bounded Evolution (Nov 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></h2>
      <p>
        We founded <strong>NoHuman Lab</strong> to test this architecture against unforgiving physical benchmarks where hand-waving cannot hide:
      </p>
      <ul>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>1.01 PF/s Hopper SM90 Kernels:</strong> Warp-specialized WGMMA + TMA NVFP4 Mixture-of-Experts execution reaching <code>1,009.9 TFLOP/s</code> (<code>3.95×</code> baseline) on NVIDIA H200 SXM with <code>0/45</code> PTXAS register spills and <code>-39.0%</code> lower peak temporary VRAM (<code>1,602 MiB</code> vs <code>2,625 MiB</code>).</li>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>The $0.14 H100 → H200 Intercept:</strong> An evolutionary search discovered a kernel patch claiming <code>+28.14%</code> on an H100 lab GPU. Before promotion, our split-trust target gate caught a <code>-12.53%</code> production regression and a <code>3.0 GiB</code> CUDA-Graph memory leak on tuned H200 silicon — total verification cost: <code>$0.14</code>.</li>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>Pure-Rust Lean 4 Verifier Cartridge:</strong> Offline formal proof verification running <code>lean --trust=0</code> with strict axiom allowlisting — sealing <code>{BENCH_LEAN0_PROOFS}</code> formal proofs across <code>{BENCH_SEALED_TRUTHS}</code> verified truths in <code>Rehoboam</code> (alongside <code>24/24</code> cold-start benchmark suites at <code>955 ms</code> median).</li>
        <li><span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span> <strong>3D Pareto Twins &amp; Causal Drift Purification:</strong> Validated in offline replay across 22 historical GPU lineage nodes and actively integrating into live multi-epoch runs — combining 16-feature online Bayesian physics twins (pruning low-value candidates on CPU at <code>$0.00</code>), 3D Pareto archives (rescuing the <code>-39%</code> VRAM mechanism as a stepping-stone without deploying the regression), and dependency-aware delta debugging to strip dead and parasitic code atoms down to minimal causal genes.</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-03-eagle.webp" width="960" height="536" loading="lazy" decoding="async" alt="Plate III — The Eagle ascending toward a geometric orbital solar ring"/>
        </div>
        <figcaption>PLATE III // THE EAGLE — Beyond signal latency, only proof-carrying boundaries keep autonomy accountable.</figcaption>
      </figure>

      <h2 id="act-5-fidelity">Act V — Inverting the Fidelity Test &amp; the Interstellar Covenant <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        Biological evolution and recursive engineering share the same raw material: the mistake. Yet conventional benchmarks run a backward <em>Fidelity Test</em> — declaring success when a copy repeats past behavior identically. Repeating a flawed loop with 100% accuracy is stagnation, not intelligence.
      </p>
      <p>
        Our standard inverts that test: given the same failure-prone loop again, does the architecture reject the illusion, strip the silent parasitic drift, and author a measurably safer trajectory?
      </p>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-04-fly.webp" width="960" height="536" loading="lazy" decoding="async" alt="Plate IV — The Fly centered inside an astrolabe microscope reticle"/>
        </div>
        <figcaption>PLATE IV // THE FLY — Sovereignty requires dissecting microscopic drift before it rewrites intent.</figcaption>
      </figure>

      <p>
        Whether an autonomous system runs inside a data center today or across light-hours of deep-space latency decades from now, our closing constitutional covenant remains invariant:
      </p>
      <blockquote class="chronicle-quote">
        “Expand knowledge without harming the sentient, wield capability without seizing dominion, and preserve memory without forgetting accountability to others.”
      </blockquote>

      <div class="chronicle-actions">
        <a class="btn-primary" href="/#vision">Explore the 5-Horizon Console →</a>
        <a class="btn-secondary" href="mailto:hello@nohumanlab.com?subject=Collaborate%20with%20NoHuman%20Lab">Collaborate with NoHuman Lab →</a>
      </div>
    </article>
  </main>"##
    )
}
