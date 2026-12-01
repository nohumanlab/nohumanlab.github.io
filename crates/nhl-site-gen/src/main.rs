// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! CLI entrypoint for `nhl-site-gen`.

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::Path;

use nhl_site_gen::error::SiteError;
use nhl_site_gen::standalone::emit_standalone_html;
use nhl_site_gen::verify_live::verify_live_origin;
use nhl_site_gen::{base64_encode, build_all, repo_root, stage_mockup};

fn main() -> Result<(), SiteError> {
    let root = repo_root();
    let args: Vec<String> = env::args().skip(1).collect();
    build_all(&root)?;
    println!("Built Rehoboam Sovereign Edition v9 (100% Pure-Std Rust + WebAssembly) cleanly.");

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--stage-mockup" => {
                let Some(dir) = args.get(i + 1) else {
                    return Err(SiteError::CliUsage("Expected directory path after --stage-mockup"));
                };
                let count = stage_mockup(&root, Path::new(dir), "/nohumanlab")?;
                println!("Staged /nohumanlab mockup at {dir} ({count} HTML pages rewritten).");
                i += 2;
            }
            "--emit-standalone" => {
                let Some(out) = args.get(i + 1) else {
                    return Err(SiteError::CliUsage("Expected file path after --emit-standalone"));
                };
                let bytes = emit_standalone_html(&root, Path::new(out))?;
                println!("Emitted zero-drift standalone preview at {out} ({bytes} bytes).");
                i += 2;
            }
            "--print-wasm-b64" => {
                let wasm_path = root.join("assets").join("wasm").join("rehoboam_ring.wasm");
                let wasm_bytes = fs::read(&wasm_path).map_err(|source| SiteError::Io {
                    path: wasm_path,
                    source,
                })?;
                println!("{}", base64_encode(&wasm_bytes));
                i += 1;
            }
            "--verify-live" => {
                let Some(origin) = args.get(i + 1) else {
                    return Err(SiteError::CliUsage("Expected https:// origin after --verify-live"));
                };
                verify_live_origin(&root, origin)?;
                println!("LIVE_CUTOVER_VERIFIED: {origin} (Strict WASM CSP + HSTS + Immutable Fonts + MANIFEST.sha256 OK)");
                i += 2;
            }
            _ => {
                return Err(SiteError::CliUsage(
                    "Unknown CLI flag (supported: --stage-mockup <dir>, --emit-standalone <file>, --print-wasm-b64, --verify-live <origin>)",
                ))
            }
        }
    }
    Ok(())
}
