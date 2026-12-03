// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Pure-Std Rust IndexNow protocol implementation (`#![forbid(unsafe_code)]`, zero external deps).
//!
//! Supports deterministic JSON payload generation from `ssot::SITE_ROUTES`, pre-flight live key
//! verification against `<origin>/<INDEXNOW_KEY>.txt`, offline `--dry-run`, and fail-closed HTTP
//! status classification (`200 OK` / `202 Accepted` only).

use std::io::Write;
use std::process::{Command, Stdio};

use crate::error::SiteError;
use crate::geo_seo::json_escape;
use crate::ssot::{CANONICAL_ORIGIN, INDEXNOW_ENDPOINT, INDEXNOW_KEY, SITE_ROUTES};
use crate::verify_live::audit_indexnow_key_body;

/// Official IndexNow batch cap per POST submission.
pub const INDEXNOW_MAX_URLS: usize = 10_000;

/// Verified submission result for an IndexNow ping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexNowOutcome {
    /// Offline dry-run: payload validated locally with zero network I/O.
    DryRun,
    /// HTTP 200 OK — URLs received and key verified immediately.
    AcceptedImmediate,
    /// HTTP 202 Accepted — URLs received; search engine key validation pending asynchronously.
    AcceptedPendingKeyValidation,
}

/// Structured receipt returned by `submit_indexnow` / `ping_site_indexnow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexNowReceipt {
    pub endpoint: String,
    pub origin: String,
    pub key_location: String,
    pub url_count: usize,
    pub http_status: Option<u16>,
    pub outcome: IndexNowOutcome,
    pub payload: String,
}

/// Validates an IndexNow key per spec: 8..=128 ASCII alphanumeric or hyphen characters.
pub fn validate_indexnow_key(key: &str) -> Result<(), SiteError> {
    if !(8..=128).contains(&key.len()) {
        return Err(SiteError::IndexNow(format!(
            "Invalid IndexNow key length {} (spec requires 8..=128 characters)",
            key.len()
        )));
    }
    if !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(SiteError::IndexNow(
            "Invalid IndexNow key charset (spec allows only a-z, A-Z, 0-9, and '-')".to_string(),
        ));
    }
    Ok(())
}

/// Extracts and validates the `host[:port]` authority from an `http://` or `https://` origin.
pub fn extract_host(origin: &str) -> Result<&str, SiteError> {
    let trimmed = origin.trim().trim_end_matches('/');
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| {
            SiteError::IndexNow(format!(
                "IndexNow origin must start with https:// or http:// (got '{origin}')"
            ))
        })?;
    if rest.is_empty()
        || rest.contains('/')
        || rest.contains('?')
        || rest.contains('#')
        || rest.contains('@')
        || rest.bytes().any(|b| b.is_ascii_whitespace())
    {
        return Err(SiteError::IndexNow(format!(
            "Invalid IndexNow origin authority '{origin}' (must be bare scheme://host[:port])"
        )));
    }
    Ok(rest)
}

/// Returns all canonical bilingual URLs from `ssot::SITE_ROUTES` for production IndexNow pings.
pub fn canonical_indexnow_urls() -> Vec<String> {
    SITE_ROUTES
        .iter()
        .map(|r| format!("{CANONICAL_ORIGIN}{}", r.canonical_path))
        .collect()
}

/// Returns all bilingual route URLs anchored to the given origin (supports localhost test seams).
pub fn urls_for_origin(origin: &str) -> Result<Vec<String>, SiteError> {
    let _host = extract_host(origin)?;
    let clean = origin.trim().trim_end_matches('/');
    Ok(SITE_ROUTES
        .iter()
        .map(|r| format!("{clean}{}", r.canonical_path))
        .collect())
}

