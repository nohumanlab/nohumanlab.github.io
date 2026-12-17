// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG diagrams for Dossier #07:
//! Typhoon 2.1 Thai Tokenizer & Weight Hygiene (`2,177/2,177` active vs Qwen `\p{M}`
//! severance), Pure-Rust VISAI Thai ASR Evaluator parity (`0.0050%` max W-CER delta),
//! `2026-12-01` clean-open baselines, and 3-step Scoped Co-PoC clean-room boundary.

/// Theme palette matching Dossier #05 and #06 Swiss-editorial light/dark tokens.
struct ThaiAiPalette {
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

const THAI_AI_DARK_PALETTE: ThaiAiPalette = ThaiAiPalette {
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

const THAI_AI_LIGHT_PALETTE: ThaiAiPalette = ThaiAiPalette {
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
const fn thai_ai_palette(dark: bool) -> &'static ThaiAiPalette {
    if dark {
        &THAI_AI_DARK_PALETTE
    } else {
        &THAI_AI_LIGHT_PALETTE
    }
}

/// Figure 1 (`820x340`): Typhoon 2.1 (`2,177/2,177` active Thai tokens, `0.00%` unreachable
/// across 10 scripts, `15` tokens fertility) vs Qwen `\p{M}` severing (`1,578/2,571` split,
/// `1,579-1,614` dead sinks, `26` tokens) and safe pre-training vs unsafe hot-patch gates.
pub fn build_thai_ai_typhoon_tokenizer_svg(dark: bool) -> String {
    let ThaiAiPalette {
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
    } = *thai_ai_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="27" fill="{fg}" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">TYPHOON 2.1 THAI TOKENIZER HYGIENE vs. \p{{M}} SEVERING ($0.00 GPU)</text>

  <line x1="408" y1="40" x2="408" y2="274" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: Weight-Space & Reachability Audit (max bar 378 px) -->
  <g font-family="Geist Mono, monospace">
    <text x="20" y="52" fill="{muted}" font-size="9.2" font-weight="700">A. SAFETENSORS THAI TOKEN REACHABILITY (cos &gt;= 0.985)</text>

    <text x="20" y="75" fill="{ok}" font-size="8.8" font-weight="700">Typhoon-2.1-Gemma3-4B (SP)</text>
    <text x="398" y="75" fill="{ok}" font-size="8.6" font-weight="700" text-anchor="end">2,177 / 2,177 (100%)</text>
    <rect x="20" y="81" width="378" height="10" rx="3" fill="{ok}"/>
    <text x="20" y="103" fill="{ok}" font-size="8.1">0 dead sinks · 0.00% unr. across 10 scripts · 240.07 MiB RSS</text>

    <text x="20" y="126" fill="{fg}" font-size="8.8" font-weight="700">Qwen2.5-3B / Qwen3-4B</text>
    <text x="398" y="126" fill="{sig}" font-size="8.6" font-weight="700" text-anchor="end">992 act / 1,579 dead</text>
    <rect x="20" y="132" width="146" height="10" rx="2" fill="{ok}"/>
    <rect x="166" y="132" width="232" height="10" rx="2" fill="{sig}"/>
    <text x="20" y="154" fill="{muted}" font-size="8.1">1,578 split (61.38%) + 1 partial UTF-8 (1:1 dead-sink match)</text>

    <text x="20" y="177" fill="{fg}" font-size="8.8" font-weight="700">SeaLLMs-v3-1.5B-Chat</text>
    <text x="398" y="177" fill="{sig}" font-size="8.6" font-weight="700" text-anchor="end">986 act / 1,585 dead</text>
    <rect x="20" y="183" width="145" height="10" rx="2" fill="{ok}"/>
    <rect x="165" y="183" width="3" height="10" fill="{bar_mid}"/>
    <rect x="168" y="183" width="230" height="10" rx="2" fill="{sig}"/>
    <text x="20" y="205" fill="{muted}" font-size="8.1">SEA post-training leaves &gt;=6 reachable-dead + 1,579 blocked</text>

    <text x="20" y="228" fill="{fg}" font-size="8.8" font-weight="700">DeepSeek-R1-Distill-1.5B</text>
    <text x="398" y="228" fill="{sig}" font-size="8.6" font-weight="700" text-anchor="end">957 act / 1,614 dead</text>
    <rect x="20" y="234" width="141" height="10" rx="2" fill="{ok}"/>
    <rect x="161" y="234" width="7" height="10" fill="{bar_mid}"/>
    <rect x="168" y="234" width="230" height="10" rx="2" fill="{sig}"/>
    <text x="20" y="256" fill="{subtle}" font-size="8.1">62.77% dead Thai rows (&gt;=35 reachable-dead + 1,579 blocked)</text>
  </g>

  <!-- RIGHT PANEL: Trace, Fertility & Safety Gates -->
  <g font-family="Geist Mono, monospace">
    <text x="420" y="52" fill="{muted}" font-size="9.2" font-weight="700">B. \p{{M}} TRACE &amp; THAI FERTILITY (LOWER = BETTER)</text>

    <rect x="420" y="61" width="380" height="46" rx="5" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="428" y="77" fill="{ok}" font-size="8.6" font-weight="700">Typhoon-2.1 (262,145 vocab · 514,906 merges)</text>
    <text x="428" y="92" fill="{fg}" font-size="8.2">&quot;ที่&quot; [5332] · &quot;เป็น&quot; [15319] · &quot;ไม่&quot; [18351] (0% split)</text>

    <rect x="420" y="113" width="380" height="46" rx="5" fill="{bg}" stroke="{sig}" stroke-width="1"/>
    <text x="428" y="129" fill="{sig}" font-size="8.6" font-weight="700">Qwen cl100k_blind (omits \p{{M}} in Split)</text>
    <text x="428" y="144" fill="{muted}" font-size="8.2">&quot;ที่&quot; -&gt; [&quot;ท&quot;|&quot;ี่&quot;] [35884, 47171] (ID 123828 dead sink)</text>

    <!-- Fertility comparison bars (max 26 tok = 176 px) -->
    <text x="420" y="180" fill="{ok}" font-size="8.6" font-weight="700">Typhoon-2.1</text>
    <rect x="526" y="171" width="102" height="10" rx="2" fill="{ok}"/>
    <text x="634" y="180" fill="{ok}" font-size="8.5" font-weight="700">15 tok (1.07/word)</text>

    <text x="420" y="201" fill="{sig}" font-size="8.6" font-weight="700">Qwen Baseline</text>
    <rect x="526" y="192" width="176" height="10" rx="2" fill="{sig}"/>
    <text x="708" y="201" fill="{sig}" font-size="8.5" font-weight="700">26 tok (13 ch.)</text>

    <text x="420" y="222" fill="{fg}" font-size="8.6" font-weight="700">Counterfactual</text>
    <rect x="526" y="213" width="81" height="10" rx="2" fill="{bar_mid}"/>
    <text x="613" y="222" fill="{fg}" font-size="8.5">12 tok (-53.85%, sim)</text>

    <rect x="420" y="236" width="380" height="36" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="428" y="251" fill="{fg}" font-size="8.3" font-weight="700">Artifact Pin: scb10x/typhoon2.1-gemma3-4b</text>
    <text x="428" y="264" fill="{muted}" font-size="8.1">Commit 449413dcc824 · tokenizer a872e3bb510a751b (7.76 GB)</text>
  </g>

  <!-- BOTTOM SAFETY BANNER -->
  <rect x="20" y="282" width="780" height="42" rx="8" fill="{plane_bg}"/>
  <text x="32" y="299" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="8.8" font-weight="700">PRE-TRAINING GATE vs. HOT-PATCH LOCK: Fix \p{{M}} BEFORE GPU training; NEVER hot-patch trained weights</text>
  <text x="32" y="314" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="8.2">Hot-patching trained checkpoints routes live inference straight into untrained cos &gt;= 0.985 dead sinks</text>
</svg>
"##
    )
}

/// Figure 2 (`820x340`): Pure-Rust VISAI 6-group Thai ASR evaluator parity (`50/50` ref norm,
/// `3,219/3,220` edit parity, `0.0050%` max W-CER delta, `~0.58 s`), `2026-12-01` clean-open
/// W-CER baselines (`13.00%` vs `19.32%` vs `21.40%` vs `22.60%`), and 3-step Scoped Co-PoC.
pub fn build_thai_asr_visai_parity_svg(dark: bool) -> String {
    let ThaiAiPalette {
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
        sig: _,
        ok,
    } = *thai_ai_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="27" fill="{fg}" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">PURE-RUST THAI ASR PARITY (VISAI 2026-12-01) &amp; SCOPED CO-POC FIREWALL</text>

  <line x1="408" y1="40" x2="408" y2="274" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: Pure-Rust VISAI Parity Metrics -->
  <g font-family="Geist Mono, monospace">
    <text x="20" y="52" fill="{muted}" font-size="9.2" font-weight="700">A. DETERMINISTIC RUST HARNESS (40 MODELS, 3,220 HYPS)</text>

    <rect x="20" y="61" width="378" height="31" rx="5" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="28" y="75" fill="{fg}" font-size="8.6" font-weight="700">Ref Normalization Exact Match</text>
    <text x="390" y="75" fill="{ok}" font-size="8.6" font-weight="700" text-anchor="end">50 / 50 (100.00%)</text>
    <text x="28" y="87" fill="{muted}" font-size="8">Spoken/written NFC, digit expansion, ๆ folding, tone order</text>

    <rect x="20" y="96" width="378" height="31" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="110" fill="{fg}" font-size="8.6" font-weight="700">Uncut Hyp Match &amp; SDI Edit Parity</text>
    <text x="390" y="110" fill="{ok}" font-size="8.6" font-weight="700" text-anchor="end">99.88% / 99.97%</text>
    <text x="28" y="122" fill="{muted}" font-size="8">3,216/3,220 uncut hyp · 3,219/3,220 O(n) Levenshtein edits</text>

    <rect x="20" y="131" width="378" height="31" rx="5" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="28" y="145" fill="{fg}" font-size="8.6" font-weight="700">Board W-CER &amp; Core Max Delta</text>
    <text x="390" y="145" fill="{ok}" font-size="8.6" font-weight="700" text-anchor="end">0.0050% / 0.0067%</text>
    <text x="28" y="157" fill="{muted}" font-size="8">40 models verified · per-model CER mean delta 0.0004%</text>

    <rect x="20" y="166" width="378" height="54" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="181" fill="{fg}" font-size="8.5" font-weight="700">6-Group Weights &amp; 4 Failure Classifiers</text>
    <text x="28" y="195" fill="{muted}" font-size="8">close 25% · tvspeech 17.5% · gs2 17.5% · fleurs/isan 15% · far 10%</text>
    <text x="28" y="209" fill="{subtle}" font-size="8">empty · wrong_script (&lt;50% TH) · runaway · truncated (&lt;ref/2)</text>

    <rect x="20" y="226" width="378" height="44" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="243" fill="{ok}" font-size="8.6" font-weight="700">Runtime: 678 KB Static Binary · ~0.58 s (0 Python)</text>
    <text x="28" y="259" fill="{muted}" font-size="8">Feeds active offline Edge Thai ASR R&amp;D in Pure Rust</text>
  </g>

  <!-- RIGHT PANEL: VISAI 2026-12-01 Baselines (max 25% = 150 px) -->
  <g font-family="Geist Mono, monospace">
    <text x="420" y="52" fill="{muted}" font-size="9.2" font-weight="700">B. VISAI 2026-12-01 W-CER BASELINES (LOWER = BETTER)</text>

    <text x="420" y="74" fill="{ok}" font-size="8.5" font-weight="700">#1 MAI-Transcribe-2 (API)</text>
    <text x="800" y="74" fill="{ok}" font-size="8.4" font-weight="700" text-anchor="end">flags=[] · Core 10.56%</text>
    <rect x="420" y="79" width="230" height="9" rx="3" fill="{grid}"/>
    <rect x="420" y="79" width="120" height="9" rx="3" fill="{ok}"/>
    <text x="658" y="87" fill="{ok}" font-size="8.5" font-weight="700">13.00% W-CER</text>

    <text x="420" y="110" fill="{fg}" font-size="8.5" font-weight="700">#14 typhoon-asr-qwen-1.7b-ctx</text>
    <text x="800" y="110" fill="{ok}" font-size="8.4" font-weight="700" text-anchor="end">flags=[] · Core 15.47%</text>
    <rect x="420" y="115" width="230" height="9" rx="3" fill="{grid}"/>
    <rect x="420" y="115" width="178" height="9" rx="3" fill="{fg}"/>
    <text x="658" y="123" fill="{fg}" font-size="8.5" font-weight="700">19.32% W-CER</text>

    <text x="420" y="146" fill="{fg}" font-size="8.5" font-weight="700">#22 typhoon-whisper-large-v3</text>
    <text x="800" y="146" fill="{muted}" font-size="8.4" text-anchor="end">flags=[] · Core 15.43%</text>
    <rect x="420" y="151" width="230" height="9" rx="3" fill="{grid}"/>
    <rect x="420" y="151" width="197" height="9" rx="3" fill="{bar_mid}"/>
    <text x="658" y="159" fill="{muted}" font-size="8.5">21.40% W-CER</text>

    <text x="420" y="182" fill="{fg}" font-size="8.5" font-weight="700">#23 typhoon-asr-edge (33M)</text>
    <text x="800" y="182" fill="{subtle}" font-size="8.2" text-anchor="end">train-flags · Core 17.99%</text>
    <rect x="420" y="187" width="230" height="9" rx="3" fill="{grid}"/>
    <rect x="420" y="187" width="208" height="9" rx="3" fill="{bar_mid}"/>
    <text x="658" y="195" fill="{muted}" font-size="8.5">22.60% W-CER</text>

    <rect x="420" y="212" width="380" height="58" rx="6" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="428" y="228" fill="{ok}" font-size="8.5" font-weight="700">CLEAN-ROOM PARITY DISCIPLINE (flags = [])</text>
    <text x="428" y="244" fill="{fg}" font-size="8.1">Zero train/test overlap across FLEURS, Isan &amp; LOTUSDIS splits</text>
    <text x="428" y="259" fill="{muted}" font-size="8.1">Tracks: Model Hygiene · Thai ASR · Zero-Trust · SM90/SM120</text>
  </g>

  <!-- BOTTOM BANNER: 3-Step Scoped Co-PoC -->
  <rect x="20" y="282" width="780" height="42" rx="8" fill="{plane_bg}"/>
  <text x="32" y="299" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="8.8" font-weight="700">SCOPED CO-POC (2-4 WEEKS · 1 · 6 · 1): 01 Align (15-20m) -&gt; 02 Baseline (Public/Synth) -&gt; 03 Verify</text>
  <text x="32" y="314" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="8.2">Zero customer PII · Zero production credentials · Pure-Rust + SHA256SUMS receipt · hello@nohumanlab.com</text>
</svg>
"##
    )
}

