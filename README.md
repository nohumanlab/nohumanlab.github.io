# NoHuman Lab — Outcome Architecture (`nohumanlab.com`)

Sovereign bilingual static publication and WebAssembly outcome-enforcement instruments for **[NoHuman Lab](https://nohumanlab.com)** (*"We do not predict the future. We author it."*).

## Architecture & Guarantees

- **100% Pure-Std Rust + WebAssembly:** Engineered in Rust (`#![forbid(unsafe_code)]`, `clippy -D warnings`) with **zero external Cargo dependencies**, zero trackers, zero cookies, and zero third-party CDNs.
- **Self-Contained WASM Compiler (`crates/rehoboam-wasm`):** Deterministic pure-`std` WebAssembly binary emitter (`17.0 KB` `rehoboam_ring.wasm`) verified directly inside V8 during `cargo test`.
- **Cryptographic Reproducibility (`MANIFEST.sha256`):** Pure-`std` FIPS 180-4 SHA-256 manifest sealing all 53 served artifacts (`HTML`, `Markdown` mirrors, `llms.txt`, `llms-full.txt`, IndexNow key file, `CSS`, `JS`, `WASM`, `WOFF2`, `WebP`, `PNG`, `SVG`, `_headers`, `_redirects`, bilingual RFC 4287 `feed.xml`, and RFC 9116 `security.txt`).
- **Strict Zero-Inline CSP & HSTS `A+`:** Enforces `default-src 'self'; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'` with zero `'unsafe-inline'`.

## Build & Verify (Zero GPU / Offline)

```bash
# 1. Compile the WASM physics kernel, bilingual pages, and MANIFEST.sha256 in one step:
cargo run --release -p nhl-site-gen

# 2. Enforce zero-warning Clippy lints + FIPS 180-4, CSP, JSON-LD, V8 WASM, and OPSEC tests:
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sha256sum -c MANIFEST.sha256

# 3. Post-deploy live edge verification (asserts 'wasm-unsafe-eval' CSP, zero 'unsafe-inline',
#    HSTS, immutable font Cache-Control, live IndexNow key parity, and remote MANIFEST.sha256 parity):
cargo run --release -p nhl-site-gen -- --verify-live https://nohumanlab.com

# 4. Preview or submit IndexNow URL update batch (runs automatically in GitHub Actions on every
#    content push to main after remote MANIFEST.sha256 matches, or run manually below):
cargo run --release -p nhl-site-gen -- --ping-indexnow --dry-run
cargo run --release -p nhl-site-gen -- --verify-live https://nohumanlab.com --wait 180 --ping-indexnow
```

> **Cloudflare Edge Cutover Note:** Ensure no Cloudflare Response Header Transform Rule overrides `_headers` with `script-src 'self'` (without `'wasm-unsafe-eval'`) or `Cache-Control: no-store`. Either let Cloudflare Pages serve `_headers` natively or set the Transform Rule CSP to match `_headers` exactly.

## License

Apache-2.0 — Copyright 2026 NoHuman Lab (`https://github.com/nohumanlab`).
