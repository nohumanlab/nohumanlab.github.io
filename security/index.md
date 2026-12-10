# Security, Reproducibility & Verification Standards | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/security/ | Language: en | Updated: 2026-12-10 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/security/
- **Alternate Languages:** https://nohumanlab.com/th/security/ (th) · https://nohumanlab.com/zh/security/ (zh-Hans)
- **Updated:** 2026-12-10

1. **Reproducible Artifacts:** Cryptographic `MANIFEST.sha256` (https://nohumanlab.com/MANIFEST.sha256) + deterministic offline pure-`std` Rust self-tests (< 1s, zero GPU required, `#![forbid(unsafe_code)]`).
2. **Hardware-Signed Releases:** Automated zero-leakage and BiDi Trojan-Source scan (CVE-2021-42574) + offline Ed25519 sign-off.
3. **Strict Zero-Inline CSP:** `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'` — zero `'unsafe-inline'`, zero cookies, zero analytics pixels, zero third-party CDNs.
4. **RFC 9116 Disclosure:** Report vulnerabilities to `security@nohumanlab.com` (https://nohumanlab.com/.well-known/security.txt).
