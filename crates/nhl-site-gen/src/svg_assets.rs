// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Symmetrical, collision-free SVG vector assets and light/dark architectural diagrams.

pub use crate::svg_vprism::build_vprism_favicon_svg as build_favicon_svg;

pub const OG_CARD_SVG: &str = concat!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1200\" height=\"630\" viewBox=\"0 0 1200 630\">\n",
    "  <rect width=\"1200\" height=\"630\" fill=\"#f6f6f3\"/>\n",
    "  <g stroke=\"#d4d4ce\" stroke-width=\"1\">\n",
    "    <line x1=\"0\" y1=\"84\" x2=\"1200\" y2=\"84\"/>\n",
    "    <line x1=\"0\" y1=\"548\" x2=\"1200\" y2=\"548\"/>\n",
    "    <line x1=\"68\" y1=\"0\" x2=\"68\" y2=\"630\"/>\n",
    "    <line x1=\"650\" y1=\"84\" x2=\"650\" y2=\"548\"/>\n",
    "    <line x1=\"1132\" y1=\"0\" x2=\"1132\" y2=\"630\"/>\n",
    "  </g>\n",
    "  <g transform=\"translate(84, 24) scale(0.19)\">\n",
    "    <path fill=\"#0a0a0a\" fill-rule=\"evenodd\" d=\"",
    crate::svg_vprism::vprism_master_path_d!(),
    "\"/>\n",
    "  </g>\n",
    "  <text x=\"134\" y=\"51\" fill=\"#0a0a0a\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"700\">NoHuman Lab</text>\n",
    "  <text x=\"322\" y=\"50\" fill=\"#767670\" font-family=\"monospace\" font-size=\"16\">// OUTCOME ARCHITECTURE</text>\n",
    "  <text x=\"98\" y=\"256\" fill=\"#b91c1c\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\">SOVEREIGN CREED</text>\n",
    "  <text x=\"98\" y=\"316\" fill=\"#0a0a0a\" font-family=\"sans-serif\" font-size=\"38\" font-weight=\"700\">We do not predict the future.</text>\n",
    "  <text x=\"98\" y=\"368\" fill=\"#0a0a0a\" font-family=\"sans-serif\" font-size=\"38\" font-weight=\"700\">We author it.</text>\n",
    "  <text x=\"98\" y=\"420\" fill=\"#525860\" font-family=\"monospace\" font-size=\"16\">Outcome-enforcing AI · Hardware &amp; Lean 4 verified</text>\n",
    "  <g transform=\"translate(766, 192) scale(1.24)\">\n",
    "    <circle cx=\"100\" cy=\"100\" r=\"95\" fill=\"none\" stroke=\"#d4d4ce\" stroke-width=\"1\" stroke-dasharray=\"4 4\"/>\n",
    "    <path fill=\"#0a0a0a\" fill-rule=\"evenodd\" d=\"",
    crate::svg_vprism::vprism_master_path_d!(),
    "\"/>\n",
    "  </g>\n",
    "  <text x=\"682\" y=\"132\" fill=\"#0a0a0a\" font-family=\"monospace\" font-size=\"13\" font-weight=\"700\">01 // APEX CROWN</text>\n",
    "  <text x=\"682\" y=\"150\" fill=\"#525860\" font-family=\"monospace\" font-size=\"12\">1 Human Principal</text>\n",
    "  <text x=\"1104\" y=\"132\" fill=\"#b91c1c\" font-family=\"monospace\" font-size=\"13\" font-weight=\"700\" text-anchor=\"end\">03 // KEYSTONE</text>\n",
    "  <text x=\"1104\" y=\"150\" fill=\"#525860\" font-family=\"monospace\" font-size=\"12\" text-anchor=\"end\">Rehoboam · --trust=0</text>\n",
    "  <text x=\"682\" y=\"500\" fill=\"#0a0a0a\" font-family=\"monospace\" font-size=\"13\" font-weight=\"700\">02 // 6 OFF-AXIS</text>\n",
    "  <text x=\"682\" y=\"518\" fill=\"#525860\" font-family=\"monospace\" font-size=\"12\">2 Core · 4 Cartridges</text>\n",
    "  <text x=\"1104\" y=\"500\" fill=\"#0a0a0a\" font-family=\"monospace\" font-size=\"13\" font-weight=\"700\" text-anchor=\"end\">04 // SEALED</text>\n",
    "  <text x=\"1104\" y=\"518\" fill=\"#525860\" font-family=\"monospace\" font-size=\"12\" text-anchor=\"end\">SHA-256 Reproducible</text>\n",
    "</svg>\n"
);

pub const fn build_og_card_svg() -> &'static str {
    OG_CARD_SVG
}

