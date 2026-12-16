// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Collision-free, Swiss-editorial Light/Dark SVG diagrams for Dossier #06:
//! 5-Gate Anti-False-Discovery Drug Repurposing (`97.1%` OpenTargets leakage stripping,
//! `v1 -> v2 -> v3` decoy contraction to `0/96` Empirical FPR), Track 2 3D structural
//! calibration (`AUROC = 0.9194`), cross-GPU parity (`sm_89 -> sm_60`), `OpenMM 8.6.1`
//! relaxation (`16/16`), and `IN-SILICO ONLY` leads with mandatory `PED 8.4` safety gates.

/// Theme palette matching Dossier #05 Swiss-editorial light/dark tokens.
struct EurekaPalette {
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

const EUREKA_DARK_PALETTE: EurekaPalette = EurekaPalette {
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

const EUREKA_LIGHT_PALETTE: EurekaPalette = EurekaPalette {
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
const fn eureka_palette(dark: bool) -> &'static EurekaPalette {
    if dark {
        &EUREKA_DARK_PALETTE
    } else {
        &EUREKA_LIGHT_PALETTE
    }
}

/// Figure 1 (`820x340`): 5-Gate fail-closed funnel, `97.1%` OpenTargets temporal/non-Mendelian
/// leakage stripping (`25,694 / 26,461`), and `v1 -> v2 -> v3` decoy contraction (`0.4445 -> 0.1826`,
/// `0/96` Empirical FPR).
pub fn build_eureka_5gate_null_svg(dark: bool) -> String {
    let EurekaPalette {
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
    } = *eureka_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="27" fill="{fg}" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">5-GATE ANTI-FALSE-DISCOVERY FUNNEL, 97.1% LEAKAGE AUDIT &amp; NULL CONTRACTION</text>

  <line x1="410" y1="40" x2="410" y2="274" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: 5-Gate Pipeline + 97.1% OpenTargets Leakage Stripping -->
  <g font-family="Geist Mono, monospace">
    <text x="20" y="52" fill="{muted}" font-size="9.2" font-weight="700">A. 5-GATE FAIL-CLOSED PIPELINE &amp; LEAKAGE STRIP</text>

    <rect x="20" y="60" width="378" height="27" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="77" fill="{fg}" font-size="8.8" font-weight="700">G0 Biosecurity</text>
    <text x="122" y="77" fill="{muted}" font-size="8.5">Compile-time SHA-256 allowlist (fail-closed)</text>

    <rect x="20" y="91" width="378" height="27" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="108" fill="{fg}" font-size="8.8" font-weight="700">G1 Snapshot</text>
    <text x="122" y="108" fill="{muted}" font-size="8.5">1,094 SHA-256 blobs (100% ok) · 0700 dir</text>

    <rect x="20" y="122" width="378" height="27" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="139" fill="{fg}" font-size="8.8" font-weight="700">G2 Pre-Reg</text>
    <text x="122" y="139" fill="{muted}" font-size="8.5">14-trigger ledger (16:12:32Z &lt; 16:13:58Z)</text>

    <rect x="20" y="153" width="378" height="27" rx="5" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="28" y="170" fill="{ok}" font-size="8.8" font-weight="700">G3 Null + FDR</text>
    <text x="122" y="170" fill="{fg}" font-size="8.5">4 axes + Coupled Null (B=10k, q_BH &lt;= 0.05)</text>

    <rect x="20" y="184" width="378" height="27" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="201" fill="{fg}" font-size="8.8" font-weight="700">G4 Novelty</text>
    <text x="122" y="201" fill="{muted}" font-size="8.5">5 sources + 19-query alias + Cmax,free PK</text>

    <text x="20" y="229" fill="{fg}" font-size="8.8" font-weight="700">OpenTargets Raw: 26,461</text>
    <text x="398" y="229" fill="{sig}" font-size="8.8" font-weight="700" text-anchor="end">97.1% Stripped (25,694) -&gt; 767</text>
    <rect x="20" y="235" width="378" height="10" rx="3" fill="{grid}"/>
    <rect x="20" y="235" width="367" height="10" rx="2" fill="{sig}"/>
    <rect x="387" y="235" width="11" height="10" rx="2" fill="{ok}"/>
    <text x="20" y="259" fill="{subtle}" font-size="8.2">Removed: eva 11,135 · epmc 8,690 · impc 5,014 · clin 502 · other 353</text>
    <text x="20" y="271" fill="{ok}" font-size="8.2" font-weight="700">Retained: 767 dated Mendelian rows · 0 post-T_cut leaks</text>
  </g>

  <!-- RIGHT PANEL: 3-Gen Decoy Contraction (v1 -> v2 -> v3) -->
  <g font-family="Geist Mono, monospace">
    <text x="422" y="52" fill="{muted}" font-size="9.2" font-weight="700">B. 3-GEN DECOY CONTRACTION (v1 -&gt; v2 -&gt; v3)</text>

    <!-- v1 -->
    <text x="422" y="75" fill="{fg}" font-size="8.8" font-weight="700">v1 Unstratified (43/76)</text>
    <text x="800" y="75" fill="{muted}" font-size="8.5" text-anchor="end">med 0.3642 · max 0.7333</text>
    <rect x="422" y="81" width="220" height="9" rx="3" fill="{grid}"/>
    <rect x="422" y="81" width="89" height="9" rx="3" fill="{bar_mid}"/>
    <text x="650" y="89" fill="{subtle}" font-size="8.2">&gt;=0.70: 3.9% · FPR 0/76</text>
    <text x="422" y="103" fill="{subtle}" font-size="8.2">Gate 3 hits: 1 (sole hit InClinicalTrial · 0 novel)</text>

    <!-- v2 -->
    <text x="422" y="127" fill="{sig}" font-size="8.8" font-weight="700">v2 Unstratified (60/112)</text>
    <text x="800" y="127" fill="{sig}" font-size="8.5" font-weight="700" text-anchor="end">med 0.4445 · max 0.8900</text>
    <rect x="422" y="133" width="220" height="9" rx="3" fill="{grid}"/>
    <rect x="422" y="133" width="109" height="9" rx="3" fill="{sig}"/>
    <text x="650" y="141" fill="{sig}" font-size="8.2">&gt;=0.70: 9.8% (11/112)</text>
    <text x="422" y="155" fill="{subtle}" font-size="8.2">Null-tail inflation: min q_BH = 0.0797 (0 Gate 3 hits)</text>

    <!-- v3 -->
    <text x="422" y="179" fill="{ok}" font-size="8.8" font-weight="700">v3 Cross-Family (30/96)</text>
    <text x="800" y="179" fill="{ok}" font-size="8.5" font-weight="700" text-anchor="end">med 0.1826 (-2.4x) · 0.7100</text>
    <rect x="422" y="185" width="220" height="9" rx="3" fill="{grid}"/>
    <rect x="422" y="185" width="45" height="9" rx="3" fill="{ok}"/>
    <text x="650" y="193" fill="{ok}" font-size="8.2" font-weight="700">&gt;=0.70: 1.0% (-9.4x)</text>
    <text x="422" y="207" fill="{ok}" font-size="8.2" font-weight="700">FPR 0.0000 (0/96) · p_perm = 0.0001 · q_BH = 0.0016</text>

    <!-- v3 Cohort Yield Card -->
    <rect x="422" y="220" width="378" height="52" rx="6" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="432" y="237" fill="{fg}" font-size="8.8" font-weight="700">v3 YIELD: 8 / 30 GATE 3 HITS (q_BH = 0.0016)</text>
    <text x="432" y="252" fill="{ok}" font-size="8.4">5 CandidateNovelInSilico (all from retest_from_p3d)</text>
    <text x="432" y="265" fill="{muted}" font-size="8.2">2 Controls + 1 KnownInLit | 0/21 fresh_blind &lt;= 0.05</text>
  </g>

  <!-- BOTTOM BANNER -->
  <rect x="20" y="282" width="780" height="42" rx="8" fill="{plane_bg}"/>
  <text x="32" y="299" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="9" font-weight="700">LEDGER SEAL: 14 IMMUTABLE TRIGGERS · 0.0000 EMPIRICAL DECOY FPR (0/96) · 2x BIT-IDENTICAL REPLAY</text>
  <text x="32" y="314" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="8.4">FullUnfiltered scope hard-locked ExitCode 4 | Top blind exploratory #11 deucravacitinib q_BH = 0.3830 (Sub-Threshold)</text>
</svg>
"##
    )
}

/// Figure 2 (`820x340`): Track 2 calibration (`AUROC = 0.9194`, `15/15` re-docking `<= 1.2247 A`,
/// `7/7` cross-GPU parity `<= 1.5905 A`, `16/16` OpenMM relaxation) and Top 5 `IN-SILICO ONLY`
/// leads + `#11` sub-threshold + `PED 8.4` safety gate.
pub fn build_eureka_track2_leads_svg(dark: bool) -> String {
    let EurekaPalette {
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
    } = *eureka_palette(dark);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="820" height="340" viewBox="0 0 820 340">
  <rect width="820" height="340" fill="{bg}"/>
  <rect x="8" y="6" width="804" height="328" rx="14" fill="{card}"/>
  <text x="410" y="27" fill="{fg}" font-family="Geist Mono, monospace" font-size="11" font-weight="700" text-anchor="middle">TRACK 2 CALIBRATION (AUROC 0.9194), CROSS-GPU PARITY &amp; IN-SILICO LEADS</text>

  <line x1="392" y1="40" x2="392" y2="274" stroke="{grid}" stroke-width="1.2"/>

  <!-- LEFT PANEL: Track 2 Calibration & Parity (max bar 160 px = 1.0000 AUROC) -->
  <g font-family="Geist Mono, monospace">
    <text x="20" y="52" fill="{muted}" font-size="9.2" font-weight="700">A. TRACK 2 CALIBRATION &amp; CROSS-GPU PARITY</text>

    <text x="20" y="74" fill="{ok}" font-size="8.6" font-weight="700">COMBINED (12/120)</text>
    <rect x="148" y="65" width="150" height="9" rx="3" fill="{grid}"/>
    <rect x="148" y="65" width="138" height="9" rx="3" fill="{ok}"/>
    <text x="304" y="74" fill="{ok}" font-size="8.5" font-weight="700">0.9194 p=.0001</text>

    <text x="20" y="96" fill="{fg}" font-size="8.6">MAP2K1 (4/30)</text>
    <rect x="148" y="87" width="150" height="9" rx="3" fill="{grid}"/>
    <rect x="148" y="87" width="146" height="9" rx="3" fill="{fg}"/>
    <text x="304" y="96" fill="{fg}" font-size="8.5">0.9750 p=.0003</text>

    <text x="20" y="118" fill="{fg}" font-size="8.6">FGFR2/1 Neutral</text>
    <rect x="148" y="109" width="150" height="9" rx="3" fill="{grid}"/>
    <rect x="148" y="109" width="140" height="9" rx="3" fill="{fg}"/>
    <text x="304" y="118" fill="{fg}" font-size="8.5">0.9333 p=.0178</text>

    <text x="20" y="140" fill="{fg}" font-size="8.6">FGFR2/1 Cation</text>
    <rect x="148" y="131" width="150" height="9" rx="3" fill="{grid}"/>
    <rect x="148" y="131" width="140" height="9" rx="3" fill="{fg}"/>
    <text x="304" y="140" fill="{fg}" font-size="8.5">0.9333 p=.0043</text>

    <text x="20" y="162" fill="{muted}" font-size="8.6">TYK2_JH2 (3/30)</text>
    <rect x="148" y="153" width="150" height="9" rx="3" fill="{grid}"/>
    <rect x="148" y="153" width="127" height="9" rx="3" fill="{bar_mid}"/>
    <text x="304" y="162" fill="{muted}" font-size="8.5">0.8444 p=.0262</text>

    <rect x="20" y="177" width="360" height="43" rx="6" fill="{bg}" stroke="{hair}"/>
    <text x="28" y="194" fill="{ok}" font-size="8.4" font-weight="700">T2-1: 15/15 RMSD &lt;= 1.2247 A | T2-3: 7/7 Geom</text>
    <text x="28" y="210" fill="{muted}" font-size="8.2">T2-4: TYK2 6NZP -10.48 &gt; JAK2 -6.77 to -8.38 kcal</text>

    <rect x="20" y="226" width="360" height="46" rx="6" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="28" y="244" fill="{fg}" font-size="8.4" font-weight="700">Cloud RTX 4090 ($0.0526) -&gt; Local P100 ($0.00)</text>
    <text x="28" y="260" fill="{ok}" font-size="8.2" font-weight="700">7/7 Parity &lt;= 1.5905 A | 16/16 OpenMM 0.19-0.49 A</text>
  </g>

  <!-- RIGHT PANEL: Ranked IN-SILICO ONLY Leads & PED 8.4 Gate -->
  <g font-family="Geist Mono, monospace">
    <text x="404" y="52" fill="{muted}" font-size="9.2" font-weight="700">B. IN-SILICO ONLY LEADS &amp; 3D REFINEMENT</text>

    <!-- #2 -->
    <rect x="404" y="60" width="396" height="32" rx="5" fill="{bg}" stroke="{ok}" stroke-width="1"/>
    <text x="412" y="74" fill="{fg}" font-size="8.6" font-weight="700">#2 binimetinib -&gt; CFC</text>
    <text x="792" y="74" fill="{ok}" font-size="8.5" font-weight="700" text-anchor="end">0.9439 (q=0.0016)</text>
    <text x="412" y="86" fill="{muted}" font-size="8">7M0U -12.80 (100%ile) · OpenMM 7M0X -11.51 · d_ANP 2.66 A</text>

    <!-- #3 -->
    <rect x="404" y="95" width="396" height="32" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="412" y="109" fill="{fg}" font-size="8.6" font-weight="700">#3 pemigatinib -&gt; Crouzon</text>
    <text x="792" y="109" fill="{sig}" font-size="8.3" font-weight="700" text-anchor="end">0.9265 · PED 8.4</text>
    <text x="412" y="121" fill="{muted}" font-size="8">Cmax 44.4x med · 8W3B -8.63 (ddG +0.02, 76.7%ile)</text>

    <!-- #4 -->
    <rect x="404" y="130" width="396" height="32" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="412" y="144" fill="{fg}" font-size="8.6" font-weight="700">#4 futibatinib -&gt; Crouzon</text>
    <text x="792" y="144" fill="{sig}" font-size="8.3" font-weight="700" text-anchor="end">0.9210 · PED 8.4</text>
    <text x="412" y="156" fill="{ok}" font-size="8">8W3B -14.03 (100%ile) / -14.42 cov (Cys491 1.83 A)</text>

    <!-- #5 -->
    <rect x="404" y="165" width="396" height="32" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="412" y="179" fill="{fg}" font-size="8.6" font-weight="700">#5 erdafitinib -&gt; Crouzon</text>
    <text x="792" y="179" fill="{sig}" font-size="8.3" font-weight="700" text-anchor="end">0.9210 · PED 8.4</text>
    <text x="412" y="191" fill="{muted}" font-size="8">Cmax 3.8x med · 8W3B -10.24 (96.7%ile, ddG -1.38)</text>

    <!-- #6 -->
    <rect x="404" y="200" width="396" height="32" rx="5" fill="{bg}" stroke="{hair}"/>
    <text x="412" y="214" fill="{fg}" font-size="8.6" font-weight="700">#6 binimetinib -&gt; Costello</text>
    <text x="792" y="214" fill="{ok}" font-size="8.5" font-weight="700" text-anchor="end">0.8624 (q=0.0016)</text>
    <text x="412" y="226" fill="{muted}" font-size="8">MAP2K1/2 downstream HRAS · B:GLY128 3.73-4.81 A</text>

    <!-- #11 -->
    <rect x="404" y="235" width="396" height="37" rx="5" fill="{bg}" stroke="{sig}" stroke-width="1"/>
    <text x="412" y="250" fill="{sig}" font-size="8.6" font-weight="700">#11 deucravacitinib -&gt; Blau</text>
    <text x="792" y="250" fill="{sig}" font-size="8.3" font-weight="700" text-anchor="end">q_BH=0.3830 SUB-THRESH</text>
    <text x="412" y="264" fill="{subtle}" font-size="8">Exploratory only: TYK2 -9.75 vs JAK2 (+1.40 to +3.04)</text>
  </g>

  <!-- BOTTOM BANNER -->
  <rect x="20" y="282" width="780" height="42" rx="8" fill="{plane_bg}"/>
  <text x="32" y="299" fill="{plane_fg}" font-family="Geist Mono, monospace" font-size="9" font-weight="700">IN-SILICO ONLY (NOT WET-LAB / CLINICAL PROOF) · #16 bexarotene &amp; #20 tazemetostat SAFETY-REJECTED</text>
  <text x="32" y="314" fill="{plane_sub}" font-family="Geist Mono, monospace" font-size="8.4">MANDATORY PED 8.4: FGFR2 physeal growth-plate counter-screen required | binimetinib MEK1/2 LVEF/RPED/RVO/CPK/ILD</text>
</svg>
"##
    )
}