/// Builds a strictly validated RFC 8259 JSON POST payload for IndexNow.
pub fn build_indexnow_payload(
    origin: &str,
    key: &str,
    urls: &[String],
) -> Result<String, SiteError> {
    validate_indexnow_key(key)?;
    let host = extract_host(origin)?;
    let clean_origin = origin.trim().trim_end_matches('/');

    if urls.is_empty() {
        return Err(SiteError::IndexNow(
            "IndexNow urlList must contain at least 1 URL".to_string(),
        ));
    }
    if urls.len() > INDEXNOW_MAX_URLS {
        return Err(SiteError::IndexNow(format!(
            "IndexNow urlList exceeds spec maximum of {INDEXNOW_MAX_URLS} URLs (got {})",
            urls.len()
        )));
    }

    let https_prefix = format!("https://{host}/");
    let http_prefix = format!("http://{host}/");
    let https_bare = format!("https://{host}");
    let http_bare = format!("http://{host}");

    let mut url_items = String::with_capacity(urls.len() * 64);
    for (idx, url) in urls.iter().enumerate() {
        let belongs_to_host = url.starts_with(&https_prefix)
            || url.starts_with(&http_prefix)
            || url == &https_bare
            || url == &http_bare;
        if !belongs_to_host {
            return Err(SiteError::IndexNow(format!(
                "IndexNow URL '{url}' does not belong to host '{host}' (would trigger HTTP 422)"
            )));
        }
        if idx > 0 {
            url_items.push(',');
        }
        url_items.push('"');
        url_items.push_str(&json_escape(url));
        url_items.push('"');
    }

    let key_location = format!("{clean_origin}/{key}.txt");
    Ok(format!(
        "{{\"host\":\"{}\",\"key\":\"{}\",\"keyLocation\":\"{}\",\"urlList\":[{}]}}",
        json_escape(host),
        json_escape(key),
        json_escape(&key_location),
        url_items,
    ))
}

