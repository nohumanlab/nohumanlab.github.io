// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG diagrams for Dossier #08:
//! 2026 Thai & Southeast Asian Open-LLM Tokenizer Hygiene Index (`40` pinned HF models,
//! `4` honest skips, `0` GPU spend): Thai reachability across Metaspace leaders, `151K` Qwen3
//! cohort (`10` shared `aeb13307`), and `248K` cohort, plus cross-script SEA audit (`Thai`,
//! `Myanmar`, `Khmer`, `Indic`, `Arabic`).

/// Theme palette matching Dossier #05–#07 Swiss-editorial light/dark tokens.
struct SeaTokPalette {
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
    warn: &'static str,
    ok: &'static str,
}

const SEA_TOK_DARK: SeaTokPalette = SeaTokPalette {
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
    warn: "#f59e0b",
    ok: "#22c55e",
};

const SEA_TOK_LIGHT: SeaTokPalette = SeaTokPalette {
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
    warn: "#b45309",
    ok: "#15803d",
};

#[inline]
const fn sea_tok_palette(dark: bool) -> &'static SeaTokPalette {
    if dark {
        &SEA_TOK_DARK
    } else {
        &SEA_TOK_LIGHT
    }
}

/// Figure 1 (`820x360`): Thai Reachability & `\p{M}` Recovery across 40 audited models
/// (`6` 100.00% leaders vs `151K` Qwen3 cohort vs `248K` cohort + `pm_fix` fertility + `UNSAFE_TO_HOTPATCH`).
pub fn build_sea_tokenizer_reachability_svg(dark: bool) -> String {
    let SeaTokPalette {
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
        warn,
        ok,
    } = *sea_tok_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="360" viewBox="0 0 820 360">
  <rect width="820" height="360" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="348" rx="14" fill="{card}"/>
  <text x="410" y="28" fill="{fg}" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">2026 THAI &amp; SEA TOKENIZER INDEX: THAI REACHABILITY &amp; \p{{M}} RECOVERY ($0.00 GPU)</text>

  <line x1="408" y1="42" x2="408" y2="296" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: Thai Vocabulary Reachability (max bar 376 px = 100%) -->
  <g font-family="Geist Mono, monospace">
    <text x="20" y="54" fill="{muted}" font-size="9" font-weight="700">A. THAI REACHABILITY ACROSS 40 PINNED MODELS</text>

    <text x="20" y="75" fill="{ok}" font-size="8.6" font-weight="700">6 Leaders (SP Metaspace / SeaLLM-v2.5)</text>
    <text x="396" y="75" fill="{ok}" font-size="8.4" font-weight="700" text-anchor="end">100.00% (0 unr.)</text>
    <rect x="20" y="81" width="376" height="9" rx="3" fill="{ok}"/>
    <text x="20" y="101" fill="{muted}" font-size="7.7">Typhoon-2.1 · Gemma-SEA-LION-v3/v4/v5 · Nemotron-v5 · SeaLLM-v2.5</text>

    <text x="20" y="121" fill="{fg}" font-size="8.6" font-weight="700">PM-Aware BPE (Nemotron-v4.8, gpt-oss, DS-V3)</text>
    <text x="396" y="121" fill="{fg}" font-size="8.4" font-weight="700" text-anchor="end">98.4–99.3% reach.</text>
    <rect x="20" y="127" width="371" height="9" rx="2" fill="{ok}"/>
    <rect x="391" y="127" width="5" height="9" rx="1" fill="{warn}"/>
    <text x="20" y="147" fill="{muted}" font-size="7.7">v4.8: 563/567 (4 unr.) · gpt-oss: 1,545/1,561 · DS-V3: 1,247/1,267</text>

    <text x="20" y="167" fill="{fg}" font-size="8.6" font-weight="700">151K Qwen Cohort (20 TH/SEA + 3 Global)</text>
    <text x="396" y="167" fill="{sig}" font-size="8.4" font-weight="700" text-anchor="end">38.58% (1,579/2,571)</text>
    <rect x="20" y="173" width="145" height="9" rx="2" fill="{ok}"/>
    <rect x="165" y="173" width="231" height="9" rx="2" fill="{sig}"/>
    <text x="20" y="193" fill="{muted}" font-size="7.7">1,578 \p{{M}} split + 1 UTF-8 · 10 TH repos clone Qwen3-4B (aeb13307)</text>

    <text x="20" y="213" fill="{fg}" font-size="8.6" font-weight="700">248K cl100k_blind Cohort (5 TH/SEA)</text>
    <text x="396" y="213" fill="{sig}" font-size="8.4" font-weight="700" text-anchor="end">35.69% (3,692/5,741)</text>
    <rect x="20" y="219" width="134" height="9" rx="2" fill="{ok}"/>
    <rect x="154" y="219" width="242" height="9" rx="2" fill="{sig}"/>
    <text x="20" y="239" fill="{muted}" font-size="7.7">Pathumma-4.0 / Vision-3.0 · Qwen-SEA-LION-v5-9B / 27B / 397B-A17B</text>

    <text x="20" y="259" fill="{fg}" font-size="8.6" font-weight="700">Legacy / Byte Edge Cases (2 TH Models)</text>
    <text x="396" y="259" fill="{sig}" font-size="8.4" font-weight="700" text-anchor="end">16.87% / 1.19% reach.</text>
    <rect x="20" y="265" width="63" height="9" rx="2" fill="{ok}"/>
    <rect x="83" y="265" width="313" height="9" rx="2" fill="{sig}"/>
    <text x="20" y="285" fill="{subtle}" font-size="7.7">openthaigpt-1.0 (6,899/8,299 shadowed) · Pathumma-3.1 (83/84 UTF-8)</text>
  </g>

  <!-- RIGHT PANEL: Shared Hash, Fertility & Honest Skips -->
  <g font-family="Geist Mono, monospace">
    <text x="420" y="54" fill="{muted}" font-size="9" font-weight="700">B. SHARED DNA, \p{{M}} FERTILITY &amp; HONEST SKIPS</text>

    <rect x="420" y="63" width="380" height="60" rx="6" fill="{bg}" stroke="{sig}" stroke-width="1"/>
    <text x="430" y="79" fill="{sig}" font-size="8.4" font-weight="700">10 THAI MODELS SHARE IDENTICAL Qwen3-4B tokenizer.json</text>
    <text x="430" y="95" fill="{fg}" font-size="8">SHA-256: aeb13307a71acd8f (151,669 vocab · 151,387 merges)</text>
    <text x="430" y="111" fill="{muted}" font-size="7.7">Typhoon-2.5 · ThaiLLM-8B/30B · THaLLE-0.2 · Pathumma-v2/v3 · OTG</text>

    <text x="420" y="142" fill="{muted}" font-size="8.5" font-weight="700">THAI BENCHMARK FERTILITY (60 CHARS · BASELINE vs pm_fix)</text>

    <!-- Fertility rows: label 420..524, bar 528..658 (max 130 px = 26 tok), text 664..800 -->
    <text x="420" y="162" fill="{ok}" font-size="8.2" font-weight="700">Metaspace (6)</text>
    <rect x="528" y="153" width="75" height="9" rx="2" fill="{ok}"/>
    <text x="664" y="162" fill="{ok}" font-size="8.2" font-weight="700">15–16 tok (native)</text>

    <text x="420" y="186" fill="{fg}" font-size="8.2" font-weight="700">151K Cohort (23)</text>
    <rect x="528" y="176" width="130" height="5" rx="2" fill="{sig}"/>
    <rect x="528" y="183" width="60" height="5" rx="2" fill="{ok}"/>
    <text x="664" y="186" fill="{sig}" font-size="8.2" font-weight="700">26 -&gt; 12 (-53.85%)</text>

    <text x="420" y="210" fill="{fg}" font-size="8.2" font-weight="700">248K Cohort (5)</text>
    <rect x="528" y="200" width="130" height="5" rx="2" fill="{sig}"/>
    <rect x="528" y="207" width="55" height="5" rx="2" fill="{ok}"/>
    <text x="664" y="210" fill="{sig}" font-size="8.2" font-weight="700">26 -&gt; 11 (-57.69%)</text>

    <text x="420" y="234" fill="{subtle}" font-size="8.2">Pathumma-v3.1</text>
    <rect x="528" y="225" width="130" height="9" rx="2" fill="{bar_mid}"/>
    <text x="664" y="234" fill="{subtle}" font-size="8.1">118 tok (6/8/6 byte)</text>

    <rect x="420" y="248" width="380" height="44" rx="6" fill="{bg}" stroke="{hair}"/>
    <text x="430" y="264" fill="{fg}" font-size="8.2" font-weight="700">4 HONEST SKIPS (NO ROOT tokenizer.json IN REPO)</text>
    <text x="430" y="280" fill="{muted}" font-size="7.7">Pathumma-1.0 · Pathumma-4.1 (tiktoken) · ThaiLLM-27B-Pre · khammoon</text>
  </g>

  <!-- BOTTOM SAFETY BANNER -->
  <rect x="20" y="302" width="780" height="42" rx="8" fill="{plane_bg}"/>
  <text x="32" y="319" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="8.6" font-weight="700">UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS: Fix [\p{{L}}\p{{M}}]+ BEFORE pre-training; NEVER patch trained weights</text>
  <text x="32" y="334" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="8.1">Hot-patching trained checkpoints unlocks cos &gt;= 0.985 dead sinks. Gate CI with cs-weight-forensics script-xray.</text>
</svg>
"##
    )
}

