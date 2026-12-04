// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG charts for Dossier #02:
//! Hopper SM90 NVFP4 Grouped MoE Pareto Frontier and Sustained Effective TFLOP/s Roofline.

/// Figure 1 (`820×340`): 1× NVIDIA H200 SXM Pareto Frontier
/// X-axis: EP=1 Dense M=8192 effective TFLOP/s (`0..1150 TF`, higher = faster).
/// Y-axis: Real-weight `Qwen3-30B-A3B-NVFP4` Perplexity Delta vs Marlin (`0.0%..1.8%`, lower = more accurate).
pub fn build_nvfp4_pareto_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, grid, axis, accent, sig) = if dark {
        (
            "#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#222220", "#3a3a36",
            "#a3a39e", "#ef4444",
        )
    } else {
        (
            "#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e6e6e4", "#c6c6c0",
            "#525860", "#b91c1c",
        )
    };
    // Plot box: x in [92..772] (w=680), y in [58..274] (h=216)
    // sx(tf) = 92 + (tf / 1150) * 680
    // sy(ppl) = 274 - (ppl / 1.8) * 216
    // Coordinates verified from verified_h200_sxm_pareto.json:
    //   Marlin W4A16 (255.8 TF, +0.000%):          x=243.3, y=274.0
    //   Fine-Grained Ref (579.0 TF, +0.108%):      x=434.4, y=261.0
    //   Gen 4 Sub-Row W4A8 (603.5 TF, +0.774%):    x=448.9, y=181.1
    //   SM90 W4A16 (631.9 TF, +0.030%):            x=465.6, y=270.4
    //   Gen 3 Per-Token (1009.9 TF, +1.481%):      x=689.2, y=96.3
    //   1.25% Cross-Corpus PPL Gate line:          y=124.0
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="34" fill="{fg}" font-family="Geist Mono, monospace" font-size="12.5" font-weight="700" text-anchor="middle">HOPPER SM90 NVFP4 MoE PARETO FRONTIER (1× NVIDIA H200 SXM · 0/45 SPILLS)</text>

  <!-- Vertical gridlines (TFLOP/s) -->
  <g stroke="{grid}" stroke-width="1">
    <line x1="92" y1="58" x2="92" y2="274"/>
    <line x1="239.8" y1="58" x2="239.8" y2="274"/>
    <line x1="387.7" y1="58" x2="387.7" y2="274"/>
    <line x1="535.5" y1="58" x2="535.5" y2="274"/>
    <line x1="683.3" y1="58" x2="683.3" y2="274"/>
  </g>
  <!-- Horizontal gridlines (PPL delta) -->
  <g stroke="{grid}" stroke-width="1">
    <line x1="92" y1="274" x2="772" y2="274"/>
    <line x1="92" y1="214" x2="772" y2="214"/>
    <line x1="92" y1="154" x2="772" y2="154"/>
    <line x1="92" y1="94" x2="772" y2="94"/>
  </g>
  <!-- 1.25% Cross-Corpus Real-Weight PPL Gate -->
  <line x1="92" y1="124" x2="772" y2="124" stroke="{sig}" stroke-width="1.3" stroke-dasharray="5 4"/>
  <text x="100" y="117" fill="{sig}" font-family="Geist Mono, monospace" font-size="10" font-weight="700" text-anchor="start">1.25% CROSS-CORPUS PPL GATE (&lt;=1.25% PASS)</text>

  <!-- Plot frame -->
  <rect x="92" y="58" width="680" height="216" fill="none" stroke="{axis}" stroke-width="1.2"/>

  <!-- X-axis ticks -->
  <g fill="{subtle}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="middle">
    <text x="92" y="294">0 TF</text>
    <text x="239.8" y="294">250 TF</text>
    <text x="387.7" y="294">500 TF</text>
    <text x="535.5" y="294">750 TF</text>
    <text x="683.3" y="294">1,000 TF</text>
  </g>
  <text x="432" y="318" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="600" text-anchor="middle">EFFECTIVE THROUGHPUT @ EP=1 DENSE M=8192 (TFLOP/s · RIGHT = FASTER)</text>

  <!-- Y-axis ticks -->
  <g fill="{subtle}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="end">
    <text x="82" y="278">+0.0%</text>
    <text x="82" y="218">+0.5%</text>
    <text x="82" y="158">+1.0%</text>
    <text x="82" y="98">+1.5%</text>
  </g>
  <text x="26" y="166" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" font-weight="600" text-anchor="middle" transform="rotate(-90 26 166)">QWEN3 PPL Δ (LOWER = BETTER)</text>

  <!-- Pareto envelope polyline: SM90 W4A16 -> Gen 4 Sub-Row -> Gen 3 Per-Token -->
  <polyline points="465.6,270.4 448.9,181.1 689.2,96.3" fill="none" stroke="{accent}" stroke-width="1.6" stroke-dasharray="4 3"/>

  <!-- Point 1: Marlin W4A16 baseline -->
  <circle cx="243.3" cy="274" r="5.5" fill="{subtle}" stroke="{card}" stroke-width="1.5"/>
  <text x="243.3" y="256" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="middle">Marlin W4A16</text>
  <text x="243.3" y="243" fill="{subtle}" font-family="Geist Mono, monospace" font-size="9.5" text-anchor="middle">255.8 TF · +0.00%</text>

  <!-- Point 2: Fine-Grained Blockwise Reference -->
  <circle cx="434.4" cy="261" r="5.5" fill="{accent}" stroke="{card}" stroke-width="1.5"/>
  <text x="422" y="249" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="end">Fine-Grained Ref.</text>
  <text x="422" y="236" fill="{subtle}" font-family="Geist Mono, monospace" font-size="9.5" text-anchor="end">579.0 TF · +0.11%</text>

  <!-- Point 3: SM90 W4A16 -->
  <circle cx="465.6" cy="270.4" r="6" fill="{fg}" stroke="{card}" stroke-width="1.5"/>
  <text x="479" y="264" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="start">SM90 W4A16 (2.47×)</text>
  <text x="479" y="251" fill="{muted}" font-family="Geist Mono, monospace" font-size="9.5" text-anchor="start">631.9 TF · +0.030% PPL</text>

  <!-- Point 4: Gen 4 Sub-Row W4A8 Default -->
  <circle cx="448.9" cy="181.1" r="6.5" fill="{fg}" stroke="{card}" stroke-width="1.8"/>
  <text x="462" y="180" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="start">Gen 4 Sub-Row W4A8 (Default)</text>
  <text x="462" y="194" fill="{muted}" font-family="Geist Mono, monospace" font-size="9.5" text-anchor="start">603.5 TF · +0.774% PPL · PASSES &lt;=1.25%</text>

  <!-- Point 5: Gen 3 Per-Token W4A8 (1.01 PF/s) -->
  <circle cx="689.2" cy="96.3" r="6.5" fill="{sig}" stroke="{card}" stroke-width="1.8"/>
  <text x="676" y="88" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="end">Gen 3 Per-Token W4A8 (1.01 PF/s)</text>
  <text x="676" y="102" fill="{sig}" font-family="Geist Mono, monospace" font-size="9.5" text-anchor="end">1,009.9 TF (3.95×) · +1.481% PPL DRIFT</text>
