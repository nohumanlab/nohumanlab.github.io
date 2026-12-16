// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG diagrams for Dossier #05:
//! The `\p{M}` Blind Spot (`cs-weight-forensics` v0.1.0), pre-tokenizer severing mechanism,
//! counterfactual `--simulate-pm-fix` fertility recovery, 5-lineage 14-model audit,
//! and joint 2x2 SafeTensors dead-sink + WeightSeal Tier A1 proof.

/// Theme palette shared across all Dossier #05 SVGs.
struct WfPalette {
    bg: &'static str,
    card: &'static str,
    fg: &'static str,
    muted: &'static str,
    subtle: &'static str,
    grid: &'static str,
    hair: &'static str,
    plane_bg: &'static str,
    plane_fg: &'static str,
    plane_sub: &'static str,
    bar_mid: &'static str,
    sig: &'static str,
    ok: &'static str,
}

const WF_DARK_PALETTE: WfPalette = WfPalette {
    bg: "#080808",
    card: "#121212",
    fg: "#f5f5f3",
    muted: "#b0b0ac",
    subtle: "#969690",
    grid: "#222220",
    hair: "#262624",
    plane_bg: "#f5f5f3",
    plane_fg: "#0a0a0a",
    plane_sub: "#52524e",
    bar_mid: "#6b7280",
    sig: "#ef4444",
    ok: "#22c55e",
};

const WF_LIGHT_PALETTE: WfPalette = WfPalette {
    bg: "#ffffff",
    card: "#f7f7f6",
    fg: "#0a0a0a",
    muted: "#4b5158",
    subtle: "#5c6066",
    grid: "#e6e6e4",
    hair: "#e4e4e0",
    plane_bg: "#0a0a0a",
    plane_fg: "#ffffff",
    plane_sub: "#a3a3a0",
    bar_mid: "#767670",
    sig: "#b91c1c",
    ok: "#15803d",
};

#[inline]
const fn wf_palette(dark: bool) -> &'static WfPalette {
    if dark {
        &WF_DARK_PALETTE
    } else {
        &WF_LIGHT_PALETTE
    }
}