pub const GAUGE_1_SVG: &str = r##"<svg class="gauge-viz" viewBox="0 0 220 22" preserveAspectRatio="xMinYMid meet" fill="none" aria-hidden="true">
  <rect x="0" y="4" width="216" height="6" rx="2" fill="currentColor"/>
  <rect x="0" y="14" width="55" height="4" rx="1.5" fill="currentColor" fill-opacity="0.28"/>
  <line x1="55" y1="12" x2="55" y2="20" stroke="currentColor" stroke-width="1"/>
</svg>"##;

pub const GAUGE_2_SVG: &str = r##"<svg class="gauge-viz" viewBox="0 0 220 22" preserveAspectRatio="xMinYMid meet" fill="none" aria-hidden="true">
  <rect x="0" y="6" width="132" height="10" rx="2" fill="currentColor"/>
  <rect x="134" y="6" width="82" height="10" rx="2" stroke="var(--signal)" stroke-width="1" stroke-dasharray="3 2"/>
  <line x1="134" y1="2" x2="134" y2="20" stroke="var(--signal)" stroke-width="1.5"/>
</svg>"##;

pub fn gauge_3_svg() -> String {
    let mut s = String::from(
        r##"<svg class="gauge-viz" viewBox="0 0 220 22" preserveAspectRatio="xMinYMid meet" fill="none" aria-hidden="true">"##,
    );
    for i in 0..24 {
        s.push_str(&format!(
            r##"<rect x="{}" y="6" width="6.5" height="10" rx="1" fill="currentColor"/>"##,
            i * 9
        ));
    }
    s.push_str("</svg>");
    s
}