</svg>
"##
    )
}

/// Figure 2 (`820×330`): Sustained Effective TFLOP/s Across EP=8 & EP=1 Batch Regimes on H200 SXM
/// Compares `Gen 4 Sub-Row W4A8` vs `Gen 3 Per-Token W4A8` against the `989.4 TF` H200 BF16 Dense Peak.
pub fn build_nvfp4_roofline_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, grid, axis, bar_blk, sig) = if dark {
        (
            "#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#222220", "#3a3a36",
            "#7a7a74", "#ef4444",
        )
    } else {
        (
            "#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e6e6e4", "#c6c6c0",
            "#767670", "#b91c1c",
        )
    };
    // Plot box: x in [86..776] (w=690), y in [58..262] (h=204), max_y = 1150 TF
    // sy(tf) = 262 - (tf / 1150) * 204
    //   989.4 TF (BF16 Peak): y = 86.5
    //   1000 TF:              y = 84.6
    //   750 TF:               y = 129.0
    //   500 TF:               y = 173.3
    //   250 TF:               y = 217.7
    // Bar pairs (center x = 86 + (idx + 0.5) * 138 = 155, 293, 431, 569, 707; bar width=36, gap=6):
    //   EP=8 M=512:  109.9 TF (y=242.5, h=19.5)  | 110.6 TF (y=242.4, h=19.6)
    //   EP=8 M=2048: 291.0 TF (y=210.4, h=51.6)  | 361.4 TF (y=197.9, h=64.1)
    //   EP=8 M=4096: 416.5 TF (y=188.1, h=73.9)  | 571.4 TF (y=160.6, h=101.4)
    //   EP=8 M=8192: 502.0 TF (y=173.0, h=89.0)  | 774.0 TF (y=124.7, h=137.3)
    //   EP=1 M=8192: 603.5 TF (y=154.9, h=107.1) | 1009.9 TF (y=82.9, h=179.1)
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="330" viewBox="0 0 820 330">
  <rect width="820" height="330" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="318" rx="14" fill="{card}"/>
  <text x="410" y="34" fill="{fg}" font-family="Geist Mono, monospace" font-size="12.5" font-weight="700" text-anchor="middle">SUSTAINED EFFECTIVE TFLOP/s ACROSS MoE REGIMES (H200 SXM · 0/45 SPILLS)</text>

  <!-- Horizontal gridlines -->
  <g stroke="{grid}" stroke-width="1">
    <line x1="86" y1="262" x2="776" y2="262"/>
    <line x1="86" y1="217.7" x2="776" y2="217.7"/>
    <line x1="86" y1="173.3" x2="776" y2="173.3"/>
    <line x1="86" y1="129.0" x2="776" y2="129.0"/>
  </g>
  <!-- H200 Dense BF16 Peak Line (989.4 TF) -->
  <line x1="86" y1="86.5" x2="776" y2="86.5" stroke="{sig}" stroke-width="1.4" stroke-dasharray="6 4"/>
  <text x="96" y="79" fill="{sig}" font-family="Geist Mono, monospace" font-size="10" font-weight="700">H200 DENSE BF16 PEAK (989.4 TF) — SURPASSED VIA FP8 WGMMA AT 1,009.9 TF</text>

  <!-- Plot frame -->
  <rect x="86" y="58" width="690" height="204" fill="none" stroke="{axis}" stroke-width="1.2"/>

  <!-- Y-axis ticks -->
  <g fill="{subtle}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="end">
    <text x="76" y="266">0 TF</text>
    <text x="76" y="221.7">250 TF</text>
    <text x="76" y="177.3">500 TF</text>
    <text x="76" y="133.0">750 TF</text>
    <text x="76" y="88.6">1,000 TF</text>
  </g>

  <!-- Slot 1: EP=8 M=512 -->
  <rect x="116" y="242.5" width="36" height="19.5" rx="3" fill="{bar_blk}"/>
  <text x="134" y="236" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="middle">110</text>
  <rect x="158" y="242.4" width="36" height="19.6" rx="3" fill="{fg}"/>
  <text x="176" y="236" fill="{fg}" font-family="Geist Mono, monospace" font-size="10" font-weight="600" text-anchor="middle">111</text>
  <text x="155" y="282" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="middle">EP=8 M=512</text>

  <!-- Slot 2: EP=8 M=2048 -->
  <rect x="254" y="210.4" width="36" height="51.6" rx="3" fill="{bar_blk}"/>
  <text x="272" y="204" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="middle">291</text>
  <rect x="296" y="197.9" width="36" height="64.1" rx="3" fill="{fg}"/>
  <text x="314" y="191" fill="{fg}" font-family="Geist Mono, monospace" font-size="10" font-weight="600" text-anchor="middle">361</text>
  <text x="293" y="282" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="middle">EP=8 M=2048</text>

  <!-- Slot 3: EP=8 M=4096 -->
  <rect x="392" y="188.1" width="36" height="73.9" rx="3" fill="{bar_blk}"/>
  <text x="410" y="181" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="middle">417</text>
  <rect x="434" y="160.6" width="36" height="101.4" rx="3" fill="{fg}"/>
  <text x="452" y="154" fill="{fg}" font-family="Geist Mono, monospace" font-size="10" font-weight="600" text-anchor="middle">571</text>
  <text x="431" y="282" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="middle">EP=8 M=4096</text>

  <!-- Slot 4: EP=8 M=8192 -->
  <rect x="530" y="173.0" width="36" height="89.0" rx="3" fill="{bar_blk}"/>
  <text x="548" y="166" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="middle">502</text>
  <rect x="572" y="124.7" width="36" height="137.3" rx="3" fill="{fg}"/>
  <text x="590" y="118" fill="{fg}" font-family="Geist Mono, monospace" font-size="10" font-weight="600" text-anchor="middle">774</text>
  <text x="569" y="282" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5" text-anchor="middle">EP=8 M=8192</text>

  <!-- Slot 5: EP=1 M=8192 (breaks 1.01 PF/s!) -->
  <rect x="668" y="154.9" width="36" height="107.1" rx="3" fill="{bar_blk}"/>
  <text x="686" y="148" fill="{muted}" font-family="Geist Mono, monospace" font-size="10" text-anchor="middle">604</text>
  <rect x="710" y="82.9" width="36" height="179.1" rx="3" fill="{sig}"/>
  <text x="728" y="76" fill="{sig}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="middle">1,010</text>
  <text x="707" y="282" fill="{fg}" font-family="Geist Mono, monospace" font-size="10.5" font-weight="700" text-anchor="middle">EP=1 M=8192</text>

  <!-- Legend -->
  <rect x="198" y="300" width="11" height="11" rx="2" fill="{bar_blk}"/>
  <text x="215" y="309.5" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5">Gen 4 Sub-Row W4A8 (Default · &lt;=1% PPL)</text>
  <rect x="546" y="300" width="11" height="11" rx="2" fill="{fg}"/>
  <text x="563" y="309.5" fill="{muted}" font-family="Geist Mono, monospace" font-size="10.5">Gen 3 Per-Token W4A8 (1,009.9 TF Peak)</text>
</svg>
"##
    )
}
