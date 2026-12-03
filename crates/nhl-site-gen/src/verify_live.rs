// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Fail-closed live production cutover verifier (`--verify-live <https://origin>`).
//!
//! Validates all 15 edge production invariants: Strict WASM CSP (`'wasm-unsafe-eval'`,
//! zero `'unsafe-inline'`), zero Stealth `X-Robots-Tag: noindex`, `robots.txt Allow: /`
//! (zero `Disallow: /`), HSTS + `nosniff`, `application/wasm` MIME on `rehoboam_ring.wasm`,
//! immutable cache on `/assets/fonts/*`, `/assets/brand/*`, and `/assets/horizons/*`,
//! canonical `www → apex` `301` redirect, bilingual `404` `noindex` guard, and byte-for-byte
//! FIPS 180-4 `MANIFEST.sha256` parity.

use std::path::Path;
use std::process::Command;

pub use crate::verify_wait::{
    parse_wait_seconds, retry_until_verified, verify_live_with_wait, DEFAULT_POLL_INTERVAL_SECS,
    MAX_WAIT_SECS,
};

use crate::error::SiteError;
use crate::read_utf8;
use crate::ssot::{
    BRAND_LOGO_LIGHT, CONTACT_EMAIL, CSP_FORBIDDEN_INLINE_TOKEN, CSP_REQUIRED_WASM_TOKEN,
    FONT_PROBE_PATH, HORIZON_PROBE_PATH, INDEXNOW_KEY, INDEXNOW_KEY_FILE, SITE_NAME,
    WASM_ASSET_PATH,
};

/// Pure deterministic header auditor for root HTML responses.
/// Returns an empty `Vec` only when all security, SEO, and WASM execution invariants hold.
pub fn audit_edge_headers(raw_headers: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let mut saw_200 = false;
    let mut csp_val: Option<String> = None;
    let mut robots_hdr: Option<String> = None;
    let mut has_hsts = false;
    let mut has_nosniff = false;

    for line in raw_headers.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("HTTP/") && (trimmed.contains(" 200 ") || trimmed.ends_with(" 200")) {
            saw_200 = true;
            csp_val = None;
            robots_hdr = None;
            has_hsts = false;
            has_nosniff = false;
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_ascii_lowercase();
            match key.as_str() {
                "content-security-policy" => csp_val = Some(val),
                "x-robots-tag" => robots_hdr = Some(val),
                "strict-transport-security" if val.contains("max-age=") => has_hsts = true,
                "x-content-type-options" if val.contains("nosniff") => has_nosniff = true,
                _ => {}
            }
        }
    }

    if !saw_200 {
        issues.push("Expected HTTP 200 status on root document".to_string());
    }
    match csp_val {
        None => issues.push("Missing Content-Security-Policy response header".to_string()),
        Some(csp) => {
            if !csp.contains(CSP_REQUIRED_WASM_TOKEN) {
                issues.push(format!(
                    "CSP lacks {CSP_REQUIRED_WASM_TOKEN} in script-src (blocks rehoboam_ring.wasm at edge)"
                ));
            }
            if csp.contains(CSP_FORBIDDEN_INLINE_TOKEN) {
                issues.push(format!(
                    "CSP contains forbidden {CSP_FORBIDDEN_INLINE_TOKEN} (edge rule overriding Strict Zero-Inline CSP)"
                ));
            }
        }
    }
    if let Some(rt) = robots_hdr {
        if rt.contains("noindex") || rt.contains("nofollow") {
            issues.push(format!(
                "Forbidden Stealth X-Robots-Tag header still active on production ('{rt}')"
            ));
        }
    }
    if !has_hsts {
        issues.push("Missing Strict-Transport-Security (HSTS) response header".to_string());
    }
    if !has_nosniff {
        issues.push("Missing X-Content-Type-Options: nosniff response header".to_string());
    }
    issues
}

/// Pure deterministic auditor for `/robots.txt` (rejects Stealth Embargo `Disallow: /`).
pub fn audit_robots_txt(body: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let mut has_allow_root = false;
    let mut has_disallow_root = false;

    for line in body.lines() {
        let clean = line.split('#').next().unwrap_or("").trim().to_ascii_lowercase();
        if clean == "allow: /" {
            has_allow_root = true;
        }
        if clean == "disallow: /" {
            has_disallow_root = true;
        }
    }

    if has_disallow_root {
        issues.push("robots.txt contains Stealth Embargo 'Disallow: /' (blocks all search engines)".to_string());
    }
    if !has_allow_root {
        issues.push("robots.txt missing expected 'Allow: /' directive".to_string());
    }
    issues
}