/// Figure 2 (`820x360`): Cross-Script SEA Comparison (`Thai`, `Myanmar`, `Khmer` unreachable
/// rates across `Gemma-SEA-LION-v5`, `Typhoon-2.1`, `SeaLLM-v2.5`, `Nemotron-SEA-LION-v4.8`,
/// `Sailor2`, `SeaLLMs-v3`, `Qwen-SEA-LION-v5` / `Pathumma-4.0`, and edge cases).
pub fn build_sea_tokenizer_cross_script_svg(dark: bool) -> String {
    let SeaTokPalette {
        bg,
        card,
        fg,
        muted,
        subtle: _,
        grid,
        hair,
        plane_bg,
        plane_fg,
        plane_sub,
        bar_mid,
        sig,
        warn,
        ok,
    } = *sea_tok_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="360" viewBox="0 0 820 360">
  <rect width="820" height="360" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="348" rx="14" fill="{card}"/>
  <text x="410" y="28" fill="{fg}" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">CROSS-SCRIPT SEA AUDIT: THAI / MYANMAR / KHMER UNREACHABLE RATES ($0.00 GPU)</text>

  <!-- Column Headers -->
  <g font-family="Geist Mono, monospace">
    <text x="24" y="52" fill="{muted}" font-size="8.4" font-weight="700">MODEL / COHORT</text>
    <text x="228" y="52" fill="{muted}" font-size="8.4" font-weight="700">CLASS</text>
    <text x="314" y="52" fill="{muted}" font-size="8.4" font-weight="700">THAI UNREACH.</text>
    <text x="478" y="52" fill="{muted}" font-size="8.4" font-weight="700">MYANMAR UNREACH.</text>
    <text x="642" y="52" fill="{muted}" font-size="8.4" font-weight="700">KHMER UNREACH.</text>
    <line x1="20" y1="59" x2="800" y2="59" stroke="{grid}" stroke-width="1.2"/>

    <!-- Row 1: Gemma-SEA-LION-v5 / Typhoon-2.1 -->
    <rect x="20" y="65" width="780" height="25" rx="4" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="26" y="81" fill="{ok}" font-size="8.2" font-weight="700">Gemma-v5 / Typhoon-2.1 / Nem-v5</text>
    <text x="228" y="81" fill="{ok}" font-size="8">sp_metaspace</text>
    <rect x="314" y="73" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="373" y="81" fill="{ok}" font-size="8" font-weight="700">0.00% (0/2,177)</text>
    <rect x="478" y="73" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="537" y="81" fill="{ok}" font-size="8" font-weight="700">0.00% (0/507)</text>
    <rect x="642" y="73" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="701" y="81" fill="{ok}" font-size="8" font-weight="700">0.00% (0/599)</text>

    <!-- Row 2: SeaLLM-7B-v2.5 / Gemma-v3 -->
    <rect x="20" y="94" width="780" height="25" rx="4" fill="{bg}" stroke="{hair}"/>
    <text x="26" y="110" fill="{ok}" font-size="8.2" font-weight="700">SeaLLM-7B-v2.5 / Gemma-v3-9B</text>
    <text x="228" y="110" fill="{muted}" font-size="8">pm_aware / SP</text>
    <rect x="314" y="102" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="373" y="110" fill="{ok}" font-size="8" font-weight="700">0.00% (0/1,287)</text>
    <rect x="478" y="102" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="537" y="110" fill="{ok}" font-size="8" font-weight="700">0.00% (0/123)</text>
    <rect x="642" y="102" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="701" y="110" fill="{ok}" font-size="8" font-weight="700">0.00% (0/88)</text>

    <!-- Row 3: Nemotron-SEA-LION-v4.8 -->
    <rect x="20" y="123" width="780" height="25" rx="4" fill="{bg}" stroke="{hair}"/>
    <text x="26" y="139" fill="{fg}" font-size="8.2" font-weight="700">Nemotron-SEA-LION-v4.8-30B</text>
    <text x="228" y="139" fill="{muted}" font-size="8">o200k_pm_aware</text>
    <rect x="314" y="131" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="314" y="131" width="2" height="8" rx="1" fill="{warn}"/>
    <text x="373" y="139" fill="{fg}" font-size="8">0.71% (4/567)</text>
    <rect x="478" y="131" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="478" y="131" width="25" height="8" rx="2" fill="{warn}"/>
    <text x="537" y="139" fill="{warn}" font-size="8" font-weight="700">45.73% (107)</text>
    <rect x="642" y="131" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="701" y="139" fill="{muted}" font-size="8">n/a (0/0)</text>

    <!-- Row 4: Sailor2 / SeaLLMs-v3 (151K) -->
    <rect x="20" y="152" width="780" height="25" rx="4" fill="{bg}" stroke="{hair}"/>
    <text x="26" y="168" fill="{fg}" font-size="8.2" font-weight="700">Sailor2 / SeaLLMs-v3 (151K)</text>
    <text x="228" y="168" fill="{sig}" font-size="8">cl100k_blind</text>
    <rect x="314" y="160" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="314" y="160" width="33" height="8" rx="2" fill="{sig}"/>
    <text x="373" y="168" fill="{sig}" font-size="8" font-weight="700">61.42% (1,579)</text>
    <rect x="478" y="160" width="54" height="8" rx="2" fill="{grid}"/>
    <text x="537" y="168" fill="{fg}" font-size="8">0.00% (0/37)</text>
    <rect x="642" y="160" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="642" y="160" width="3" height="8" rx="1" fill="{warn}"/>
    <text x="701" y="168" fill="{fg}" font-size="8">5.26% (2/38)</text>

    <!-- Row 5: Qwen-SEA-LION-v5 / Pathumma-4.0 (248K) -->
    <rect x="20" y="181" width="780" height="25" rx="4" fill="{bg}" stroke="{sig}" stroke-width="1"/>
    <text x="26" y="197" fill="{sig}" font-size="8.2" font-weight="700">Qwen-SEA-LION-v5 / Pathumma-4</text>
    <text x="228" y="197" fill="{sig}" font-size="8">cl100k_blind</text>
    <rect x="314" y="189" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="314" y="189" width="35" height="8" rx="2" fill="{sig}"/>
    <text x="373" y="197" fill="{sig}" font-size="8" font-weight="700">64.31% (3,692)</text>
    <rect x="478" y="189" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="478" y="189" width="26" height="8" rx="2" fill="{sig}"/>
    <text x="537" y="197" fill="{sig}" font-size="8" font-weight="700">48.30% (71)</text>
    <rect x="642" y="189" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="642" y="189" width="11" height="8" rx="2" fill="{warn}"/>
    <text x="701" y="197" fill="{warn}" font-size="8" font-weight="700">20.25% (16)</text>

    <!-- Row 6: openthaigpt-1.0.0-7b-chat -->
    <rect x="20" y="210" width="780" height="25" rx="4" fill="{bg}" stroke="{hair}"/>
    <text x="26" y="226" fill="{fg}" font-size="8.2">openthaigpt-1.0.0-7b-chat</text>
    <text x="228" y="226" fill="{muted}" font-size="8">merge_shadowed</text>
    <rect x="314" y="218" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="314" y="218" width="45" height="8" rx="2" fill="{sig}"/>
    <text x="373" y="226" fill="{sig}" font-size="8">83.13% (6,899)</text>
    <rect x="478" y="218" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="478" y="218" width="54" height="8" rx="2" fill="{bar_mid}"/>
    <text x="537" y="226" fill="{muted}" font-size="8">100% (15/15)</text>
    <rect x="642" y="218" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="642" y="218" width="54" height="8" rx="2" fill="{bar_mid}"/>
    <text x="701" y="226" fill="{muted}" font-size="8">100% (6/6)</text>

    <!-- Row 7: Pathumma-vision-3.1.0 -->
    <rect x="20" y="239" width="780" height="25" rx="4" fill="{bg}" stroke="{hair}"/>
    <text x="26" y="255" fill="{fg}" font-size="8.2">Pathumma-vision-3.1.0</text>
    <text x="228" y="255" fill="{muted}" font-size="8">gpt2_byte_blind</text>
    <rect x="314" y="247" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="314" y="247" width="53" height="8" rx="2" fill="{sig}"/>
    <text x="373" y="255" fill="{sig}" font-size="8">98.81% (83/84)</text>
    <rect x="478" y="247" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="478" y="247" width="54" height="8" rx="2" fill="{sig}"/>
    <text x="537" y="255" fill="{sig}" font-size="8">100% (158)</text>
    <rect x="642" y="247" width="54" height="8" rx="2" fill="{grid}"/>
    <rect x="642" y="247" width="53" height="8" rx="2" fill="{sig}"/>
    <text x="701" y="255" fill="{sig}" font-size="8">99.10% (110)</text>

    <!-- 248K Multi-Script Collateral Note -->
    <rect x="20" y="270" width="780" height="24" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="30" y="285" fill="{muted}" font-size="8">248K COLLATERAL LOSS: Devanagari 677/959 (70.59%) · Tamil 172/268 (64.18%) · Bengali 319/531 (60.08%) · Arabic 264/8,816</text>
  </g>

  <!-- BOTTOM BANNER: Same-Lab Contrast -->
  <rect x="20" y="302" width="780" height="42" rx="8" fill="{plane_bg}"/>
  <text x="32" y="319" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="8.6" font-weight="700">SAME-LAB CONTRAST (SEA-LION v5): Gemma/Nemotron-v5 (0.00% unr.) vs Qwen-SEA-LION-v5 (64.31% Thai unr.)</text>
  <text x="32" y="334" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="8.1">Pre-tokenizer architecture decides vocabulary survival: enforce [\p{{L}}\p{{M}}]+ or Metaspace in CI before training.</text>
</svg>
"##
    )
}

