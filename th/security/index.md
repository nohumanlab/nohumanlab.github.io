# มาตรฐานความปลอดภัย การตรวจสอบซ้ำ และการพิสูจน์ผล | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/th/security/ | Language: th | Updated: 2026-12-05 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/th/security/
- **Alternate Languages:** https://nohumanlab.com/security/ (en) · https://nohumanlab.com/zh/security/ (zh-Hans)
- **Updated:** 2026-12-05

1. **Reproducible Artifacts:** ลงรหัส `MANIFEST.sha256` (https://nohumanlab.com/MANIFEST.sha256) ควบคู่ชุดทดสอบ Rust ล้วนแบบออฟไลน์ (< 1 วินาที, ไม่พึ่ง GPU, `#![forbid(unsafe_code)]`).
2. **Hardware-Signed Releases:** สแกนป้องกันข้อมูลรั่วและ BiDi Trojan-Source (CVE-2021-42574) อัตโนมัติ พร้อมอนุมัติแบบออฟไลน์ด้วย Ed25519.
3. **Strict Zero-Inline CSP:** บังคับ `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'` ไร้ `'unsafe-inline'` ไร้คุกกี้ ไร้ตัวติดตาม และไร้ CDN ภายนอก.
4. **RFC 9116 Disclosure:** แจ้งช่องโหว่ความปลอดภัยโดยตรงที่ `security@nohumanlab.com` (https://nohumanlab.com/.well-known/security.txt).
