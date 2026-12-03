// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Bounded retry poller for post-deploy live verification (`--verify-live <origin> --wait <secs>`).
//!
//! Ensures Cloudflare Pages finishes propagating the newly merged `MANIFEST.sha256` before
//! automated IndexNow pings fire from GitHub Actions.

use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::error::SiteError;
use crate::verify_live::verify_live_origin;

/// Maximum permitted `--wait` duration for post-deploy live verification (10 minutes).
pub const MAX_WAIT_SECS: u64 = 600;
/// Polling interval while waiting for Cloudflare Pages edge propagation.
pub const DEFAULT_POLL_INTERVAL_SECS: u64 = 15;

/// Parses and bounds the `--wait <secs>` CLI argument fail-closed (`0..=MAX_WAIT_SECS`).
pub fn parse_wait_seconds(raw: &str) -> Result<u64, SiteError> {
    let secs = raw.trim().parse::<u64>().map_err(|_| {
        SiteError::CliUsage("Expected integer seconds (0..=600) after --wait")
    })?;
    if secs > MAX_WAIT_SECS {
        return Err(SiteError::CliUsage(
            "--wait seconds exceeds maximum allowed cap of 600s",
        ));
    }
    Ok(secs)
}

/// Deterministic retry engine used to wait for Cloudflare Pages edge parity before IndexNow pings.
pub fn retry_until_verified<F, S>(
    max_wait_secs: u64,
    poll_interval_secs: u64,
    mut probe: F,
    mut sleep_fn: S,
) -> Result<u32, SiteError>
where
    F: FnMut(u32) -> Result<(), SiteError>,
    S: FnMut(u64),
{
    let step = poll_interval_secs.max(1);
    let mut elapsed: u64 = 0;
    let mut attempt: u32 = 0;
    loop {
        attempt += 1;
        match probe(attempt) {
            Ok(()) => return Ok(attempt),
            Err(err) => {
                if elapsed >= max_wait_secs {
                    return Err(err);
                }
                let remaining = max_wait_secs - elapsed;
                let nap = step.min(remaining);
                sleep_fn(nap);
                elapsed += nap;
            }
        }
    }
}

/// Runs `verify_live_origin` with bounded retry polling until remote `MANIFEST.sha256` matches.
pub fn verify_live_with_wait(
    root: &Path,
    origin: &str,
    max_wait_secs: u64,
) -> Result<u32, SiteError> {
    retry_until_verified(
        max_wait_secs,
        DEFAULT_POLL_INTERVAL_SECS,
        |attempt| {
            let res = verify_live_origin(root, origin);
            if res.is_err() && max_wait_secs > 0 {
                eprintln!(
                    "Waiting for live edge propagation on {origin} (attempt {attempt}, retrying in up to {DEFAULT_POLL_INTERVAL_SECS}s)..."
                );
            }
            res
        },
        |secs| thread::sleep(Duration::from_secs(secs)),
    )
}

#[cfg(test)]
mod tests {
    use super::{parse_wait_seconds, retry_until_verified};
    use crate::error::SiteError;

    #[test]
    fn wait_parser_and_retry_loop_handle_propagation_and_timeout_fail_closed() {
        assert_eq!(parse_wait_seconds("0").unwrap(), 0);
        assert_eq!(parse_wait_seconds("180").unwrap(), 180);
        assert_eq!(parse_wait_seconds("600").unwrap(), 600);
        assert!(parse_wait_seconds("601").is_err());
        assert!(parse_wait_seconds("-1").is_err());
        assert!(parse_wait_seconds("abc").is_err());

        // Succeeds immediately on attempt 1 with zero sleeps.
        let mut sleeps = Vec::new();
        let attempts = retry_until_verified(180, 15, |_| Ok(()), |s| sleeps.push(s)).unwrap();
        assert_eq!(attempts, 1);
        assert!(sleeps.is_empty());

        // Succeeds on attempt 3 after two 15s naps.
        let mut sleeps2 = Vec::new();
        let attempts2 = retry_until_verified(
            60,
            15,
            |n| {
                if n < 3 {
                    Err(SiteError::LiveVerify("manifest mismatch".to_string()))
                } else {
                    Ok(())
                }
            },
            |s| sleeps2.push(s),
        )
        .unwrap();
        assert_eq!(attempts2, 3);
        assert_eq!(sleeps2, vec![15, 15]);

        // Fails closed once max_wait_secs is exhausted (cap tail sleep accurately).
        let mut sleeps3 = Vec::new();
        let err = retry_until_verified(
            25,
            15,
            |n| Err(SiteError::LiveVerify(format!("stale attempt {n}"))),
            |s| sleeps3.push(s),
        )
        .unwrap_err();
        assert_eq!(sleeps3, vec![15, 10]);
        assert!(err.to_string().contains("stale attempt 3"));

        // Zero wait executes exactly 1 attempt with zero sleeps.
        let mut sleeps4 = Vec::new();
        assert!(retry_until_verified(
            0,
            15,
            |_| Err(SiteError::LiveVerify("fail fast".to_string())),
            |s| sleeps4.push(s),
        )
        .is_err());
        assert!(sleeps4.is_empty());
    }
}