/// Figure 1 (`820x340`): Pre-tokenizer `\p{M}` severing mechanism on Thai words
/// (`"ที่"`, `"เป็น"`, `"ไม่"`), counterfactual `--simulate-pm-fix` reductions (`-53.85%` Thai,
/// `-22.50%` Arabic), and cross-family Thai fertility (`Typhoon-2.1` `15` vs `Qwen2.5` `26 -> 12`).
pub fn build_wf_pm_split_svg(dark: bool) -> String {
    let WfPalette {
        bg,
        card,
        fg,
        muted,
        subtle,
        grid,
        hair,
        plane_bg,
        plane_fg,
        plane_sub: _,
        bar_mid,
        sig,
        ok,
    } = *wf_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="29" fill="{fg}" font-family="Geist Mono, monospace" font-size="11.5" font-weight="700" text-anchor="middle">THE \p{{M}} BLIND SPOT: PRE-TOKENIZER SEVERANCE &amp; COUNTERFACTUAL RECOVERY ($0.00 GPU)</text>

  <!-- Top Section: Thai Word Trace Across 4 Regimes -->
  <g font-family="Geist Mono, monospace">
    <text x="24" y="49" fill="{muted}" font-size="9.5" font-weight="700">A. PRE-TOKENIZER TRACE ON &quot;ที่&quot; (U+0E17 + U+0E35 + U+0E48) · &quot;เป็น&quot; · &quot;ไม่&quot;</text>

    <!-- Row 1: Qwen baseline -->
    <rect x="20" y="56" width="780" height="24" rx="5" fill="{bg}" stroke="{sig}" stroke-width="1"/>
    <text x="30" y="72" fill="{fg}" font-size="9.5" font-weight="700">Qwen2.5 / Qwen3 / SeaLLMs / DS-R1</text>
    <text x="268" y="72" fill="{sig}" font-size="9">[&quot;ท&quot;|&quot;ี่&quot;] -&gt; 35884, 47171</text>
    <text x="466" y="72" fill="{sig}" font-size="9">[&quot;เป&quot;|&quot;็น&quot;] 123900, 123909</text>
    <text x="646" y="72" fill="{sig}" font-size="9" font-weight="700">1,578 split (61.38%)</text>

    <!-- Row 2: Counterfactual unsafe hotpatch -->
    <rect x="20" y="84" width="780" height="24" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="30" y="100" fill="{fg}" font-size="9.5" font-weight="700">Qwen2.5 (--simulate-pm-fix)</text>
    <text x="268" y="100" fill="{muted}" font-size="9">[&quot;ที่&quot;] -&gt; ID 123828</text>
    <text x="466" y="100" fill="{muted}" font-size="9">[&quot;เป็น&quot;] 124027 · [&quot;ไม่&quot;] 124033</text>
    <text x="646" y="100" fill="{sig}" font-size="9" font-weight="700">UNLOCKS DEAD SINK!</text>

    <!-- Row 3: Native blind Llama-3.1 -->
    <rect x="20" y="112" width="780" height="24" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="30" y="128" fill="{fg}" font-size="9.5" font-weight="700">Llama-3.1-8B (native-blind)</text>
    <text x="268" y="128" fill="{subtle}" font-size="9">[&quot;ท&quot;|&quot;ี่&quot;] -&gt; 36984, 48271</text>
    <text x="466" y="128" fill="{subtle}" font-size="9">exact_vocab_token_id = null</text>
    <text x="646" y="128" fill="{muted}" font-size="9">VN NFD: 33 -&gt; 15 ch</text>

    <!-- Row 4: Typhoon-2.1 & DeepSeek-V3 -->
    <rect x="20" y="140" width="780" height="24" rx="5" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="30" y="156" fill="{fg}" font-size="9.5" font-weight="700">Typhoon-2.1 (SP) / DeepSeek-V3</text>
    <text x="268" y="156" fill="{ok}" font-size="9">[&quot;ที่&quot;] 5332 / DS3 5689</text>
    <text x="466" y="156" fill="{ok}" font-size="9">[&quot;เป็น&quot;] 15319 · [&quot;ไม่&quot;] 18351</text>
    <text x="646" y="156" fill="{ok}" font-size="9" font-weight="700">0% Split · 2,177/2,177</text>

    <!-- Safety banner -->
    <rect x="20" y="169" width="780" height="19" rx="4" fill="{plane_bg}"/>
    <text x="410" y="182" fill="{plane_fg}" font-size="8.8" font-weight="700" text-anchor="middle">SAFETY GATE: Never hot-patch \p{{M}} onto trained weights (routes into dead rows cos &gt;= 0.985). Gate pre-training with script-xray.</text>
  </g>

  <!-- Divider -->
  <line x1="20" y1="196" x2="800" y2="196" stroke="{grid}" stroke-width="1.2"/>
  <line x1="406" y1="202" x2="406" y2="326" stroke="{grid}" stroke-width="1.2"/>

  <!-- Bottom Left: Counterfactual Token Reduction -->
  <g font-family="Geist Mono, monospace">
    <text x="210" y="216" fill="{muted}" font-size="9.5" font-weight="700" text-anchor="middle">B1. QWEN2.5 --simulate-pm-fix FERTILITY</text>

    <text x="24" y="238" fill="{fg}" font-size="9" font-weight="700">Thai (60 ch, 13-&gt;1 chunks)</text>
    <text x="392" y="238" fill="{sig}" font-size="9" font-weight="700" text-anchor="end">26 -&gt; 12 (-53.85%)</text>
    <rect x="24" y="243" width="368" height="7" rx="3" fill="{grid}"/>
    <rect x="24" y="243" width="120" height="7" rx="3" fill="{sig}"/>
    <rect x="24" y="252" width="55" height="7" rx="3" fill="{ok}"/>

    <text x="24" y="276" fill="{fg}" font-size="9" font-weight="700">Arabic voc. (99 ch, 49-&gt;9)</text>
    <text x="392" y="276" fill="{fg}" font-size="9" font-weight="700" text-anchor="end">80 -&gt; 62 (-22.50%)</text>
    <rect x="24" y="281" width="368" height="7" rx="3" fill="{grid}"/>
    <rect x="24" y="281" width="368" height="7" rx="3" fill="{sig}"/>
    <rect x="24" y="290" width="285" height="7" rx="3" fill="{ok}"/>

    <text x="24" y="315" fill="{subtle}" font-size="8.8">Controls untouched: CJK 22-&gt;22 (0.0%) · Latin 14-&gt;14 (0.0%)</text>
  </g>

  <!-- Bottom Right: Thai Baseline Fertility (120 max -> 230 px; scale: 1.9 px/tok) -->
  <g font-family="Geist Mono, monospace">
    <text x="606" y="216" fill="{muted}" font-size="9.5" font-weight="700" text-anchor="middle">B2. THAI SENTENCE FERTILITY (TOKENS · LOWER = BETTER)</text>

    <text x="420" y="236" fill="{ok}" font-size="9" font-weight="700">Typhoon-2.1-4B</text>
    <rect x="546" y="227" width="28" height="10" rx="2" fill="{ok}"/>
    <text x="580" y="236" fill="{ok}" font-size="9" font-weight="700">15 tok (1.07/w)</text>

    <text x="420" y="255" fill="{fg}" font-size="9">DeepSeek-V3 / o200k</text>
    <rect x="546" y="246" width="34" height="10" rx="2" fill="{fg}"/>
    <text x="586" y="255" fill="{fg}" font-size="9">17–18 tok</text>

    <text x="420" y="274" fill="{fg}" font-size="9">Llama-3.1 / Mistral-N</text>
    <rect x="546" y="265" width="47" height="10" rx="2" fill="{bar_mid}"/>
    <text x="599" y="274" fill="{muted}" font-size="9">24–25 tok</text>

    <text x="420" y="293" fill="{sig}" font-size="9" font-weight="700">Qwen2.5 / Qwen3</text>
    <rect x="546" y="284" width="50" height="10" rx="2" fill="{sig}"/>
    <text x="602" y="293" fill="{sig}" font-size="9" font-weight="700">26 tok (12* fixed)</text>

    <text x="420" y="312" fill="{subtle}" font-size="9">OLMoE / SmolLM2 / GPT-2</text>
    <rect x="546" y="303" width="228" height="10" rx="2" fill="{bar_mid}"/>
    <text x="778" y="312" fill="{subtle}" font-size="8.8" text-anchor="end">64–120 tok</text>
  </g>
</svg>
"##
    )
}

