// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG diagrams for Dossier #04:
//! Sub-7ms RTX 5090 (SM120) Speculative Step Pipeline, Draft CPU Gap Elimination,
//! CUPTI Target Verify Breakdown, and v17-v19 Two-Tier Roofline Roadmap.

/// Figure 1 (`820x340`): v16.6 Sub-7ms Execution Pipeline (`Pod #65855015`),
/// Draft CPU Planning Gap Elimination (`676 us -> 9-15 us`, `-98.2%` across 4 hosts),
/// and Cross-Host Sealed Step Speed (`9.180 -> 6.985 ms/step`, `15/15` wins).
pub fn build_rtx5090_pipeline_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, grid, hair, plane_bg, plane_fg, plane_sub, bar_mid, sig) =
        if dark {
            (
                "#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#222220", "#262624",
                "#f5f5f3", "#0a0a0a", "#52524e", "#6b7280", "#ef4444",
            )
        } else {
            (
                "#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e6e6e4", "#e4e4e0",
                "#0a0a0a", "#ffffff", "#a3a3a0", "#767670", "#b91c1c",
            )
        };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="30" fill="{fg}" font-family="Geist Mono, monospace" font-size="12" font-weight="700" text-anchor="middle">RTX 5090 (SM120) SUB-7ms STEP PIPELINE &amp; DRAFT CPU GAP FIX (v16.6 · POD #65855015)</text>

  <!-- Top Row: 4-Stage Per-Step Execution Pipeline -->
  <g font-family="Geist Mono, monospace">
    <rect x="20" y="46" width="184" height="78" rx="8" fill="{bg}" stroke="{hair}"/>
    <text x="32" y="66" fill="{subtle}" font-size="9.5" font-weight="600">01 // TARGET VERIFY</text>
    <text x="32" y="84" fill="{fg}" font-size="11" font-weight="700">40L NVFP4 + HC4-MIX</text>
    <text x="32" y="100" fill="{muted}" font-size="9.5">6.257 ms median (88.9%)</text>
    <text x="32" y="114" fill="{subtle}" font-size="9">FlashInfer + Online-FP8</text>

    <line x1="204" y1="85" x2="217" y2="85" stroke="{fg}" stroke-width="1.5"/>
    <polygon points="219,85 213,81.5 213,88.5" fill="{fg}"/>

    <rect x="220" y="46" width="176" height="78" rx="8" fill="{bg}" stroke="{hair}"/>
    <text x="232" y="66" fill="{subtle}" font-size="9.5" font-weight="600">02 // ASYNC FORK-JOIN</text>
    <text x="232" y="84" fill="{fg}" font-size="11" font-weight="700">DFlash2 L36 -&gt; L39</text>
    <text x="232" y="100" fill="{muted}" font-size="9.5">0.009 ms aux overlap</text>
    <text x="232" y="114" fill="{subtle}" font-size="9">Overlapped inside verify</text>

    <line x1="396" y1="85" x2="409" y2="85" stroke="{fg}" stroke-width="1.5"/>
    <polygon points="411,85 405,81.5 405,88.5" fill="{fg}"/>

    <rect x="412" y="46" width="188" height="78" rx="8" fill="{bg}" stroke="{hair}"/>
    <text x="424" y="66" fill="{subtle}" font-size="9.5" font-weight="600">03 // TRITON DRAFT</text>
    <text x="424" y="84" fill="{fg}" font-size="11" font-weight="700">64K + QKV-FP8 (0.661 ms)</text>
    <text x="424" y="100" fill="{sig}" font-size="9.5" font-weight="700">12 us CPU gap (-98.2%)</text>
    <text x="424" y="114" fill="{subtle}" font-size="9">prep 0.010 + commit 0.099</text>

    <line x1="600" y1="85" x2="613" y2="85" stroke="{fg}" stroke-width="1.5"/>
    <polygon points="615,85 609,81.5 609,88.5" fill="{fg}"/>

    <rect x="616" y="46" width="184" height="78" rx="8" fill="{plane_bg}"/>
    <text x="628" y="66" fill="{plane_sub}" font-size="9.5" font-weight="600">04 // SEALED STEP</text>
    <text x="628" y="84" fill="{plane_fg}" font-size="11.5" font-weight="700">6.985 ms/step (1.314x)</text>
    <text x="628" y="100" fill="{plane_sub}" font-size="9.5">463.5 tok/s · 639.6 code</text>
    <text x="628" y="114" fill="{plane_fg}" font-size="9" font-weight="700">-754 MiB VRAM · 15/15 win</text>
  </g>

  <!-- Divider -->
  <line x1="20" y1="138" x2="800" y2="138" stroke="{grid}" stroke-width="1.2"/>
  <line x1="410" y1="146" x2="410" y2="322" stroke="{grid}" stroke-width="1.2"/>

  <!-- Bottom Left: Draft CPU Planning Gap (676 us max -> 170 px; scale: 0.2515 px/us) -->
  <g font-family="Geist Mono, monospace">
    <text x="215" y="160" fill="{muted}" font-size="10" font-weight="700" text-anchor="middle">A. DRAFT CPU PLANNING GAP (us · LOWER = BETTER)</text>

    <text x="24" y="185" fill="{sig}" font-size="9.5" font-weight="700">v16.3 FI (#65126752 · FlashInfer .plan)</text>
    <text x="394" y="185" fill="{sig}" font-size="9.5" font-weight="700" text-anchor="end">676 us</text>
    <rect x="24" y="191" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="24" y="191" width="370" height="9" rx="3" fill="{sig}"/>

    <text x="24" y="222" fill="{fg}" font-size="9.5">v16.3 QA (#65124017 · FlashInfer .plan)</text>
    <text x="394" y="222" fill="{muted}" font-size="9.5" text-anchor="end">418 us</text>
    <rect x="24" y="228" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="24" y="228" width="229" height="9" rx="3" fill="{bar_mid}"/>

    <text x="24" y="259" fill="{fg}" font-size="9.5">v16.6 MN / IE / TX (Triton Draft)</text>
    <text x="394" y="259" fill="{fg}" font-size="9.5" font-weight="600" text-anchor="end">9–15 us</text>
    <rect x="24" y="265" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="24" y="265" width="8" height="9" rx="3" fill="{fg}"/>

    <text x="24" y="296" fill="{fg}" font-size="9.5" font-weight="700">v16.6 MA (#65855015 · Triton Draft)</text>
    <text x="394" y="296" fill="{fg}" font-size="9.5" font-weight="700" text-anchor="end">12 us (-98.2%)</text>
    <rect x="24" y="302" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="24" y="302" width="7" height="9" rx="3" fill="{fg}"/>
  </g>

  <!-- Bottom Right: RTX 5090 Step Wall Latency (10.0 ms max -> 370 px; scale: 37 px/ms) -->
  <g font-family="Geist Mono, monospace">
    <text x="610" y="160" fill="{muted}" font-size="10" font-weight="700" text-anchor="middle">B. STEP WALL LATENCY (ms/step · LOWER = FASTER)</text>

    <text x="426" y="185" fill="{muted}" font-size="9.5">Stock Arm A (MA #65855015)</text>
    <text x="796" y="185" fill="{muted}" font-size="9.5" text-anchor="end">9.180 ms</text>
    <rect x="426" y="191" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="426" y="191" width="340" height="9" rx="3" fill="{bar_mid}"/>

    <text x="426" y="222" fill="{fg}" font-size="9.5">v16.6 MN (#65226531 · 1.379x)</text>
    <text x="796" y="222" fill="{fg}" font-size="9.5" text-anchor="end">7.952 ms</text>
    <rect x="426" y="228" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="426" y="228" width="294" height="9" rx="3" fill="{bar_mid}"/>

    <text x="426" y="259" fill="{fg}" font-size="9.5">v16.3 FI (#65126752 · 1.175x)</text>
    <text x="796" y="259" fill="{fg}" font-size="9.5" text-anchor="end">7.808 ms</text>
    <rect x="426" y="265" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="426" y="265" width="289" height="9" rx="3" fill="{fg}"/>

    <text x="426" y="296" fill="{sig}" font-size="9.5" font-weight="700">v16.6 MA (#65855015 · 15/15 wins)</text>
    <text x="796" y="296" fill="{sig}" font-size="9.5" font-weight="700" text-anchor="end">6.985 ms (-23.9%)</text>
    <rect x="426" y="302" width="370" height="9" rx="3" fill="{grid}"/>
    <rect x="426" y="302" width="258" height="9" rx="3" fill="{sig}"/>
  </g>
</svg>
"##
    )
}

/// Figure 2 (`820x340`): Left Panel = CUPTI Target Verify Kernel Share (`8.017 ms/step` device sum),
/// Right Panel = Two-Tier `v17-v19` Roofline Progression (`6.985 ms -> ~5.7-6.0 ms -> v18-v19`).
pub fn build_rtx5090_cupti_roadmap_svg(dark: bool) -> String {
    let (bg, card, fg, muted, subtle, grid, hair, plane_bg, plane_fg, plane_sub, bar_mid, sig) =
        if dark {
            (
                "#080808", "#121212", "#f5f5f3", "#b0b0ac", "#969690", "#222220", "#262624",
                "#f5f5f3", "#0a0a0a", "#52524e", "#6b7280", "#ef4444",
            )
        } else {
            (
                "#ffffff", "#f7f7f6", "#0a0a0a", "#4b5158", "#5c6066", "#e6e6e4", "#e4e4e0",
                "#0a0a0a", "#ffffff", "#a3a3a0", "#767670", "#b91c1c",
            )
        };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="30" fill="{fg}" font-family="Geist Mono, monospace" font-size="12" font-weight="700" text-anchor="middle">CUPTI TARGET VERIFY DISSECTION (8.017 ms DEVICE) &amp; v17-v19 TWO-TIER ROOFLINE</text>

  <!-- Vertical divider -->
  <line x1="428" y1="46" x2="428" y2="322" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: CUPTI Verify Buckets (scale: 10 px/pct on 388 px track) -->
  <g font-family="Geist Mono, monospace">
    <text x="218" y="58" fill="{muted}" font-size="10" font-weight="700" text-anchor="middle">A. TARGET VERIFY KERNELS (8.017 ms/step DEVICE)</text>

    <text x="24" y="84" fill="{fg}" font-size="9.5" font-weight="700">dense_proj_gemm (255 calls)</text>
    <text x="412" y="84" fill="{fg}" font-size="9.5" font-weight="700" text-anchor="end">2.666 ms (33.3%)</text>
    <rect x="24" y="90" width="388" height="10" rx="3" fill="{grid}"/>
    <rect x="24" y="90" width="333" height="10" rx="3" fill="{fg}"/>
    <rect x="24" y="90" width="77" height="10" rx="3" fill="{sig}"/>
    <text x="24" y="112" fill="{sig}" font-size="8.8" font-weight="600">Includes BF16 lm_head: 0.619 ms (7.7%, 92% GDDR7)</text>

    <text x="24" y="136" fill="{fg}" font-size="9.5" font-weight="600">moe_nvfp4 (200 calls · Marlin)</text>
    <text x="412" y="136" fill="{muted}" font-size="9.5" text-anchor="end">1.940 ms (24.2%)</text>
    <rect x="24" y="142" width="388" height="10" rx="3" fill="{grid}"/>
    <rect x="24" y="142" width="242" height="10" rx="3" fill="{bar_mid}"/>

    <text x="24" y="176" fill="{fg}" font-size="9.5" font-weight="600">hc4_norm_residual (288 calls)</text>
    <text x="412" y="176" fill="{muted}" font-size="9.5" text-anchor="end">1.761 ms (22.0%)</text>
    <rect x="24" y="182" width="388" height="10" rx="3" fill="{grid}"/>
    <rect x="24" y="182" width="220" height="10" rx="3" fill="{bar_mid}"/>

    <text x="24" y="216" fill="{fg}" font-size="9.5">other_cuda (329 calls · gemv/kv)</text>
    <text x="412" y="216" fill="{muted}" font-size="9.5" text-anchor="end">0.824 ms (10.3%)</text>
    <rect x="24" y="222" width="388" height="10" rx="3" fill="{grid}"/>
    <rect x="24" y="222" width="103" height="10" rx="3" fill="{bar_mid}"/>

    <text x="24" y="256" fill="{fg}" font-size="9.5">linear_attn_gdn (60 calls · 30L)</text>
    <text x="412" y="256" fill="{muted}" font-size="9.5" text-anchor="end">0.624 ms (7.8%)</text>
    <rect x="24" y="262" width="388" height="10" rx="3" fill="{grid}"/>
    <rect x="24" y="262" width="78" height="10" rx="3" fill="{bar_mid}"/>

    <text x="24" y="296" fill="{muted}" font-size="9.5">full_attn_qsa + copy/sample/ple</text>
    <text x="412" y="296" fill="{subtle}" font-size="9.5" text-anchor="end">0.201 ms (2.5%)</text>
    <rect x="24" y="302" width="388" height="10" rx="3" fill="{grid}"/>
    <rect x="24" y="302" width="25" height="10" rx="3" fill="{subtle}"/>
  </g>

  <!-- RIGHT PANEL: Two-Tier v17-v19 Roadmap -->
  <g font-family="Geist Mono, monospace">
    <text x="620" y="58" fill="{muted}" font-size="10" font-weight="700" text-anchor="middle">B. TWO-TIER ROOFLINE ROADMAP</text>

    <!-- Box 1: v16.6 Observed -->
    <rect x="444" y="70" width="354" height="66" rx="8" fill="{plane_bg}"/>
    <text x="458" y="88" fill="{plane_sub}" font-size="9.2" font-weight="700">v16.6 OBSERVED · SEALED ON SILICON</text>
    <text x="458" y="106" fill="{plane_fg}" font-size="11" font-weight="700">6.985 ms/step · 463.5 tok/s (639.6 code)</text>
    <text x="458" y="123" fill="{plane_sub}" font-size="9">Draft = 10.9% (0.770 ms) -&gt; &lt;=0.15 ms left</text>

    <line x1="621" y1="136" x2="621" y2="152" stroke="{fg}" stroke-width="1.5"/>
    <polygon points="621,155 617.5,149 624.5,149" fill="{fg}"/>

    <!-- Box 2: v17 Tier-1 -->
    <rect x="444" y="156" width="354" height="86" rx="8" fill="{bg}" stroke="{sig}" stroke-width="1.2"/>
    <text x="458" y="174" fill="{sig}" font-size="9.2" font-weight="700">v17 TIER-1 · TARGET + SUFFIX (PROJECTED)</text>
    <text x="458" y="191" fill="{fg}" font-size="10.5" font-weight="700">~5.7-6.0 ms/step · ~550-620 tok/s</text>
    <text x="458" y="207" fill="{muted}" font-size="9">1. Target lm_head FP8/FP4 (~0.34 ms saved)</text>
    <text x="458" y="220" fill="{muted}" font-size="9">2. Live Suffix Skip (22-24% hit) + B=16</text>
    <text x="458" y="233" fill="{muted}" font-size="9">3. HC4+GDN Launch Fusion (301/348 calls)</text>

    <line x1="621" y1="242" x2="621" y2="258" stroke="{fg}" stroke-width="1.5"/>
    <polygon points="621,261 617.5,255 624.5,255" fill="{fg}"/>

    <!-- Box 3: v18-v19 Tier-2 -->
    <rect x="444" y="262" width="354" height="58" rx="8" fill="{bg}" stroke="{hair}"/>
    <text x="458" y="280" fill="{subtle}" font-size="9.2" font-weight="700">v18-v19 TIER-2 · PARADIGM BREAK</text>
    <text x="458" y="297" fill="{fg}" font-size="9.5" font-weight="600">GDN+PLE Narrow Tree (W=8..12) + EAGLE-3</text>
    <text x="458" y="311" fill="{muted}" font-size="9">Multi-user cc&gt;=2..16 Riding Verify overlap</text>
  </g>
</svg>
"##
    )
}

#[cfg(test)]
mod tests {
    use super::{build_rtx5090_cupti_roadmap_svg, build_rtx5090_pipeline_svg};

    #[test]
    fn rtx5090_svgs_are_well_formed_and_theme_distinct() {
        for dark in [false, true] {
            let p = build_rtx5090_pipeline_svg(dark);
            let c = build_rtx5090_cupti_roadmap_svg(dark);
            for svg in [&p, &c] {
                assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
                assert!(!svg.contains("<script"));
            }
            assert!(p.contains("6.985 ms/step"));
            assert!(p.contains("676 us"));
            assert!(c.contains("8.017 ms DEVICE"));
            assert!(c.contains("v17 TIER-1"));
        }
        assert_ne!(
            build_rtx5090_pipeline_svg(false),
            build_rtx5090_pipeline_svg(true)
        );
        assert_ne!(
            build_rtx5090_cupti_roadmap_svg(false),
            build_rtx5090_cupti_roadmap_svg(true)
        );
    }
}