#[cfg(test)]
mod tests {
    use super::{build_thai_ai_typhoon_tokenizer_svg, build_thai_asr_visai_parity_svg};

    #[test]
    fn thai_ai_svgs_are_well_formed_and_theme_distinct() {
        for dark in [false, true] {
            let t = build_thai_ai_typhoon_tokenizer_svg(dark);
            let a = build_thai_asr_visai_parity_svg(dark);
            for svg in [&t, &a] {
                assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
                assert!(!svg.contains("<script"));
                assert!(!svg.contains("style=\""));
                assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
                assert!(!svg.to_ascii_lowercase().contains("nohumanlab.ai"));
            }
            assert!(t.contains("2,177 / 2,177 (100%)"));
            assert!(t.contains("1,578 split (61.38%)"));
            assert!(t.contains("-53.85%"));
            assert!(a.contains("50 / 50 (100.00%)"));
            assert!(a.contains("0.0050% / 0.0067%"));
            assert!(a.contains("19.32% W-CER"));
        }
        assert_ne!(
            build_thai_ai_typhoon_tokenizer_svg(false),
            build_thai_ai_typhoon_tokenizer_svg(true)
        );
        assert_ne!(
            build_thai_asr_visai_parity_svg(false),
            build_thai_asr_visai_parity_svg(true)
        );
    }
}