/// Figure 2 (`820x340`): Five-lineage 14-model cross-script taxonomy + Joint 2x2
/// tokenizer reachability vs SafeTensors collinear dead-sink proof (`cos >= 0.985`)
/// + `WeightSeal Tier A1` (`0.0` active logit diff) & `OLMoE` (`95.50%` VRAM tiering).
pub fn build_wf_cross_script_svg(dark: bool) -> String {
    let WfPalette {
        bg,
        card,
        fg,
        muted,
        subtle,
        grid,
        hair,
        plane_bg,
        plane_fg,
        plane_sub,
        bar_mid,
        sig,
        ok,
    } = *wf_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="29" fill="{fg}" font-family="Geist Mono, monospace" font-size="11.5" font-weight="700" text-anchor="middle">14-MODEL 5-LINEAGE AUDIT &amp; JOINT 2x2 WEIGHT-SPACE DEAD-SINK PROOF</text>

  <!-- Vertical divider -->
  <line x1="408" y1="44" x2="408" y2="270" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: 5 Tokenizer Lineages (14 Models x 11 Scripts) -->
  <g font-family="Geist Mono, monospace">
    <text x="208" y="56" fill="{muted}" font-size="9.5" font-weight="700" text-anchor="middle">A. FIVE TOKENIZER LINEAGES (14 MODELS x 11 SCRIPTS)</text>

    <rect x="20" y="66" width="376" height="36" rx="6" fill="{bg}" stroke="{sig}" stroke-width="1"/>
    <text x="30" y="81" fill="{sig}" font-size="9.2" font-weight="700">1. Mismatched cl100k_blind (4 Qwen models)</text>
    <text x="30" y="95" fill="{muted}" font-size="8.6">Thai 1,578/2,571 split (61.42%) · Arabic 75/3,635 (2.09%)</text>

    <rect x="20" y="108" width="376" height="36" rx="6" fill="{bg}" stroke="{hair}"/>
    <text x="30" y="123" fill="{fg}" font-size="9.2" font-weight="700">2. Native-Blind cl100k (Llama-3.1, OLMo-2)</text>
    <text x="30" y="137" fill="{muted}" font-size="8.6">No intact Thai words · VN NFD shatters 15 -&gt; 33 chunks</text>

    <rect x="20" y="150" width="376" height="36" rx="6" fill="{bg}" stroke="{hair}"/>
    <text x="30" y="165" fill="{fg}" font-size="9.2" font-weight="700">3. Legacy GPT-2 Blind (GPT-2, OLMoE, SmolLM2)</text>
    <text x="30" y="179" fill="{muted}" font-size="8.6">0–30 Thai tokens · Byte collapse (116–120 Thai, 186 Myanmar)</text>

    <rect x="20" y="192" width="376" height="36" rx="6" fill="{bg}" stroke="{hair}"/>
    <text x="30" y="207" fill="{fg}" font-size="9.2" font-weight="700">4. \p{{M}}-Aware Regex (gpt-oss, Mistral-Nemo, DS-V3)</text>
    <text x="30" y="221" fill="{muted}" font-size="8.6">0 regex splits · IncompleteUtf8 Myanmar 45.73% / 54.10%</text>

    <rect x="20" y="234" width="376" height="36" rx="6" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="30" y="249" fill="{ok}" font-size="9.2" font-weight="700">5. SentencePiece Metaspace (Typhoon-2.1, Mistral-7B)</text>
    <text x="30" y="263" fill="{ok}" font-size="8.6">Typhoon-2.1: 0.00% unreachable across all 10 scripts</text>
  </g>

  <!-- RIGHT PANEL: Joint 2x2 Weight-Space Proof (5 SafeTensors Checkpoints) -->
  <g font-family="Geist Mono, monospace">
    <text x="610" y="56" fill="{muted}" font-size="9.5" font-weight="700" text-anchor="middle">B. JOINT 2x2 SAFETENSORS PROOF (cos &gt;= 0.985)</text>

    <!-- Typhoon-2.1 (2177/2177 active) -->
    <text x="424" y="79" fill="{ok}" font-size="9" font-weight="700">Typhoon-2.1-4B (2,177)</text>
    <text x="796" y="79" fill="{ok}" font-size="9" font-weight="700" text-anchor="end">2,177 act / 0 dead</text>
    <rect x="424" y="84" width="372" height="10" rx="3" fill="{ok}"/>

    <!-- Qwen2.5-3B (992/1579) -->
    <text x="424" y="116" fill="{fg}" font-size="9" font-weight="700">Qwen2.5-3B (2,571)</text>
    <text x="796" y="116" fill="{sig}" font-size="9" font-weight="700" text-anchor="end">992 act / 1,579 dead (1:1)</text>
    <rect x="424" y="121" width="144" height="10" rx="2" fill="{ok}"/>
    <rect x="568" y="121" width="228" height="10" rx="2" fill="{sig}"/>

    <!-- Qwen3-4B (992/1579) -->
    <text x="424" y="153" fill="{fg}" font-size="9" font-weight="700">Qwen3-4B (2,571)</text>
    <text x="796" y="153" fill="{sig}" font-size="9" font-weight="700" text-anchor="end">992 act / 1,579 dead (1:1)</text>
    <rect x="424" y="158" width="144" height="10" rx="2" fill="{ok}"/>
    <rect x="568" y="158" width="228" height="10" rx="2" fill="{sig}"/>

    <!-- SeaLLMs-v3 (986/1585) -->
    <text x="424" y="190" fill="{fg}" font-size="9" font-weight="700">SeaLLMs-v3-1.5B (2,571)</text>
    <text x="796" y="190" fill="{sig}" font-size="9" font-weight="700" text-anchor="end">986 act / 1,585 (&gt;=6 r-dead)</text>
    <rect x="424" y="195" width="143" height="10" rx="2" fill="{ok}"/>
    <rect x="567" y="195" width="4" height="10" fill="{bar_mid}"/>
    <rect x="571" y="195" width="225" height="10" rx="2" fill="{sig}"/>

    <!-- DS-R1-Distill (957/1614) -->
    <text x="424" y="227" fill="{fg}" font-size="9" font-weight="700">DS-R1-Distill-1.5B (2,571)</text>
    <text x="796" y="227" fill="{sig}" font-size="9" font-weight="700" text-anchor="end">957 act / 1,614 (&gt;=35 r-dead)</text>
    <rect x="424" y="232" width="138" height="10" rx="2" fill="{ok}"/>
    <rect x="562" y="232" width="8" height="10" fill="{bar_mid}"/>
    <rect x="570" y="232" width="226" height="10" rx="2" fill="{sig}"/>

    <text x="424" y="262" fill="{subtle}" font-size="8.6">Note: Weight-space counts apply strictly to these 5 SafeTensors checkpoints.</text>
  </g>

  <!-- Bottom Banner: WeightSeal Tier A1 & OLMoE Tiering -->
  <rect x="20" y="278" width="780" height="44" rx="8" fill="{plane_bg}"/>
  <text x="34" y="296" fill="{plane_fg}" font-size="9.5" font-weight="700" font-family="Geist Mono, monospace">REMEDIATION · WEIGHTSEAL TIER A1 (OLMo-2-1B) &amp; MOE-AUDIT (OLMoE-1B-7B, 8-Model 24.42B / 48.85 GB Cohort)</text>
  <text x="34" y="312" fill="{plane_sub}" font-size="9" font-family="Geist Mono, monospace">OLMo-2: 18 dead scrubbed, 11 preserved, 0.0 active logit diff, KL=3.235e-12, Ed25519+ML-DSA-65 · OLMoE: 95.50% VRAM cut @ 299.67 MiB RSS</text>
</svg>
"##
    )
}

#[cfg(test)]
mod tests {
    use super::{build_wf_cross_script_svg, build_wf_pm_split_svg};

    #[test]
    fn weight_forensics_svgs_are_well_formed_and_theme_distinct() {
        for dark in [false, true] {
            let p = build_wf_pm_split_svg(dark);
            let c = build_wf_cross_script_svg(dark);
            for svg in [&p, &c] {
                assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
                assert!(!svg.contains("<script"));
            }
            assert!(p.contains("1,578 split (61.38%)"));
            assert!(p.contains("-53.85%"));
            assert!(c.contains("992 act / 1,579 dead"));
            assert!(c.contains("95.50% VRAM cut"));
        }
        assert_ne!(build_wf_pm_split_svg(false), build_wf_pm_split_svg(true));
        assert_ne!(
            build_wf_cross_script_svg(false),
            build_wf_cross_script_svg(true)
        );
    }
}