/// Pure deterministic header auditor for WebAssembly module MIME compliance.
pub fn audit_wasm_headers(raw_headers: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let mut saw_200 = false;
    let mut ct_val: Option<String> = None;

    for line in raw_headers.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("HTTP/") && (trimmed.contains(" 200 ") || trimmed.ends_with(" 200")) {
            saw_200 = true;
            ct_val = None;
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-type") {
                ct_val = Some(v.trim().to_ascii_lowercase());
            }
        }
    }

    if !saw_200 {
        issues.push(format!("Expected HTTP 200 on WASM binary probe ({WASM_ASSET_PATH})"));
    }
    match ct_val {
        None => issues.push("Missing Content-Type header on rehoboam_ring.wasm".to_string()),
        Some(ct) if !ct.contains("application/wasm") => {
            issues.push(format!(
                "Expected Content-Type 'application/wasm' on {WASM_ASSET_PATH}, got '{ct}'"
            ));
        }
        Some(_) => {}
    }
    issues
}

/// Pure deterministic header auditor for immutable static assets (`/assets/{fonts,brand,horizons}/*`).
pub fn audit_immutable_asset_headers(raw_headers: &str, label: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let mut saw_200 = false;
    let mut cache_val: Option<String> = None;

    for line in raw_headers.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("HTTP/") && (trimmed.contains(" 200 ") || trimmed.ends_with(" 200")) {
            saw_200 = true;
            cache_val = None;
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("cache-control") {
                cache_val = Some(v.trim().to_ascii_lowercase());
            }
        }
    }

    if !saw_200 {
        issues.push(format!("Expected HTTP 200 on immutable static asset probe ({label})"));
    }
    match cache_val {
        None => issues.push(format!("Missing Cache-Control header on {label}")),
        Some(cc) if !cc.contains("immutable") => {
            issues.push(format!("Expected immutable Cache-Control on {label}, got '{cc}'"));
        }
        Some(_) => {}
    }
    issues
}

/// Pure deterministic auditor for canonical `www.<host> → <apex>` `301` redirect headers.
pub fn audit_www_redirect_headers(raw_headers: &str, expected_apex: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let mut saw_301 = false;
    let mut loc_val: Option<String> = None;

    for line in raw_headers.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("HTTP/") {
            if trimmed.contains(" 301 ") || trimmed.ends_with(" 301") || trimmed.contains(" 308 ") || trimmed.ends_with(" 308") {
                saw_301 = true;
            }
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("location") {
                loc_val = Some(v.trim().to_string());
            }
        }
    }

    if !saw_301 {
        issues.push(format!(
            "Expected HTTP 301/308 permanent redirect on www subdomain toward {expected_apex}/"
        ));
    }
    let want_prefix = expected_apex.trim_end_matches('/');
    match loc_val {
        None => issues.push("Missing Location header on www canonical redirect".to_string()),
        Some(loc) if !loc.starts_with(want_prefix) => {
            issues.push(format!(
                "Expected www Location header starting with '{want_prefix}', got '{loc}'"
            ));
        }
        Some(_) => {}
    }
    issues
}

/// Pure deterministic auditor for fail-closed 404 route (`HTTP 404` + `noindex, follow`).
pub fn audit_404_response(raw_http: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let first_line = raw_http.lines().next().unwrap_or("").trim();
    if !(first_line.starts_with("HTTP/") && (first_line.contains(" 404 ") || first_line.ends_with(" 404"))) {
        issues.push(format!(
            "Expected HTTP 404 on unverified route probe, got '{first_line}'"
        ));
    }
    let lower = raw_http.to_ascii_lowercase();
    if !lower.contains("noindex") {
        issues.push("404 response body missing 'noindex' robots directive".to_string());
    }
    issues
}

