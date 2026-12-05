# 安全规范、可复现性与形式化验证标准 | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/zh/security/ | Language: zh-Hans | Updated: 2026-12-05 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/zh/security/
- **Alternate Languages:** https://nohumanlab.com/security/ (en) · https://nohumanlab.com/th/security/ (th)
- **Updated:** 2026-12-05

1. **可复现构建产物：** 密码学 [`MANIFEST.sha256`](https://nohumanlab.com/MANIFEST.sha256) 配合离线 Pure-Std Rust 自检套件（< 1 秒，无需 GPU，`#![forbid(unsafe_code)]`）。
2. **硬件离线签名发布：** 自动零机密泄漏扫描与 BiDi Trojan-Source 防御检测（CVE-2021-42574），结合离线 Ed25519 审批签名。
3. **Strict Zero-Inline CSP：** `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'` — 零 `'unsafe-inline'`、零 Cookie、零统计埋点、零第三方 CDN。
4. **RFC 9116 漏洞披露：** 安全报告请发送至 `security@nohumanlab.com`，详见 [`security.txt`](https://nohumanlab.com/.well-known/security.txt)。
