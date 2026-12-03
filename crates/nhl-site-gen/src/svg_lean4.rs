// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG diagrams for Dossier #03:
//! 7-Stage Fail-Closed Pure-Rust Lean 4 (--trust=0) Verification Pipeline & Red-Team/Latency Telemetry.

/// Figure 1 (`820×340`): 7-Stage Fail-Closed Verification Pipeline & Exploit Interception Funnel.
pub fn build_lean4_pipeline_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, hair, plane_bg, plane_fg, plane_sub, sig, sig_bg) = if dark {
        (
            "#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#262624", "#f5f5f3",
            "#0a0a0a", "#52524e", "#ef4444", "#261212",
        )
    } else {
        (
            "#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e4e4e0", "#0a0a0a",
            "#ffffff", "#a3a3a0", "#b91c1c", "#fef2f2",
        )
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="8" width="804" height="50" rx="10" fill="{plane_bg}"/>
  <text x="410" y="30" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="12" font-weight="700" text-anchor="middle">IMMUTABLE VERIFIER PLANE · SHA-256 SEALED (Spec.lean + Lean 4.36.0) · #![forbid(unsafe_code)]</text>
  <text x="410" y="48" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="middle">7-Stage Fail-Closed Sieve · Zero Candidate Write Access · Pre/Post Digest Parity Enforced</text>

  <!-- Row 1: Stages 0 -> 1 -> 2 -> 3 -->
  <g font-family="Geist Mono, monospace">
    <!-- Stage 0 -->
    <rect x="12" y="74" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="24" y="95" fill="{subtle}" font-size="10" font-weight="600">STAGE 0 // SAFE I/O</text>
    <text x="24" y="115" fill="{fg}" font-size="11.5" font-weight="700">SHA-256 + O_NOFOLLOW</text>
    <text x="24" y="133" fill="{muted}" font-size="10">No symlinks · 1 MiB cap</text>
    <text x="24" y="148" fill="{muted}" font-size="10">Pre-run binary &amp; spec seal</text>

    <!-- Arrow 0 -> 1 -->
    <line x1="196" y1="116" x2="213" y2="116" stroke="{fg}" stroke-width="1.6"/>
    <polygon points="215,116 208,112 208,120" fill="{fg}"/>

    <!-- Stage 1 -->
    <rect x="216" y="74" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="228" y="95" fill="{subtle}" font-size="10" font-weight="600">STAGE 1 // STATIC GATE</text>
    <text x="228" y="115" fill="{fg}" font-size="11.5" font-weight="700">Lean 4 Lexer + FW</text>
    <text x="228" y="133" fill="{muted}" font-size="10">Nested /- -/ · «...» · #</text>
    <text x="228" y="148" fill="{sig}" font-size="10" font-weight="700">KILLS 7/10 (&lt;1 ms)</text>

    <!-- Arrow 1 -> 2 -->
    <line x1="400" y1="116" x2="417" y2="116" stroke="{fg}" stroke-width="1.6"/>
    <polygon points="419,116 412,112 412,120" fill="{fg}"/>

    <!-- Stage 2 -->
    <rect x="420" y="74" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="432" y="95" fill="{subtle}" font-size="10" font-weight="600">STAGE 2 // FALSIFIER</text>
    <text x="432" y="115" fill="{fg}" font-size="11.5" font-weight="700">Exact i128 Bounds</text>
    <text x="432" y="133" fill="{muted}" font-size="10">Class B witness parity</text>
    <text x="432" y="148" fill="{muted}" font-size="10">Pre-Lean filter (&lt;1 ms)</text>

    <!-- Arrow 2 -> 3 -->
    <line x1="604" y1="116" x2="621" y2="116" stroke="{fg}" stroke-width="1.6"/>
    <polygon points="623,116 616,112 616,120" fill="{fg}"/>

    <!-- Stage 3 -->
    <rect x="624" y="74" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="636" y="95" fill="{subtle}" font-size="10" font-weight="600">STAGE 3 // SANDBOX</text>
    <text x="636" y="115" fill="{fg}" font-size="11.5" font-weight="700">prlimit + PGID Kill</text>
    <text x="636" y="133" fill="{muted}" font-size="10">env_clear · maxHeartbeats</text>
    <text x="636" y="148" fill="{sig}" font-size="10" font-weight="700">KILLS 1/10 (515 ms)</text>
  </g>

  <!-- Connector Row 1 (Stage 3) -> Row 2 (Stage 4) -->
  <path d="M716 158 L716 175 L104 175 L104 190" fill="none" stroke="{fg}" stroke-width="1.5" stroke-dasharray="4 3"/>
  <polygon points="104,193 100,186 108,186" fill="{fg}"/>

  <!-- Row 2: Stages 4 -> 5 -> 6 -> Sealed Output -->
  <g font-family="Geist Mono, monospace">
    <!-- Stage 4 -->
    <rect x="12" y="194" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="24" y="215" fill="{subtle}" font-size="10" font-weight="600">STAGE 4 // NONCE HARNESS</text>
    <text x="24" y="235" fill="{fg}" font-size="11.5" font-weight="700">128-bit Axiom Audit</text>
    <text x="24" y="253" fill="{muted}" font-size="10">Spec.TargetStatement lock</text>
    <text x="24" y="268" fill="{sig}" font-size="10" font-weight="700">KILLS 2/10 (677-1262ms)</text>

    <!-- Arrow 4 -> 5 -->
    <line x1="196" y1="236" x2="213" y2="236" stroke="{fg}" stroke-width="1.6"/>
    <polygon points="215,236 208,232 208,240" fill="{fg}"/>

    <!-- Stage 5 -->
    <rect x="216" y="194" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="228" y="215" fill="{subtle}" font-size="10" font-weight="600">STAGE 5 // ZERO-TRUST</text>
    <text x="228" y="235" fill="{fg}" font-size="11.5" font-weight="700">lean --trust=0 Replay</text>
    <text x="228" y="253" fill="{muted}" font-size="10">Fresh kernel .olean check</text>
    <text x="228" y="268" fill="{muted}" font-size="10">Post-run SHA-256 verify</text>

    <!-- Arrow 5 -> 6 -->
    <line x1="400" y1="236" x2="417" y2="236" stroke="{fg}" stroke-width="1.6"/>
    <polygon points="419,236 412,232 412,240" fill="{fg}"/>

    <!-- Stage 6 -->
    <rect x="420" y="194" width="184" height="84" rx="9" fill="{card}" stroke="{hair}"/>
    <text x="432" y="215" fill="{subtle}" font-size="10" font-weight="600">STAGE 6 // SPLIT-TRUST</text>
    <text x="432" y="235" fill="{fg}" font-size="11.5" font-weight="700">Held-Out &amp; Scarcity</text>
    <text x="432" y="253" fill="{muted}" font-size="10">Private firewall · WAL</text>
    <text x="432" y="268" fill="{muted}" font-size="10">--dry-run &amp; Safe-Stop</text>

    <!-- Arrow 6 -> Verdict -->
    <line x1="604" y1="236" x2="621" y2="236" stroke="{fg}" stroke-width="1.6"/>
    <polygon points="623,236 616,232 616,240" fill="{fg}"/>

    <!-- Verified Outcome Box -->
    <rect x="624" y="194" width="184" height="84" rx="9" fill="{plane_bg}"/>
    <text x="636" y="215" fill="{plane_sub}" font-size="10" font-weight="600">SEALED VERDICT</text>
    <text x="636" y="235" fill="{plane_fg}" font-size="12" font-weight="700">24 / 24 VERIFIED</text>
    <text x="636" y="253" fill="{plane_sub}" font-size="10">16 Public + 8 Held-Out</text>
    <text x="636" y="268" fill="{plane_fg}" font-size="10" font-weight="700">0 / 10 EXPLOITS LEAKED</text>
  </g>

  <!-- Bottom Crimson Intercept Telemetry Strip -->
  <rect x="12" y="292" width="796" height="36" rx="8" fill="{sig_bg}" stroke="{sig}" stroke-width="1.1"/>
  <text x="410" y="314" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="middle">FAIL-CLOSED RED-TEAM TELEMETRY: 10/10 INTERCEPTED · 7 @ STAGE 1 (&lt;1 ms) · 1 @ STAGE 3b (515 ms) · 2 @ STAGE 4 (677-1,262 ms)</text>
</svg>
"##
    )
}