pub fn gauge_4_svg() -> String {
    let mut s = String::from(
        r##"<svg class="gauge-viz" viewBox="0 0 220 22" preserveAspectRatio="xMinYMid meet" fill="none" aria-hidden="true">"##,
    );
    for i in 0..10 {
        s.push_str(&format!(
            r##"<circle cx="{}" cy="11" r="3.2" fill="var(--signal)"/>"##,
            6 + i * 13
        ));
    }
    s.push_str(r##"<line x1="142" y1="2" x2="142" y2="20" stroke="currentColor" stroke-width="2.2"/>"##);
    s.push_str(r##"<circle cx="176" cy="11" r="4" fill="currentColor"/></svg>"##);
    s
}

// All 3 schematics share identical [x=24..296] horizontal span (centered at x=160) & y=84 baseline!
pub const SCHEMATIC_SIM_SVG: &str = r##"<svg viewBox="0 0 320 156" fill="none" aria-hidden="true">
  <circle cx="24" cy="84" r="4.5" fill="currentColor"/>
  <path d="M24 84 C88 84, 112 28, 178 24" stroke="currentColor" stroke-opacity="0.32" stroke-dasharray="3 3" stroke-width="1.2"/>
  <path d="M24 84 C92 84, 120 52, 192 48" stroke="currentColor" stroke-opacity="0.32" stroke-dasharray="3 3" stroke-width="1.2"/>
  <path d="M24 84 C92 84, 120 116, 192 120" stroke="currentColor" stroke-opacity="0.32" stroke-dasharray="3 3" stroke-width="1.2"/>
  <path d="M24 84 C88 84, 112 140, 178 144" stroke="currentColor" stroke-opacity="0.32" stroke-dasharray="3 3" stroke-width="1.2"/>
  <g stroke="var(--signal)" stroke-width="1.6">
    <line x1="174" y1="20" x2="182" y2="28"/><line x1="182" y1="20" x2="174" y2="28"/>
    <line x1="188" y1="44" x2="196" y2="52"/><line x1="196" y1="44" x2="188" y2="52"/>
    <line x1="188" y1="116" x2="196" y2="124"/><line x1="196" y1="116" x2="188" y2="124"/>
    <line x1="174" y1="140" x2="182" y2="148"/><line x1="182" y1="140" x2="174" y2="148"/>
  </g>
  <line x1="24" y1="84" x2="296" y2="84" stroke="currentColor" stroke-width="2.4"/>
  <circle cx="296" cy="84" r="6.5" stroke="currentColor" stroke-width="1.6"/>
  <circle cx="296" cy="84" r="2.6" fill="currentColor"/>
  <text x="296" y="68" fill="currentColor" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="end">SURVIVING PATH</text>
</svg>"##;

pub const SCHEMATIC_SIEVE_SVG: &str = r##"<svg viewBox="0 0 320 156" fill="none" aria-hidden="true">
  <text x="160" y="16" fill="currentColor" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">UNBREAKABLE GATE</text>
  <line x1="146" y1="28" x2="146" y2="72" stroke="currentColor" stroke-width="2.5"/>
  <line x1="146" y1="96" x2="146" y2="144" stroke="currentColor" stroke-width="2.5"/>
  <line x1="174" y1="28" x2="174" y2="74" stroke="currentColor" stroke-width="1.5"/>
  <line x1="174" y1="94" x2="174" y2="144" stroke="currentColor" stroke-width="1.5"/>
  <g stroke="var(--signal)" stroke-width="1.3">
    <line x1="24" y1="42" x2="140" y2="42" stroke-dasharray="3 3"/><circle cx="140" cy="42" r="3" fill="var(--signal)"/>
    <line x1="24" y1="60" x2="140" y2="60" stroke-dasharray="3 3"/><circle cx="140" cy="60" r="3" fill="var(--signal)"/>
    <line x1="24" y1="108" x2="140" y2="108" stroke-dasharray="3 3"/><circle cx="140" cy="108" r="3" fill="var(--signal)"/>
    <line x1="24" y1="126" x2="140" y2="126" stroke-dasharray="3 3"/><circle cx="140" cy="126" r="3" fill="var(--signal)"/>
  </g>
  <line x1="24" y1="84" x2="296" y2="84" stroke="currentColor" stroke-width="2.4"/>
  <polygon points="298,84 289,79 289,89" fill="currentColor"/>
  <text x="296" y="68" fill="currentColor" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="end">100% PROVED</text>
</svg>"##;

pub const SCHEMATIC_LOOP_SVG: &str = r##"<svg viewBox="0 0 320 156" fill="none" aria-hidden="true">
  <path d="M24 30 Q135 74, 296 81" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4 3" stroke-width="1.1"/>
  <path d="M24 138 Q135 94, 296 87" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4 3" stroke-width="1.1"/>
  <path d="M24 84 Q42 28, 60 84 T96 84 Q112 56, 128 84 T160 84 Q174 72, 188 84 T216 84 L296 84" stroke="currentColor" stroke-width="2.2"/>
  <circle cx="296" cy="84" r="4.5" fill="currentColor"/>
  <text x="296" y="68" fill="currentColor" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="end">0.0% ERROR</text>
</svg>"##;

pub fn build_arch_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, hair, plane_bg, plane_fg, plane_sub) = if dark {
        ("#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#242422", "#f5f5f3", "#0a0a0a", "#52524e")
    } else {
        ("#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e6e6e4", "#0a0a0a", "#ffffff", "#a3a3a0")
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="284" viewBox="0 0 820 284">
  <rect width="820" height="284" fill="{bg}"/>
  <rect x="8" y="12" width="804" height="58" rx="10" fill="{plane_bg}"/>
  <text x="410" y="37" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="12.5" font-weight="700" text-anchor="middle">IMMUTABLE VERIFIER PLANE · SHA-256 LOCKED · ZERO SELF-MODIFICATION</text>
  <text x="410" y="56" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="11" text-anchor="middle">Split-Process Clean Room · cuobjdump Binary Audit · Split-Trust Firewall · Lean 4 (--trust=0)</text>
  <g font-family="Geist Mono, monospace">
    <rect x="8" y="88" width="192" height="126" rx="10" fill="{card}"/>
    <text x="24" y="114" fill="{subtle}" font-size="10.5" font-weight="600">01 // SUBSTRATE</text>
    <line x1="24" y1="124" x2="184" y2="124" stroke="{hair}"/>
    <text x="24" y="148" fill="{fg}" font-size="12.5" font-weight="700">Silicon &amp; Proofs</text>
    <text x="24" y="168" fill="{muted}" font-size="11">SM90 CUDA + Lean 4.36</text>
    <text x="24" y="200" fill="{fg}" font-size="10.5" font-weight="600">PRIVATE_PASS GATE</text>
    <rect x="212" y="88" width="192" height="126" rx="10" fill="{card}"/>
    <text x="228" y="114" fill="{subtle}" font-size="10.5" font-weight="600">02 // MEMORY</text>
    <line x1="228" y1="124" x2="388" y2="124" stroke="{hair}"/>
    <text x="228" y="148" fill="{fg}" font-size="12.5" font-weight="700">Clean-Room Recall</text>
    <text x="228" y="168" fill="{muted}" font-size="11">0.20 → 0.93 (+0.73)</text>
    <text x="228" y="200" fill="{fg}" font-size="10.5" font-weight="600">0 CONTAMINATION</text>
    <rect x="416" y="88" width="192" height="126" rx="10" fill="{card}"/>
    <text x="432" y="114" fill="{subtle}" font-size="10.5" font-weight="600">03 // META-CONTROL</text>
    <line x1="432" y1="124" x2="592" y2="124" stroke="{hair}"/>
    <text x="432" y="148" fill="{fg}" font-size="12.5" font-weight="700">UCB + MGM Policy</text>
    <text x="432" y="168" fill="{muted}" font-size="11">3-Gram Shingle Novelty</text>
    <text x="432" y="200" fill="{fg}" font-size="10.5" font-weight="600">DRIFT = 0 (10/10)</text>
    <rect x="620" y="88" width="192" height="126" rx="10" fill="{card}"/>
    <text x="636" y="114" fill="{subtle}" font-size="10.5" font-weight="600">04 // DISTILLATION</text>
    <line x1="636" y1="124" x2="796" y2="124" stroke="{hair}"/>
    <text x="636" y="148" fill="{fg}" font-size="12.5" font-weight="700">Sealed Trajectories</text>
    <text x="636" y="168" fill="{muted}" font-size="11">7B–14B LoRA-GRPO</text>
    <text x="636" y="200" fill="{fg}" font-size="10.5" font-weight="600">MAX REG &lt;= 2.0%</text>
  </g>
  <rect x="8" y="232" width="804" height="38" rx="8" fill="{card}"/>
  <text x="410" y="255" fill="{muted}" font-family="Geist Mono, monospace" font-size="11.5" text-anchor="middle">PLUGGABLE OUTCOME CARTRIDGES · ~90% ARCHITECTURE REUSE ACROSS DOMAINS</text>
</svg>
"##
    )
}

