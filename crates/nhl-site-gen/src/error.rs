// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0

use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SiteError {
    Io { path: PathBuf, source: io::Error },
    MissingWasm(PathBuf),
    CliUsage(&'static str),
    LiveVerify(String),
    IndexNow(String),
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "I/O error on {}: {source}", path.display()),
            Self::MissingWasm(p) => write!(
                f,
                "Missing compiled WASM binary at {} (run `cargo build --release -p rehoboam-wasm --target wasm32-unknown-unknown` first)",
                p.display()
            ),
            Self::CliUsage(msg) => f.write_str(msg),
            Self::LiveVerify(msg) => f.write_str(msg),
            Self::IndexNow(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for SiteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