#[cfg(test)]
mod tests {
    use super::{build_eureka_5gate_null_svg, build_eureka_track2_leads_svg};

    #[test]
    fn cs_eureka_svgs_are_well_formed_and_theme_distinct() {
        for dark in [false, true] {
            let f1 = build_eureka_5gate_null_svg(dark);
            let f2 = build_eureka_track2_leads_svg(dark);
            for svg in [&f1, &f2] {
                assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
                assert!(!svg.contains("<script"));
                assert!(!svg.contains("style=\""));
                assert!(!svg.contains(".db") && !svg.contains(".sqlite"));
            }
            assert!(f1.contains("97.1% Stripped (25,694)"));
            assert!(f1.contains("0.1826 (-2.4x)"));
            assert!(f1.contains("FPR 0.0000 (0/96)"));
            assert!(f2.contains("0.9194"));
            assert!(f2.contains("15/15 RMSD"));
            assert!(f2.contains("7/7 Parity"));
            assert!(f2.contains("IN-SILICO ONLY"));
            assert!(f2.contains("PED 8.4"));
        }
        assert_ne!(
            build_eureka_5gate_null_svg(false),
            build_eureka_5gate_null_svg(true)
        );
        assert_ne!(
            build_eureka_track2_leads_svg(false),
            build_eureka_track2_leads_svg(true)
        );
    }
}