fn compact_snippet(body: &str) -> String {
    let single_line = body
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    for (idx, ch) in single_line.chars().enumerate() {
        if idx >= 200 {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

/// Fail-closed classifier for IndexNow HTTP status codes.
pub fn classify_indexnow_status(status: u16, body: &str) -> Result<IndexNowOutcome, SiteError> {
    let detail = compact_snippet(body);
    let suffix = if detail.is_empty() {
        String::new()
    } else {
        format!(" (body: {detail})")
    };
    match status {
        200 => Ok(IndexNowOutcome::AcceptedImmediate),
        202 => Ok(IndexNowOutcome::AcceptedPendingKeyValidation),
        400 => Err(SiteError::IndexNow(format!(
            "IndexNow HTTP 400 Bad Request — invalid payload format{suffix}"
        ))),
        403 => Err(SiteError::IndexNow(format!(
            "IndexNow HTTP 403 Forbidden — key rejected or keyLocation unreachable{suffix}"
        ))),
        422 => Err(SiteError::IndexNow(format!(
            "IndexNow HTTP 422 Unprocessable Entity — URLs do not match host or key{suffix}"
        ))),
        429 => Err(SiteError::IndexNow(format!(
            "IndexNow HTTP 429 Too Many Requests — rate limited, retry later{suffix}"
        ))),
        other => Err(SiteError::IndexNow(format!(
            "IndexNow unexpected HTTP {other}{suffix}"
        ))),
    }
}

/// Verifies that `<origin>/<key>.txt` is already live and returns the exact key before pinging.
pub fn verify_live_key_file(origin: &str, key: &str) -> Result<(), SiteError> {
    validate_indexnow_key(key)?;
    let _host = extract_host(origin)?;
    let clean = origin.trim().trim_end_matches('/');
    let key_url = format!("{clean}/{key}.txt");
    let out = Command::new("curl")
        .args(["-sS", "-f", "-L", "--max-time", "10", &key_url])
        .output()
        .map_err(|e| SiteError::IndexNow(format!("Failed to execute curl for key preflight: {e}")))?;
    if !out.status.success() {
        return Err(SiteError::IndexNow(format!(
            "IndexNow key preflight failed at {key_url} (deploy {key}.txt to production before pinging): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let issues = audit_indexnow_key_body(&body, key);
    if !issues.is_empty() {
        return Err(SiteError::IndexNow(format!(
            "IndexNow key preflight rejected {key_url}: {}",
            issues.join("; ")
        )));
    }
    Ok(())
}

/// Submits an IndexNow JSON batch via `curl` (passing JSON on stdin) or executes an offline dry-run.
pub fn submit_indexnow(
    endpoint: &str,
    origin: &str,
    key: &str,
    urls: &[String],
    dry_run: bool,
    verify_key_first: bool,
) -> Result<IndexNowReceipt, SiteError> {
    let clean_endpoint = endpoint.trim();
    if !clean_endpoint.starts_with("https://") && !clean_endpoint.starts_with("http://") {
        return Err(SiteError::IndexNow(format!(
            "IndexNow endpoint must start with https:// or http:// (got '{endpoint}')"
        )));
    }
    let payload = build_indexnow_payload(origin, key, urls)?;
    let clean_origin = origin.trim().trim_end_matches('/');
    let key_location = format!("{clean_origin}/{key}.txt");

    if dry_run {
        return Ok(IndexNowReceipt {
            endpoint: clean_endpoint.to_string(),
            origin: clean_origin.to_string(),
            key_location,
            url_count: urls.len(),
            http_status: None,
            outcome: IndexNowOutcome::DryRun,
            payload,
        });
    }

    if verify_key_first {
        verify_live_key_file(clean_origin, key)?;
    }

    let mut child = Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "15",
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json; charset=utf-8",
            "--data-binary",
            "@-",
            "-w",
            "\n%{http_code}",
            clean_endpoint,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| SiteError::IndexNow(format!("Failed to spawn curl for IndexNow POST: {e}")))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(payload.as_bytes()).map_err(|e| {
            SiteError::IndexNow(format!("Failed to write IndexNow payload to curl stdin: {e}"))
        })?;
    }

    let out = child.wait_with_output().map_err(|e| {
        SiteError::IndexNow(format!("Failed waiting for curl IndexNow POST: {e}"))
    })?;
    if !out.status.success() {
        return Err(SiteError::IndexNow(format!(
            "IndexNow POST to {clean_endpoint} failed (curl {}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }

    let stdout_text = String::from_utf8_lossy(&out.stdout);
    let (resp_body, status_str) = match stdout_text.rsplit_once('\n') {
        Some((body, code)) => (body, code.trim()),
        None => ("", stdout_text.trim()),
    };
    let status: u16 = status_str.parse().map_err(|_| {
        SiteError::IndexNow(format!(
            "Could not parse HTTP status code from curl output ('{status_str}')"
        ))
    })?;
    let outcome = classify_indexnow_status(status, resp_body)?;

    Ok(IndexNowReceipt {
        endpoint: clean_endpoint.to_string(),
        origin: clean_origin.to_string(),
        key_location,
        url_count: urls.len(),
        http_status: Some(status),
        outcome,
        payload,
    })
}

/// High-level CLI entrypoint for `--ping-indexnow [--dry-run]`.
///
/// Honors optional `NHL_INDEXNOW_ENDPOINT` and `NHL_INDEXNOW_ORIGIN` overrides for local
/// verification seams while defaulting strictly to `ssot::INDEXNOW_ENDPOINT` and
/// `ssot::CANONICAL_ORIGIN`.
pub fn ping_site_indexnow(dry_run: bool) -> Result<IndexNowReceipt, SiteError> {
    let endpoint = match std::env::var("NHL_INDEXNOW_ENDPOINT") {
        Ok(val) if !val.trim().is_empty() => val,
        _ => INDEXNOW_ENDPOINT.to_string(),
    };
    let origin = match std::env::var("NHL_INDEXNOW_ORIGIN") {
        Ok(val) if !val.trim().is_empty() => val,
        _ => CANONICAL_ORIGIN.to_string(),
    };
    let urls = urls_for_origin(&origin)?;
    submit_indexnow(&endpoint, &origin, INDEXNOW_KEY, &urls, dry_run, true)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use super::{
        build_indexnow_payload, canonical_indexnow_urls, classify_indexnow_status, extract_host,
        submit_indexnow, urls_for_origin, validate_indexnow_key, IndexNowOutcome,
    };
    use crate::ssot::{CANONICAL_ORIGIN, INDEXNOW_KEY, INDEXNOW_KEY_FILE, SITE_ROUTES};

    fn read_http_request(stream: &mut std::net::TcpStream) -> String {
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut content_len: Option<usize> = None;
        let mut header_end: Option<usize> = None;

        while let Ok(n) = stream.read(&mut chunk) {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            if header_end.is_none() {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    let hdr_str = String::from_utf8_lossy(&buf[..pos]);
                    for line in hdr_str.lines() {
                        if let Some((k, v)) = line.split_once(':') {
                            if k.trim().eq_ignore_ascii_case("content-length") {
                                content_len = v.trim().parse::<usize>().ok();
                            }
                        }
                    }
                }
            }
            if let Some(he) = header_end {
                let want = content_len.unwrap_or(0);
                if buf.len() >= he + want {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn validates_key_spec_and_ssot_zero_split_constants() {
        assert_eq!(INDEXNOW_KEY_FILE, format!("{INDEXNOW_KEY}.txt"));
        assert_eq!(INDEXNOW_KEY.len(), 32);
        assert!(validate_indexnow_key(INDEXNOW_KEY).is_ok());
        assert!(validate_indexnow_key("abcd-1234").is_ok());
        assert!(validate_indexnow_key("a".repeat(128).as_str()).is_ok());

        assert!(validate_indexnow_key("short77").is_err());
        assert!(validate_indexnow_key("a".repeat(129).as_str()).is_err());
        assert!(validate_indexnow_key("bad_underscore_key").is_err());
        assert!(validate_indexnow_key("bad/slash/key").is_err());
        assert!(validate_indexnow_key("bad.dot.key").is_err());
    }

    #[test]
    fn validates_host_extraction_and_payload_boundaries() {
        assert_eq!(extract_host("https://nohumanlab.com").unwrap(), "nohumanlab.com");
        assert_eq!(extract_host("https://nohumanlab.com/").unwrap(), "nohumanlab.com");
        assert_eq!(extract_host("http://127.0.0.1:8080").unwrap(), "127.0.0.1:8080");
        assert!(extract_host("ftp://nohumanlab.com").is_err());
        assert!(extract_host("https://nohumanlab.com/subpath").is_err());
        assert!(extract_host("https://user@nohumanlab.com").is_err());

        let urls = canonical_indexnow_urls();
        assert_eq!(urls.len(), SITE_ROUTES.len());
        let payload = build_indexnow_payload(CANONICAL_ORIGIN, INDEXNOW_KEY, &urls).unwrap();
        assert!(payload.starts_with("{\"host\":\"nohumanlab.com\",\"key\":\""));
        assert!(payload.contains(&format!("\"keyLocation\":\"https://nohumanlab.com/{INDEXNOW_KEY_FILE}\"")));

        // Rejects empty URL list and cross-host URL poisoning.
        assert!(build_indexnow_payload(CANONICAL_ORIGIN, INDEXNOW_KEY, &[]).is_err());
        let cross_host = vec!["https://evil.example.com/".to_string()];
        assert!(build_indexnow_payload(CANONICAL_ORIGIN, INDEXNOW_KEY, &cross_host).is_err());
    }

    #[test]
    fn classifies_indexnow_http_statuses_fail_closed() {
        assert_eq!(classify_indexnow_status(200, "").unwrap(), IndexNowOutcome::AcceptedImmediate);
        assert_eq!(
            classify_indexnow_status(202, "Accepted").unwrap(),
            IndexNowOutcome::AcceptedPendingKeyValidation
        );
        for code in [400u16, 403, 422, 429, 500, 503] {
            let err = classify_indexnow_status(code, "error detail").unwrap_err();
            assert!(err.to_string().contains(&code.to_string()));
        }
    }

    #[test]
    fn real_http_seam_200_ok_verifies_key_then_posts_exact_json() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let captured = Arc::new(Mutex::new(Vec::<String>::new()));
        let captured_srv = Arc::clone(&captured);

        let srv = thread::spawn(move || {
            for idx in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let req = read_http_request(&mut stream);
                captured_srv.lock().unwrap().push(req);
                let resp = if idx == 0 {
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        INDEXNOW_KEY.len(),
                        INDEXNOW_KEY
                    )
                } else {
                    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK".to_string()
                };
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });

        let origin = format!("http://{addr}");
        let endpoint = format!("http://{addr}/indexnow");
        let urls = urls_for_origin(&origin).unwrap();
        let receipt = submit_indexnow(&endpoint, &origin, INDEXNOW_KEY, &urls, false, true).unwrap();
        srv.join().unwrap();

        assert_eq!(receipt.http_status, Some(200));
        assert_eq!(receipt.outcome, IndexNowOutcome::AcceptedImmediate);
        assert_eq!(receipt.url_count, SITE_ROUTES.len());

        let reqs = captured.lock().unwrap();
        assert_eq!(reqs.len(), 2);
        assert!(reqs[0].starts_with(&format!("GET /{INDEXNOW_KEY_FILE} HTTP/")));
        assert!(reqs[1].starts_with("POST /indexnow HTTP/"));
        assert!(reqs[1].to_ascii_lowercase().contains("content-type: application/json; charset=utf-8"));
        let (_, body) = reqs[1].split_once("\r\n\r\n").unwrap();
        assert_eq!(body, receipt.payload);
    }

    #[test]
    fn real_http_seam_202_accepted_and_403_422_fail_closed() {
        for (status_line, expected_ok) in [
            ("HTTP/1.1 202 Accepted", true),
            ("HTTP/1.1 403 Forbidden", false),
            ("HTTP/1.1 422 Unprocessable Entity", false),
            ("HTTP/1.1 429 Too Many Requests", false),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let line = status_line.to_string();
            let srv = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = read_http_request(&mut stream);
                let resp = format!("{line}\r\nContent-Length: 4\r\nConnection: close\r\n\r\ntest");
                stream.write_all(resp.as_bytes()).unwrap();
            });

            let origin = format!("http://{addr}");
            let endpoint = format!("http://{addr}/indexnow");
            let urls = urls_for_origin(&origin).unwrap();
            let res = submit_indexnow(&endpoint, &origin, INDEXNOW_KEY, &urls, false, false);
            srv.join().unwrap();

            if expected_ok {
                let receipt = res.unwrap();
                assert_eq!(receipt.http_status, Some(202));
                assert_eq!(receipt.outcome, IndexNowOutcome::AcceptedPendingKeyValidation);
            } else {
                assert!(res.is_err(), "Expected fail-closed Err for {status_line}");
            }
        }
    }

    #[test]
    fn real_http_seam_missing_key_aborts_before_sending_post() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let req_count = Arc::new(Mutex::new(0usize));
        let req_count_srv = Arc::clone(&req_count);

        let srv = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = read_http_request(&mut stream);
            *req_count_srv.lock().unwrap() += 1;
            let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found";
            stream.write_all(resp.as_bytes()).unwrap();
        });

        let origin = format!("http://{addr}");
        let endpoint = format!("http://{addr}/indexnow");
        let urls = urls_for_origin(&origin).unwrap();
        let err = submit_indexnow(&endpoint, &origin, INDEXNOW_KEY, &urls, false, true).unwrap_err();
        srv.join().unwrap();

        assert!(err.to_string().contains("preflight failed"));
        assert_eq!(*req_count.lock().unwrap(), 1, "Must abort after failed key preflight without POST");
    }

    #[test]
    fn dry_run_performs_zero_network_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let origin = format!("http://{addr}");
        let endpoint = format!("http://{addr}/indexnow");
        let urls = urls_for_origin(&origin).unwrap();

        let receipt = submit_indexnow(&endpoint, &origin, INDEXNOW_KEY, &urls, true, true).unwrap();
        assert_eq!(receipt.outcome, IndexNowOutcome::DryRun);
        assert_eq!(receipt.http_status, None);
        assert_eq!(receipt.url_count, SITE_ROUTES.len());

        let accept_res = listener.accept();
        assert!(
            matches!(accept_res, Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock),
            "Dry-run must not open any TCP connection"
        );
    }
}