/// Pure deterministic auditor for `/llms.txt` AI Search discovery index.
pub fn audit_llms_txt(body: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let trimmed = body.trim();
    let expected_heading = format!("# {SITE_NAME}");
    if !trimmed.starts_with(&expected_heading) {
        issues.push(format!("llms.txt must start with '{expected_heading}' heading"));
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("<!doctype html>") || lower.contains("<html") {
        issues.push("llms.txt returned HTML instead of Markdown/plain-text index".to_string());
    }
    if !trimmed.contains("/llms-full.txt") {
        issues.push("llms.txt missing link to /llms-full.txt corpus".to_string());
    }
    issues
}

/// Pure deterministic auditor for `/llms-full.txt` full bilingual Markdown corpus.
pub fn audit_llms_full_txt(body: &str) -> Vec<String> {
    let mut issues = audit_llms_txt(body);
    let trimmed = body.trim();
    if trimmed.len() < 10_000 {
        issues.push(format!(
            "llms-full.txt unexpectedly short ({}B < 10,000B bilingual corpus minimum)",
            trimmed.len()
        ));
    }
    if !trimmed.contains("SOURCE: ") {
        issues.push("llms-full.txt missing per-page SOURCE corpus delimiters".to_string());
    }
    issues
}

/// Pure deterministic auditor for `/<INDEXNOW_KEY>.txt` plain-text ownership key file.
pub fn audit_indexnow_key_body(body: &str, expected_key: &str) -> Vec<String> {
    let mut issues = Vec::new();
    let lower = body.to_ascii_lowercase();
    if lower.contains("<!doctype html>") || lower.contains("<html") {
        issues.push(format!(
            "IndexNow key file returned HTML instead of plain-text key ({expected_key}.txt)"
        ));
        return issues;
    }
    if body != expected_key {
        if body.trim() == expected_key {
            issues.push(format!(
                "IndexNow key file contains unexpected leading/trailing whitespace ({expected_key}.txt)"
            ));
        } else {
            issues.push(format!(
                "IndexNow key file body mismatch (expected exact key '{expected_key}')"
            ));
        }
    }
    issues
}

/// Pure deterministic auditor checking that Cloudflare Email Obfuscation does not rewrite
/// raw HTML contact links or inject `/cdn-cgi/scripts/.../email-decode.min.js`.
pub fn audit_root_html_clean(body: &str) -> Vec<String> {
    let mut issues = Vec::new();
    if body.contains("/cdn-cgi/l/email-protection") || body.contains("email-decode.min.js") {
        issues.push(
            "Cloudflare Email Address Obfuscation is active (rewrites mailto links to [email protected] and injects /cdn-cgi/ script — disable in Cloudflare Scrape Shield)".to_string(),
        );
    }
    let expected_mailto = format!("mailto:{CONTACT_EMAIL}");
    if !body.contains(&expected_mailto) {
        issues.push(format!(
            "Root HTML missing raw '{expected_mailto}' link (possible edge email obfuscation)"
        ));
    }
    issues
}

fn curl_fetch(args: &[&str]) -> Result<String, SiteError> {
    let out = Command::new("curl")
        .args(args)
        .output()
        .map_err(|e| SiteError::LiveVerify(format!("Failed to execute curl: {e}")))?;
    if !out.status.success() {
        return Err(SiteError::LiveVerify(format!(
            "curl {:?} exited with {}: {}",
            args,
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn derive_www_probe_url(clean_origin: &str) -> Option<String> {
    let host = clean_origin.strip_prefix("https://")?;
    if host.contains('/') || host.contains(':') || host.starts_with("www.") || host == "localhost" {
        return None;
    }
    Some(format!("https://www.{host}/"))
}

pub fn verify_live_origin(root: &Path, origin: &str) -> Result<(), SiteError> {
    let clean = origin.trim_end_matches('/');
    if !clean.starts_with("https://") && !clean.starts_with("http://") {
        return Err(SiteError::CliUsage(
            "Origin for --verify-live must start with https:// or http://",
        ));
    }

    let root_url = format!("{clean}/");
    let root_hdrs = curl_fetch(&["-sS", "-I", "-L", "--max-time", "10", &root_url])?;
    let mut all_issues = audit_edge_headers(&root_hdrs);

    let robots_url = format!("{clean}/robots.txt");
    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &robots_url]) {
        Ok(rbody) => all_issues.extend(audit_robots_txt(&rbody)),
        Err(e) => all_issues.push(format!("robots.txt probe failed ({robots_url}): {e}")),
    }

    let llms_url = format!("{clean}/llms.txt");
    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &llms_url]) {
        Ok(lbody) => all_issues.extend(audit_llms_txt(&lbody)),
        Err(e) => all_issues.push(format!("llms.txt probe failed ({llms_url}): {e}")),
    }

    let llms_full_url = format!("{clean}/llms-full.txt");
    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &llms_full_url]) {
        Ok(lfbody) => all_issues.extend(audit_llms_full_txt(&lfbody)),
        Err(e) => all_issues.push(format!("llms-full.txt probe failed ({llms_full_url}): {e}")),
    }

    let md_home_url = format!("{clean}/index.md");
    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &md_home_url]) {
        Ok(mdbody) if mdbody.to_ascii_lowercase().contains("<!doctype html>") || mdbody.trim().len() < 300 => {
            all_issues.push(format!("Markdown mirror probe invalid ({md_home_url})"));
        }
        Ok(_) => {}
        Err(e) => all_issues.push(format!("Markdown mirror probe failed ({md_home_url}): {e}")),
    }

    let indexnow_key_url = format!("{clean}/{INDEXNOW_KEY_FILE}");
    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &indexnow_key_url]) {
        Ok(kbody) => all_issues.extend(audit_indexnow_key_body(&kbody, INDEXNOW_KEY)),
        Err(e) => all_issues.push(format!("IndexNow key probe failed ({indexnow_key_url}): {e}")),
    }

    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &root_url]) {
        Ok(html_body) => all_issues.extend(audit_root_html_clean(&html_body)),
        Err(e) => all_issues.push(format!("Root HTML body probe failed ({root_url}): {e}")),
    }

    let wasm_url = format!("{clean}{WASM_ASSET_PATH}");
    match curl_fetch(&["-sS", "-I", "-L", "--max-time", "10", &wasm_url]) {
        Ok(whdrs) => all_issues.extend(audit_wasm_headers(&whdrs)),
        Err(e) => all_issues.push(format!("WASM probe failed ({wasm_url}): {e}")),
    }

    for (asset_path, label) in [
        (FONT_PROBE_PATH, "/assets/fonts/*"),
        (BRAND_LOGO_LIGHT, "/assets/brand/*"),
        (HORIZON_PROBE_PATH, "/assets/horizons/*"),
    ] {
        let asset_url = format!("{clean}{asset_path}");
        match curl_fetch(&["-sS", "-I", "-L", "--max-time", "10", &asset_url]) {
            Ok(hdrs) => all_issues.extend(audit_immutable_asset_headers(&hdrs, label)),
            Err(e) => all_issues.push(format!("Static asset probe failed ({asset_url}): {e}")),
        }
    }

    if let Some(www_url) = derive_www_probe_url(clean) {
        match curl_fetch(&["-sS", "-I", "--max-time", "10", &www_url]) {
            Ok(whdrs) => all_issues.extend(audit_www_redirect_headers(&whdrs, clean)),
            Err(e) => all_issues.push(format!("www redirect probe failed ({www_url}): {e}")),
        }
    }

    let probe_404_url = format!("{clean}/__nhl_404_probe__");
    match curl_fetch(&["-sS", "-i", "--max-time", "10", &probe_404_url]) {
        Ok(raw_404) => all_issues.extend(audit_404_response(&raw_404)),
        Err(e) => all_issues.push(format!("404 probe failed ({probe_404_url}): {e}")),
    }

    let local_manifest = read_utf8(&root.join("MANIFEST.sha256"))?;
    let remote_manifest_url = format!("{clean}/MANIFEST.sha256");
    match curl_fetch(&["-sS", "-f", "-L", "--max-time", "10", &remote_manifest_url]) {
        Ok(remote_manifest) => {
            if remote_manifest.trim() != local_manifest.trim() {
                all_issues.push(format!(
                    "Remote {remote_manifest_url} does not match local MANIFEST.sha256"
                ));
            }
        }
        Err(_) => {
            all_issues.push(format!(
                "Remote {remote_manifest_url} returned non-200 (v9 build not yet deployed to {clean})"
            ));
        }
    }

    if !all_issues.is_empty() {
        let mut msg = format!(
            "Live cutover verification FAILED for {clean} ({} issue(s)):\n",
            all_issues.len()
        );
        for (idx, item) in all_issues.iter().enumerate() {
            msg.push_str(&format!("  {}. {item}\n", idx + 1));
        }
        return Err(SiteError::LiveVerify(msg));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        audit_404_response, audit_edge_headers, audit_immutable_asset_headers,
        audit_indexnow_key_body, audit_llms_full_txt, audit_llms_txt, audit_robots_txt,
        audit_root_html_clean, audit_wasm_headers, audit_www_redirect_headers,
    };

    #[test]
    fn catches_legacy_stealth_csp_noindex_and_robots_disallow() {
        let pre_cutover_cf = "\
HTTP/2 200 \r\n\
cache-control: no-store, max-age=0\r\n\
strict-transport-security: max-age=31536000; includeSubDomains\r\n\
x-robots-tag: noindex, nofollow, noarchive, nosnippet\r\n\
content-security-policy: default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; base-uri 'self'; form-action 'none'; frame-ancestors 'none'\r\n";

        let issues = audit_edge_headers(pre_cutover_cf);
        assert!(issues.iter().any(|s| s.contains("'wasm-unsafe-eval'")));
        assert!(issues.iter().any(|s| s.contains("'unsafe-inline'")));
        assert!(issues.iter().any(|s| s.contains("X-Robots-Tag")));
        assert!(issues.iter().any(|s| s.contains("nosniff")));

        let stealth_robots = "User-agent: *\nDisallow: /\n";
        let r_issues = audit_robots_txt(stealth_robots);
        assert!(r_issues.iter().any(|s| s.contains("Disallow: /")));
        assert!(r_issues.iter().any(|s| s.contains("Allow: /")));
    }

    #[test]
    fn catches_wrong_wasm_mime_type() {
        let bad_wasm = "HTTP/2 200 \r\ncontent-type: application/octet-stream\r\n";
        let issues = audit_wasm_headers(bad_wasm);
        assert!(issues.iter().any(|s| s.contains("application/wasm")));

        let good_wasm = "HTTP/2 200 \r\ncontent-type: application/wasm\r\n";
        assert!(audit_wasm_headers(good_wasm).is_empty());
    }

    #[test]
    fn validates_www_canonical_redirect_and_404_noindex() {
        let good_www = "HTTP/2 301 \r\nlocation: https://nohumanlab.com/\r\n";
        assert!(audit_www_redirect_headers(good_www, "https://nohumanlab.com").is_empty());

        let bad_www = "HTTP/2 200 \r\ncontent-type: text/html\r\n";
        assert!(!audit_www_redirect_headers(bad_www, "https://nohumanlab.com").is_empty());

        let good_404 = "HTTP/2 404 \r\ncontent-type: text/html\r\n\r\n<meta name=\"robots\" content=\"noindex, follow\"/>";
        assert!(audit_404_response(good_404).is_empty());

        let bad_404 = "HTTP/2 200 \r\ncontent-type: text/html\r\n\r\n<html>home</html>";
        assert_eq!(audit_404_response(bad_404).len(), 2);
    }

    #[test]
    fn accepts_compliant_sovereign_edge_robots_wasm_and_immutable_assets() {
        let target_hdrs = "\
HTTP/2 200 \r\n\
strict-transport-security: max-age=63072000; includeSubDomains; preload\r\n\
x-content-type-options: nosniff\r\n\
x-frame-options: DENY\r\n\
content-security-policy: default-src 'self'; connect-src 'self' data:; img-src 'self' data:; font-src 'self' data:; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'; base-uri 'self'; form-action 'none'; frame-ancestors 'none'\r\n";

        assert!(audit_edge_headers(target_hdrs).is_empty());
        assert!(audit_robots_txt("User-agent: *\nAllow: /\nSitemap: https://nohumanlab.com/sitemap.xml\n").is_empty());

        let immutable_hdrs = "HTTP/2 200 \r\ncache-control: public, max-age=31536000, immutable\r\n";
        assert!(audit_immutable_asset_headers(immutable_hdrs, "/assets/horizons/*").is_empty());

        let no_store_hdrs = "HTTP/2 200 \r\ncache-control: no-store, max-age=0\r\n";
        assert!(!audit_immutable_asset_headers(no_store_hdrs, "/assets/horizons/*").is_empty());

        assert!(audit_llms_txt("# NoHuman Lab\n- https://nohumanlab.com/llms-full.txt\n").is_empty());
        assert!(!audit_llms_txt("<!DOCTYPE html><html>404</html>").is_empty());

        let fake_html_large = format!("<html>{}</html>", "x".repeat(12_000));
        assert!(!audit_llms_full_txt(&fake_html_large).is_empty());
        let good_full = format!(
            "# NoHuman Lab\n- https://nohumanlab.com/llms-full.txt\nSOURCE: https://nohumanlab.com/ (en)\n{}",
            "verified ".repeat(1_500)
        );
        assert!(audit_llms_full_txt(&good_full).is_empty());

        assert!(audit_root_html_clean("<a href=\"mailto:hello@nohumanlab.com\">hello@nohumanlab.com</a>").is_empty());
        assert!(!audit_root_html_clean("<a href=\"/cdn-cgi/l/email-protection#abc\">[email protected]</a>").is_empty());
        assert!(!audit_root_html_clean("<html><body>no email link</body></html>").is_empty());

        let k = "f8e74a3e14fa8d690dca13177bf7b5d7";
        assert!(audit_indexnow_key_body(k, k).is_empty());
        assert!(!audit_indexnow_key_body(&format!("{k}\n"), k).is_empty());
        assert!(!audit_indexnow_key_body("<!DOCTYPE html><html>404</html>", k).is_empty());
        assert!(!audit_indexnow_key_body("00000000000000000000000000000000", k).is_empty());
    }
}