#[cfg(test)]
mod tests {
    use super::{build_sea_tokenizer_cross_script_svg, build_sea_tokenizer_reachability_svg};

    #[test]
    fn sea_tokenizer_svgs_are_well_formed_and_theme_distinct() {
        for dark in [false, true] {
            let r = build_sea_tokenizer_reachability_svg(dark);
            let c = build_sea_tokenizer_cross_script_svg(dark);
            for svg in [&r, &c] {
                assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
                assert!(!svg.contains("<script"));
                assert!(!svg.contains("style=\""));
                assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
                assert!(!svg.to_ascii_lowercase().contains("nohumanlab.ai"));
            }
            assert!(r.contains("100.00% (0 unr.)"));
            assert!(r.contains("38.58% (1,579/2,571)"));
            assert!(r.contains("35.69% (3,692/5,741)"));
            assert!(r.contains("UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS"));
            assert!(c.contains("64.31% (3,692)"));
            assert!(c.contains("48.30% (71)"));
            assert!(c.contains("45.73% (107)"));
        }
        assert_ne!(
            build_sea_tokenizer_reachability_svg(false),
            build_sea_tokenizer_reachability_svg(true)
        );
        assert_ne!(
            build_sea_tokenizer_cross_script_svg(false),
            build_sea_tokenizer_cross_script_svg(true)
        );
    }
}