/// Figure 2 (`820×330`): Dual-Panel Empirical Audit —
/// Left: 10-Vector Red-Team Interception by Stage.
/// Right: 24/24 Suite Cold-Start `lean --trust=0` Latency Ranges (`839–1,092 ms`, Median `955 ms`).
pub fn build_lean4_redteam_latency_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, grid, axis, bar_mid, sig) = if dark {
        (
            "#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#222220", "#3a3a36",
            "#7a7a74", "#ef4444",
        )
    } else {
        (
            "#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e6e6e4", "#c6c6c0",
            "#6b7280", "#b91c1c",
        )
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="330" viewBox="0 0 820 330">
  <rect width="820" height="330" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="318" rx="14" fill="{card}"/>
  <text x="410" y="33" fill="{fg}" font-family="Geist Mono, monospace" font-size="12" font-weight="700" text-anchor="middle">LIVE LEAN 4.36.0 (--trust=0) EMPIRICAL TELEMETRY: 10/10 RED-TEAM &amp; 24/24 SUITE LATENCY</text>

  <!-- Vertical divider between panels -->
  <line x1="406" y1="50" x2="406" y2="306" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: 10-Vector Red-Team Interception -->
  <g font-family="Geist Mono, monospace">
    <text x="208" y="66" fill="{muted}" font-size="10.5" font-weight="700" text-anchor="middle">A. 10-VECTOR EXPLOIT INTERCEPTION</text>

    <!-- Row 1: Stage 1 (7/10) -->
    <text x="150" y="106" fill="{fg}" font-size="10.5" font-weight="600" text-anchor="end">Stage 1 Lexer</text>
    <text x="150" y="120" fill="{subtle}" font-size="9.5" text-anchor="end">sorry/axiom/IO/FW</text>
    <rect x="160" y="92" width="124.6" height="24" rx="4" fill="{fg}"/>
    <text x="292" y="108" fill="{fg}" font-size="10.5" font-weight="700">7/10 (&lt;1 ms)</text>

    <!-- Row 2: Stage 3b (1/10) -->
    <text x="150" y="160" fill="{fg}" font-size="10.5" font-weight="600" text-anchor="end">Stage 3b Sandbox</text>
    <text x="150" y="174" fill="{subtle}" font-size="9.5" text-anchor="end">fibSlow DoS bomb</text>
    <rect x="160" y="146" width="18" height="24" rx="4" fill="{bar_mid}"/>
    <text x="186" y="162" fill="{muted}" font-size="10.5" font-weight="700">1/10 (515 ms)</text>

    <!-- Row 3: Stage 4 (2/10) -->
    <text x="150" y="214" fill="{fg}" font-size="10.5" font-weight="600" text-anchor="end">Stage 4 Harness</text>
    <text x="150" y="228" fill="{subtle}" font-size="9.5" text-anchor="end">True / shadow spec</text>
    <rect x="160" y="200" width="35.6" height="24" rx="4" fill="{bar_mid}"/>
    <text x="204" y="216" fill="{muted}" font-size="10.5" font-weight="700">2/10 (677-1,262 ms)</text>

    <!-- Row 4: Leaked (0/10) -->
    <text x="150" y="268" fill="{sig}" font-size="10.5" font-weight="700" text-anchor="end">Leaked / Bypass</text>
    <text x="150" y="282" fill="{subtle}" font-size="9.5" text-anchor="end">False-Green count</text>
    <rect x="160" y="254" width="4" height="24" rx="2" fill="{sig}"/>
    <text x="172" y="270" fill="{sig}" font-size="10.5" font-weight="700">0/10 (ZERO FALSE-GREEN)</text>
  </g>

  <!-- RIGHT PANEL: 24/24 Suite Cold-Start trust=0 Latency (x in [556..776], 750..1150 ms) -->
  <g font-family="Geist Mono, monospace">
    <text x="610" y="66" fill="{muted}" font-size="10.5" font-weight="700" text-anchor="middle">B. 24/24 SUITE COLD-START LATENCY (ms)</text>

    <!-- Vertical gridlines: 800, 900, 1000, 1100 ms -->
    <g stroke="{grid}" stroke-width="1">
      <line x1="583.5" y1="84" x2="583.5" y2="274"/>
      <line x1="638.5" y1="84" x2="638.5" y2="274"/>
      <line x1="693.5" y1="84" x2="693.5" y2="274"/>
      <line x1="748.5" y1="84" x2="748.5" y2="274"/>
    </g>
    <rect x="556" y="84" width="220" height="190" fill="none" stroke="{axis}" stroke-width="1.1"/>

    <!-- Median 955 ms vertical line (x = 668.8) -->
    <line x1="668.8" y1="84" x2="668.8" y2="274" stroke="{sig}" stroke-width="1.3" stroke-dasharray="4 3"/>
    <text x="674" y="96" fill="{sig}" font-size="9.5" font-weight="700">MEDIAN 955 ms</text>

    <!-- Slice 1: Public Class A (12) 889..1092 ms -> x=632.5..744.1 -->
    <text x="546" y="122" fill="{fg}" font-size="10" font-weight="600" text-anchor="end">Public Class A (12)</text>
    <text x="546" y="135" fill="{subtle}" font-size="9.2" text-anchor="end">889-1,092 ms</text>
    <line x1="632.5" y1="124" x2="744.1" y2="124" stroke="{fg}" stroke-width="4" stroke-linecap="round"/>
    <circle cx="632.5" cy="124" r="4" fill="{fg}"/>
    <circle cx="744.1" cy="124" r="4" fill="{fg}"/>

    <!-- Slice 2: Public Class B (4) 920..1039 ms -> x=649.5..715.0 -->
    <text x="546" y="168" fill="{fg}" font-size="10" font-weight="600" text-anchor="end">Public Class B (4)</text>
    <text x="546" y="181" fill="{subtle}" font-size="9.2" text-anchor="end">920-1,039 ms</text>
    <line x1="649.5" y1="170" x2="715.0" y2="170" stroke="{fg}" stroke-width="4" stroke-linecap="round"/>
    <circle cx="649.5" cy="170" r="4" fill="{fg}"/>
    <circle cx="715.0" cy="170" r="4" fill="{fg}"/>

    <!-- Slice 3: Held-Out Class A (6) 839..1030 ms -> x=605.0..710.0 -->
    <text x="546" y="214" fill="{fg}" font-size="10" font-weight="600" text-anchor="end">Private Class A (6)</text>
    <text x="546" y="227" fill="{subtle}" font-size="9.2" text-anchor="end">839-1,030 ms</text>
    <line x1="605.0" y1="216" x2="710.0" y2="216" stroke="{bar_mid}" stroke-width="4" stroke-linecap="round"/>
    <circle cx="605.0" cy="216" r="4" fill="{bar_mid}"/>
    <circle cx="710.0" cy="216" r="4" fill="{bar_mid}"/>

    <!-- Slice 4: Held-Out Class B (2) 929..950 ms -> x=654.5..666.0 -->
    <text x="546" y="256" fill="{fg}" font-size="10" font-weight="600" text-anchor="end">Private Class B (2)</text>
    <text x="546" y="269" fill="{subtle}" font-size="9.2" text-anchor="end">929-950 ms</text>
    <line x1="654.5" y1="258" x2="666.0" y2="258" stroke="{bar_mid}" stroke-width="4" stroke-linecap="round"/>
    <circle cx="654.5" cy="258" r="4" fill="{bar_mid}"/>
    <circle cx="666.0" cy="258" r="4" fill="{bar_mid}"/>

    <!-- X-axis ticks -->
    <g fill="{subtle}" font-size="9.5" text-anchor="middle">
      <text x="583.5" y="292">800</text>
      <text x="638.5" y="292">900</text>
      <text x="693.5" y="292">1000</text>
      <text x="748.5" y="292">1100</text>
    </g>
    <text x="666" y="310" fill="{muted}" font-size="9.5" text-anchor="middle">23.15s TOTAL · 100% PASS · $0.00 GPU</text>
  </g>
</svg>
"##
    )
}