/// 100% Collision-Free, Twin-Card Symmetrical Telemetry Bars:
/// Label left + Value right share a dedicated header row above each full-width track (`width=350`),
/// so bars NEVER collide with numbers at any font metric or zoom level!
pub fn build_inversion_svg(dark: bool) -> String {
    let (bg, card, track, fg, muted, bar_mid, bar_sec, sig) = if dark {
        ("#080808", "#121212", "#1e1e1c", "#f5f5f3", "#b0b0ac", "#5c5c56", "#8e8e88", "#ef4444")
    } else {
        ("#ffffff", "#f7f7f6", "#eaeae6", "#0a0a0a", "#4b5158", "#b8b8b2", "#767670", "#b91c1c")
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="292" viewBox="0 0 820 292">
  <rect width="820" height="292" fill="{bg}"/>

  <!-- Left Twin Card: Execution Latency (x=0..398, inner x=24..374, width=350) -->
  <rect x="0" y="6" width="398" height="280" rx="14" fill="{card}"/>
  <text x="24" y="36" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600">EXECUTION TIME (µs · SHORTER = FASTER)</text>

  <text x="24" y="70" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5">Lab Chip Baseline (H100)</text>
  <text x="374" y="70" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="end">4,045.6 µs</text>
  <rect x="24" y="78" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="24" y="78" width="350" height="11" rx="4" fill="{bar_mid}"/>

  <text x="24" y="122" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5">AI Lab Claim (+28.1%)</text>
  <text x="374" y="122" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600" text-anchor="end">2,907.1 µs</text>
  <rect x="24" y="130" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="24" y="130" width="251" height="11" rx="4" fill="{bar_sec}"/>

  <text x="24" y="174" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600">Prod Baseline (Tuned H200)</text>
  <text x="374" y="174" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="end">2,302.3 µs</text>
  <rect x="24" y="182" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="24" y="182" width="199" height="11" rx="4" fill="{fg}"/>

  <text x="24" y="226" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700">AI Patch in Prod (BLOCKED)</text>
  <text x="374" y="226" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="end">2,590.8 µs (-12.5%)</text>
  <rect x="24" y="234" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="24" y="234" width="224" height="11" rx="4" fill="{sig}"/>

  <!-- Right Twin Card: Memory Footprint (x=422..820, inner x=446..796, width=350) -->
  <rect x="422" y="6" width="398" height="280" rx="14" fill="{card}"/>
  <text x="446" y="36" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600">PEAK MEMORY FOOTPRINT (MiB · SHORTER = LEANER)</text>

  <text x="446" y="70" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700">Unchecked AI Patch (Leak)</text>
  <text x="796" y="70" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="end">3,072.0 MiB</text>
  <rect x="446" y="78" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="446" y="78" width="350" height="11" rx="4" fill="{sig}"/>

  <text x="446" y="122" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5">Standard Baseline (Triton)</text>
  <text x="796" y="122" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="end">2,624.5 MiB</text>
  <rect x="446" y="130" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="446" y="130" width="299" height="11" rx="4" fill="{bar_mid}"/>

  <text x="446" y="174" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600">Target Safety Budget</text>
  <text x="796" y="174" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600" text-anchor="end">2,048.0 MiB</text>
  <rect x="446" y="182" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="446" y="182" width="233" height="11" rx="4" fill="{bar_sec}"/>

  <text x="446" y="226" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700">Our Enforced Gate (-39.0%)</text>
  <text x="796" y="226" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="end">1,602.1 MiB</text>
  <rect x="446" y="234" width="350" height="11" rx="4" fill="{track}"/>
  <rect x="446" y="234" width="182" height="11" rx="4" fill="{fg}"/>
</svg>
"##
    )
}
