// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! CLI entrypoint for `nhl-site-gen`.

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::Path;

use nhl_site_gen::error::SiteError;
use nhl_site_gen::indexnow::{ping_site_indexnow, IndexNowOutcome};
use nhl_site_gen::standalone::emit_standalone_html;
use nhl_site_gen::verify_live::{parse_wait_seconds, verify_live_with_wait};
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
                let (wait_secs, consumed) = if args.get(i + 2).map(String::as_str) == Some("--wait") {
                    let Some(raw_secs) = args.get(i + 3) else {
                        return Err(SiteError::CliUsage("Expected integer seconds (0..=600) after --wait"));
                    };
                    (parse_wait_seconds(raw_secs)?, 4)
                } else {
                    (0, 2)
                };
                let attempts = verify_live_with_wait(&root, origin, wait_secs)?;
                if wait_secs > 0 {
                    println!("LIVE_CUTOVER_VERIFIED: {origin} (attempt {attempts}, Strict WASM CSP + HSTS + Immutable Fonts + IndexNow Key + MANIFEST.sha256 OK)");
                } else {
                    println!("LIVE_CUTOVER_VERIFIED: {origin} (Strict WASM CSP + HSTS + Immutable Fonts + IndexNow Key + MANIFEST.sha256 OK)");
                }
                i += consumed;
            }
            "--ping-indexnow" => {
                let dry_run = args.get(i + 1).map(String::as_str) == Some("--dry-run");
                let receipt = ping_site_indexnow(dry_run)?;
                match receipt.outcome {
                    IndexNowOutcome::DryRun => {
                        println!(
                            "INDEXNOW_DRY_RUN: {} URLs ready for {} (keyLocation={})",
                            receipt.url_count, receipt.endpoint, receipt.key_location
                        );
                        println!("{}", receipt.payload);
                    }
                    IndexNowOutcome::AcceptedImmediate => {
                        println!(
                            "INDEXNOW_PING_OK: HTTP {} AcceptedImmediate ({} URLs -> {})",
                            receipt.http_status.unwrap_or(200),
                            receipt.url_count,
                            receipt.endpoint
                        );
                    }
                    IndexNowOutcome::AcceptedPendingKeyValidation => {
                        println!(
                            "INDEXNOW_PING_OK: HTTP {} AcceptedPendingKeyValidation ({} URLs -> {})",
                            receipt.http_status.unwrap_or(202),
                            receipt.url_count,
                            receipt.endpoint
                        );
                    }
                }
                i += if dry_run { 2 } else { 1 };
            }
            _ => {
                return Err(SiteError::CliUsage(
                    "Unknown CLI flag (supported: --stage-mockup <dir>, --emit-standalone <file>, --print-wasm-b64, --verify-live <origin> [--wait <secs>], --ping-indexnow [--dry-run])",
                ))
            }
        }
    }
    Ok(())
}
