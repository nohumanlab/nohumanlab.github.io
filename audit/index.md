# B2B AI Security Audit & Agentic Red-Teaming | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/audit/ | Language: en | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/audit/
- **Alternate Languages:** https://nohumanlab.com/th/audit/ (th) · https://nohumanlab.com/zh/audit/ (zh-Hans)
- **Updated:** 2026-12-17

- **Practice Brand:** NoHuman Lab (`https://nohumanlab.com`)
- **Commercial:** `hello@nohumanlab.com` · **Security / Kill-Switch:** `security@nohumanlab.com`
- **Boutique Boundary:** Direct Solo Principal engagements executed strictly under signed Mutual NDA, SOW, and fail-closed Rules of Engagement (RoE). Air-gapped weight scanning (`0` outbound telemetry, `<= 16 MiB` streaming slabs, `< 512 MiB` host RSS) and isolated non-production staging (`0` live customer PII/PCI/PDPA). No SI engineering, no `24x7` SOC/SLA, no staff augmentation.

## 1. Fixed-Scope Audit Packages (`P1`–`P3`)

Fixed-Scope Proposal Upon Scoped Intake (pricing quoted in SOW upon signed Mutual NDA and asset alignment; 50% kickoff / 50% delivery).

| Package | Tiers & Duration | Target Scope | Primary Deliverables |
| :--- | :--- | :--- | :--- |
| **P1: Model Supply-Chain & Weight Hygiene** | `P1-Std` (`5` bd) / `P1-Ext` (`10` bd) | `.safetensors` (`<= 14B` Std; `> 14B` / MoE / lineage Ext), `tokenizer.json`, `config.json` | `P1_Weight_Forensics_Report.pdf`, `P1_Thai_Multilingual_XRay_Dossier.pdf`, `P1_Remediation_and_Ingest_Gate_Plan.pdf`, `P1_Executive_Risk_Brief.pdf`, `nohuman-audit-bundle.json`, `60`-min readout |
| **P2: Agentic AI & MCP Red-Teaming** | `P2-Std` (`10` bd) / `P2-Ext` (`15` bd) | `1–3` isolated staging agents, `1–6` MCP servers/tools, single/multi-tenant synthetic RAG | `P2_Agentic_MCP_RedTeam_Report.pdf`, `P2_Reproducible_PoC_Pack.tar.gz`, `P2_Attack_Path_Blast_Radius_Matrix.pdf`, `nohuman-audit-bundle.json`, `1` re-test (`<= 2` bd within `30` days) |
| **P3: Full-Stack Audit & Control Blueprint** | `P3-Std` (`15` bd) / `P3-Ext` (`20` bd) | `1–2` checkpoints + Agentic/MCP stack + fail-closed runtime blueprint | `P3_FullStack_AI_Security_Report.pdf`, `P3_FailClosed_Control_Blueprint.pdf` + JSON checklist, `P3_BoT_PDPA_SEC_Readiness_Matrix.pdf`, `90m+60m` readouts, `1` re-test (`<= 3` bd within `30` days) |

## 2. Offline Software Licensing (`cs-weight-forensics`)

- **Community (Apache-2.0):** `$0 (OSS)` — `audit-safety`, `inspect-init`, `ct-scan`, `thai-xray`, `script-xray`, `lineage-diff`, `verify-cert`.
- **WeightSeal Enterprise:** `$12,000 – $48,000 / yr` — Offline `LicenseV1` (Ed25519 or Hybrid PQC) enabling `sanitize` (Tier A0 / A1 / B, `0.0` active ULP delta), `keygen`, `moe-audit`, `rsi-watch`, and `ct-scan --baseline`.
- **Sovereign Pack:** `$75,000 – $150,000+ / yr` — Mandatory Hybrid Ed25519 + ML-DSA-65 (FIPS 204), `probe-api`, and `gpu-attest` (`5`-second GPU pod attestation).

## 3. Verified Public Showcase Evidence

- **Thai `\p{M}` Tokenizer Blind Spots:** `61.42%` total unreachable (`1,578` split + `1` partial UTF-8 of `2,571` Thai tokens) across `4` `cl100k_blind` models; counterfactual `[\p{L}\p{M}]` gating cuts Thai tokens `26 -> 12` (`53.85%` drop). Synthetic showcase: `43/162` (`26.54%`) recovered (`36 -> 17` tokens, `52.78%` drop).
- **48-Probe JSON-RPC 2.0 Loopback Red-Team:** `NHL-SHOWCASE-2026-VULN` (`CRITICAL`, `12` Open findings = `6` P1 + `6` P2, `48/48` probes bypassed) -> `NHL-SHOWCASE-2026-HARD` (`INFO`, `0` Open / `11` Pass controls, `48/48` probes blocked across all `6` mandatory classes).
- **Pre-Training Safety Warning:** Never hot-patch `\p{M}` into `pre_tokenizer.Split` on an already-trained checkpoint without retraining (`cos >= 0.985` dead-sink rows); apply `script-xray` as a pre-training gate or `WeightSeal Tier A1` scrub (`0.0` active ULP delta, `Softmax KL = 3.23e-12`, `moe-audit` trims HBM up to `95.50%`).

## 4. Data Boundary (`DB-01–DB-07`) & Bundled PDFs

- **Retention & Secure Wipe:** Working artifacts are wiped within `5` business days (`P1`) or retained at most `<= 45` calendar days (`P2`/`P3` including `30`-day re-test) with a signed NIST SP 800-88 Certificate of Secure Destruction within `5` business days.
- **Bundled PDFs:**
  - `https://nohumanlab.com/downloads/audit/01_NoHumanLab_Audit_Overview_EN.pdf` (`104,485` B, `sha256:404a775549dab0c5...`)
  - `https://nohumanlab.com/downloads/audit/02_NoHumanLab_Audit_Overview_TH.pdf` (`124,728` B, `sha256:f86cd4e60f8c8581...`)
  - `https://nohumanlab.com/downloads/audit/NoHumanLab_Showcase_Baseline_Vulnerable_2026.pdf` (`151,548` B, `sha256:802dde59838633f4...`)
  - `https://nohumanlab.com/downloads/audit/NoHumanLab_Showcase_PostRemediation_Hardened_2026.pdf` (`145,214` B, `sha256:c35b651d97028af2...`)
