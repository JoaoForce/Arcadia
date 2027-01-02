use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};

use base64::Engine as _;
use parking_lot::Mutex;
use reqwest::redirect::Policy;
use serde::Serialize;

use super::ssrf::validate_outbound_url;

/// Result of calling an external integration health check or push endpoint.
#[derive(Debug, Clone, Serialize)]
pub struct IntegrationCheckResult {
    pub status: String,
    pub http_status: Option<u16>,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
struct CircuitState {
    consecutive_failures: u32,
    open_until: Option<Instant>,
}

/// Lightweight per-integration circuit breaker to isolate failing external services.
#[derive(Clone, Default)]
pub struct CircuitBreakerRegistry {
    states: Arc<Mutex<HashMap<i64, CircuitState>>>,
}

const FAILURE_THRESHOLD: u32 = 3;
const COOLDOWN: Duration = Duration::from_secs(60);

impl CircuitBreakerRegistry {
    pub fn is_open(&self, integration_id: i64) -> bool {
        let guard = self.states.lock();
        guard
            .get(&integration_id)
            .and_then(|s| s.open_until)
            .is_some_and(|until| until > Instant::now())
    }

    pub fn record_success(&self, integration_id: i64) {
        self.states.lock().remove(&integration_id);
    }

    pub fn record_failure(&self, integration_id: i64) {
        let mut guard = self.states.lock();
        let entry = guard.entry(integration_id).or_insert(CircuitState {
            consecutive_failures: 0,
            open_until: None,
        });
        entry.consecutive_failures = entry.consecutive_failures.saturating_add(1);
        if entry.consecutive_failures >= FAILURE_THRESHOLD {
            entry.open_until = Some(Instant::now() + COOLDOWN);
        }
    }
}

/// Prefix required for environment variable names referenced by `nzb_integrations.secret_env_key`.
/// Prevents reading arbitrary process secrets such as `ARCADIA_DATABASE__PASSWORD` or `JWT_SECRET`.
pub const INTEGRATION_SECRET_ENV_PREFIX: &str = "ARCADIA_NZB_INTEGRATION_";

/// Validates that a configured `secret_env_key` is strictly under [`INTEGRATION_SECRET_ENV_PREFIX`]
/// and contains only ASCII uppercase letters, digits, and underscores.
pub fn is_valid_secret_env_key(key: &str) -> bool {
    let Some(suffix) = key.strip_prefix(INTEGRATION_SECRET_ENV_PREFIX) else {
        return false;
    };
    !suffix.is_empty()
        && key.len() <= 128
        && suffix
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// Supported integration kinds (hard-excludes Telegram, Discord, and n8n).
pub fn is_supported_integration_kind(kind: &str) -> bool {
    matches!(
        kind,
        "sabnzbd" | "nzbget" | "infinidysk" | "ether" | "aiostreams" | "nuvio" | "webhook"
    )
}

pub struct HealthCheckTarget<'a> {
    pub integration_id: i64,
    pub kind: &'a str,
    pub base_url: &'a str,
    pub allow_private_lan: bool,
    pub timeout_seconds: u64,
    pub max_retries: u8,
    pub secret_env_key: Option<&'a str>,
}

pub struct PushNzbTarget<'a> {
    pub integration_id: i64,
    pub base_url: &'a str,
    pub allow_private_lan: bool,
    pub timeout_seconds: u64,
    pub secret_env_key: Option<&'a str>,
    pub filename: &'a str,
}

pub struct WebhookTarget<'a> {
    pub integration_id: i64,
    pub base_url: &'a str,
    pub allow_private_lan: bool,
    pub timeout_seconds: u64,
    pub secret_env_key: Option<&'a str>,
}

fn read_integration_secret(secret_env_key: Option<&str>) -> Option<String> {
    secret_env_key
        .filter(|k| is_valid_secret_env_key(k))
        .and_then(|k| std::env::var(k).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

pub fn build_ssrf_safe_client(
    timeout_seconds: u64,
    pinned_resolve: Option<(&str, &[SocketAddr])>,
) -> Result<reqwest::Client, reqwest::Error> {
    let mut builder = reqwest::Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(timeout_seconds.clamp(1, 120)))
        .connect_timeout(Duration::from_secs(5));
    if let Some((host, addrs)) = pinned_resolve {
        builder = builder.resolve_to_addrs(host, addrs);
    }
    builder.build()
}

fn append_subpath(url: &mut reqwest::Url, suffix: &str) {
    let base = url.path().trim_end_matches('/');
    let clean_suffix = suffix.trim_start_matches('/');
    if base.is_empty() {
        url.set_path(&format!("/{clean_suffix}"));
    } else if !base.ends_with(&format!("/{clean_suffix}")) {
        url.set_path(&format!("{base}/{clean_suffix}"));
    }
}

fn check_client_json_ok(kind: &str, body: &str) -> Result<(), String> {
    let val = serde_json::from_str::<serde_json::Value>(body)
        .map_err(|_| format!("upstream returned non-JSON response for {kind}"))?;
    if !val.is_object() {
        return Err(format!(
            "upstream returned unexpected JSON shape for {kind}"
        ));
    }
    if kind == "nzbget" {
        if let Some(err) = val.get("error").filter(|v| !v.is_null()) {
            return Err(format!("nzbget RPC error: {err}"));
        }
        let Some(result) = val.get("result").filter(|v| !v.is_null()) else {
            return Err("nzbget RPC response missing result".to_owned());
        };
        if result.as_bool() == Some(false) || result.as_f64().is_some_and(|n| n <= 0.0) {
            return Err(format!("nzbget RPC rejected request: result={result}"));
        }
    } else if matches!(kind, "sabnzbd" | "infinidysk") {
        if val.get("status") == Some(&serde_json::Value::Bool(false)) {
            let msg = val
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("status=false");
            return Err(format!("upstream rejected request: {msg}"));
        }
        if val.get("status").is_none() && val.get("version").is_none() {
            return Err("sabnzbd-compatible response missing status/version".to_owned());
        }
    }
    Ok(())
}

/// Performs an SSRF-guarded health check with DNS pinning, bounded retries, and exponential backoff.
///
/// - For `sabnzbd` / `infinidysk`: probes `/api?mode=version&output=json` (adding `apikey` if env var exists).
/// - For `ether` / `aiostreams` / `nuvio` / `webhook`: probes the configured base URL via HTTP GET.
pub async fn check_integration_health(
    target: &HealthCheckTarget<'_>,
    breaker: &CircuitBreakerRegistry,
) -> IntegrationCheckResult {
    if breaker.is_open(target.integration_id) {
        return IntegrationCheckResult {
            status: "circuit_open".to_owned(),
            http_status: None,
            duration_ms: 0,
            error: Some("circuit breaker is open after consecutive failures".to_owned()),
        };
    }

    let (mut url, pinned) =
        match validate_outbound_url(target.base_url, target.allow_private_lan).await {
            Ok(res) => res,
            Err(reason) => {
                breaker.record_failure(target.integration_id);
                let is_dns_err = reason.starts_with("DNS resolution failed");
                let status = if is_dns_err {
                    "dns_error"
                } else {
                    arcadia_common::metrics::record_nzb_security_rejection("ssrf");
                    "blocked_ssrf"
                };
                arcadia_common::metrics::record_nzb_integration_call(target.kind, status);
                return IntegrationCheckResult {
                    status: status.to_owned(),
                    http_status: None,
                    duration_ms: 0,
                    error: Some(reason),
                };
            }
        };

    if matches!(target.kind, "sabnzbd" | "infinidysk") {
        append_subpath(&mut url, "/api");
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("mode", "version");
        pairs.append_pair("output", "json");
        if let Some(secret) = read_integration_secret(target.secret_env_key) {
            pairs.append_pair("apikey", &secret);
        }
    }

    let pinned_ref = pinned.as_ref().map(|(h, a)| (h.as_str(), a.as_slice()));
    let client = match build_ssrf_safe_client(target.timeout_seconds, pinned_ref) {
        Ok(c) => c,
        Err(err) => {
            return IntegrationCheckResult {
                status: "error".to_owned(),
                http_status: None,
                duration_ms: 0,
                error: Some(format!("failed to build HTTP client: {err}")),
            };
        }
    };

    let start = Instant::now();
    let attempts = usize::from(target.max_retries.min(5)).saturating_add(1);
    let mut last_error: Option<String> = None;
    let mut last_status: Option<u16> = None;

    for attempt in 0..attempts {
        let send_fut = if target.kind == "nzbget" {
            let mut rpc_url = url.clone();
            append_subpath(&mut rpc_url, "/jsonrpc");
            let mut req = client.post(rpc_url).json(&serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "version",
                "params": []
            }));
            if let Some(secret) = read_integration_secret(target.secret_env_key)
                && let Some((user, pass)) = secret.split_once(':')
            {
                req = req.basic_auth(user, Some(pass));
            }
            req.send()
        } else {
            client.get(url.clone()).send()
        };
        match send_fut.await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                last_status = Some(code);
                if resp.status().is_success() {
                    if matches!(target.kind, "nzbget" | "sabnzbd" | "infinidysk") {
                        let body_text = resp.text().await.unwrap_or_default();
                        if let Err(json_err) = check_client_json_ok(target.kind, &body_text) {
                            last_error = Some(json_err);
                            break;
                        }
                    }
                    breaker.record_success(target.integration_id);
                    arcadia_common::metrics::record_nzb_integration_call(target.kind, "healthy");
                    return IntegrationCheckResult {
                        status: "healthy".to_owned(),
                        http_status: Some(code),
                        duration_ms: start.elapsed().as_millis() as u64,
                        error: None,
                    };
                }
                last_error = Some(format!("HTTP {code}"));
                // Do not retry 4xx client errors (except 429).
                if resp.status().is_client_error() && code != 429 {
                    break;
                }
            }
            Err(err) => {
                // Never leak query string secrets in reqwest error text.
                last_error = Some(err.without_url().to_string());
            }
        }
        if attempt + 1 < attempts {
            let backoff_ms = 200u64.saturating_mul(1u64 << attempt.min(4));
            tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
        }
    }

    breaker.record_failure(target.integration_id);
    arcadia_common::metrics::record_nzb_integration_call(target.kind, "unhealthy");
    IntegrationCheckResult {
        status: "unhealthy".to_owned(),
        http_status: last_status,
        duration_ms: start.elapsed().as_millis() as u64,
        error: last_error,
    }
}

/// Sends an `.nzb` payload to a SABnzbd-compatible client (SABnzbd or InfiniDysk) with DNS pinning.
pub async fn push_nzb_to_sabnzbd(
    target: &PushNzbTarget<'_>,
    nzb_xml: Vec<u8>,
    breaker: &CircuitBreakerRegistry,
) -> Result<String, String> {
    if breaker.is_open(target.integration_id) {
        return Err("circuit breaker is open after consecutive failures".to_owned());
    }
    let (mut url, pinned) = validate_outbound_url(target.base_url, target.allow_private_lan)
        .await
        .inspect_err(|reason| {
            breaker.record_failure(target.integration_id);
            if !reason.starts_with("DNS resolution failed") {
                arcadia_common::metrics::record_nzb_security_rejection("ssrf");
            }
            arcadia_common::metrics::record_nzb_integration_call("sabnzbd", "error");
        })?;
    append_subpath(&mut url, "/api");
    let api_key = read_integration_secret(target.secret_env_key);

    let pinned_ref = pinned.as_ref().map(|(h, a)| (h.as_str(), a.as_slice()));
    let client = build_ssrf_safe_client(target.timeout_seconds, pinned_ref)
        .map_err(|e| format!("client error: {e}"))?;

    let part = reqwest::multipart::Part::bytes(nzb_xml)
        .file_name(target.filename.to_owned())
        .mime_str("application/x-nzb")
        .map_err(|e| format!("mime error: {e}"))?;
    let mut form = reqwest::multipart::Form::new()
        .text("mode", "addfile")
        .text("output", "json")
        .part("name", part);
    if let Some(key) = api_key {
        form = form.text("apikey", key);
    }

    let resp = client
        .post(url)
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("request failed: {}", e.without_url()))
        .inspect_err(|_| {
            breaker.record_failure(target.integration_id);
            arcadia_common::metrics::record_nzb_integration_call("sabnzbd", "error");
        })?;
    if !resp.status().is_success() {
        breaker.record_failure(target.integration_id);
        arcadia_common::metrics::record_nzb_integration_call("sabnzbd", "http_error");
        return Err(format!("upstream returned HTTP {}", resp.status().as_u16()));
    }
    let body_text = resp
        .text()
        .await
        .map_err(|e| format!("failed to read response: {}", e.without_url()))?;
    check_client_json_ok("sabnzbd", &body_text)
        .inspect_err(|_| breaker.record_failure(target.integration_id))?;
    breaker.record_success(target.integration_id);
    arcadia_common::metrics::record_nzb_integration_call("sabnzbd", "ok");
    Ok(body_text)
}

/// Sends an `.nzb` payload to an NZBGet instance via JSON-RPC `append` with DNS pinning.
pub async fn push_nzb_to_nzbget(
    target: &PushNzbTarget<'_>,
    nzb_xml: Vec<u8>,
    breaker: &CircuitBreakerRegistry,
) -> Result<String, String> {
    if breaker.is_open(target.integration_id) {
        return Err("circuit breaker is open after consecutive failures".to_owned());
    }
    let (mut url, pinned) = validate_outbound_url(target.base_url, target.allow_private_lan)
        .await
        .inspect_err(|reason| {
            breaker.record_failure(target.integration_id);
            if !reason.starts_with("DNS resolution failed") {
                arcadia_common::metrics::record_nzb_security_rejection("ssrf");
            }
        })?;
    append_subpath(&mut url, "/jsonrpc");

    let pinned_ref = pinned.as_ref().map(|(h, a)| (h.as_str(), a.as_slice()));
    let client = build_ssrf_safe_client(target.timeout_seconds, pinned_ref)
        .map_err(|e| format!("client error: {e}"))?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&nzb_xml);
    let mut req = client.post(url).json(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "append",
        "params": [target.filename, b64, "", 0, false, false, "", 0, "SCORE"]
    }));
    if let Some(secret) = read_integration_secret(target.secret_env_key)
        && let Some((user, pass)) = secret.split_once(':')
    {
        req = req.basic_auth(user, Some(pass));
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("request failed: {}", e.without_url()))
        .inspect_err(|_| {
            breaker.record_failure(target.integration_id);
            arcadia_common::metrics::record_nzb_integration_call("nzbget", "error");
        })?;
    if !resp.status().is_success() {
        breaker.record_failure(target.integration_id);
        arcadia_common::metrics::record_nzb_integration_call("nzbget", "http_error");
        return Err(format!("upstream returned HTTP {}", resp.status().as_u16()));
    }
    let body_text = resp
        .text()
        .await
        .map_err(|e| format!("failed to read response: {}", e.without_url()))?;
    check_client_json_ok("nzbget", &body_text)
        .inspect_err(|_| breaker.record_failure(target.integration_id))?;
    breaker.record_success(target.integration_id);
    arcadia_common::metrics::record_nzb_integration_call("nzbget", "ok");
    Ok(body_text)
}

/// Sends a generic JSON webhook event with SSRF protection, DNS pinning, and optional secret header.
pub async fn send_webhook_event(
    target: &WebhookTarget<'_>,
    payload: &serde_json::Value,
    breaker: &CircuitBreakerRegistry,
) -> Result<u16, String> {
    if breaker.is_open(target.integration_id) {
        return Err("circuit breaker is open after consecutive failures".to_owned());
    }
    let (url, pinned) = validate_outbound_url(target.base_url, target.allow_private_lan)
        .await
        .inspect_err(|reason| {
            breaker.record_failure(target.integration_id);
            if !reason.starts_with("DNS resolution failed") {
                arcadia_common::metrics::record_nzb_security_rejection("ssrf");
            }
        })?;
    let pinned_ref = pinned.as_ref().map(|(h, a)| (h.as_str(), a.as_slice()));
    let client = build_ssrf_safe_client(target.timeout_seconds, pinned_ref)
        .map_err(|e| format!("client error: {e}"))?;
    let mut req = client.post(url).json(payload);
    if let Some(secret) = read_integration_secret(target.secret_env_key) {
        req = req.header("X-Arcadia-Webhook-Secret", secret);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("request failed: {}", e.without_url()))
        .inspect_err(|_| {
            breaker.record_failure(target.integration_id);
            arcadia_common::metrics::record_nzb_integration_call("webhook", "error");
        })?;
    let code = resp.status().as_u16();
    if !resp.status().is_success() {
        breaker.record_failure(target.integration_id);
        arcadia_common::metrics::record_nzb_integration_call("webhook", "http_error");
        return Err(format!("webhook returned HTTP {code}"));
    }
    breaker.record_success(target.integration_id);
    arcadia_common::metrics::record_nzb_integration_call("webhook", "ok");
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circuit_breaker_opens_after_three_failures_and_resets() {
        let registry = CircuitBreakerRegistry::default();
        assert!(!registry.is_open(42));
        registry.record_failure(42);
        registry.record_failure(42);
        assert!(!registry.is_open(42));
        registry.record_failure(42);
        assert!(registry.is_open(42));
        registry.record_success(42);
        assert!(!registry.is_open(42));
    }

    #[test]
    fn rejects_excluded_integration_kinds() {
        assert!(is_supported_integration_kind("sabnzbd"));
        assert!(is_supported_integration_kind("nzbget"));
        assert!(is_supported_integration_kind("infinidysk"));
        assert!(is_supported_integration_kind("ether"));
        assert!(is_supported_integration_kind("aiostreams"));
        assert!(is_supported_integration_kind("nuvio"));
        assert!(is_supported_integration_kind("webhook"));
        assert!(!is_supported_integration_kind("telegram"));
        assert!(!is_supported_integration_kind("discord"));
        assert!(!is_supported_integration_kind("n8n"));
    }

    #[test]
    fn validates_integration_secret_env_key_prefix() {
        assert!(is_valid_secret_env_key(
            "ARCADIA_NZB_INTEGRATION_INFINIDYSK"
        ));
        assert!(is_valid_secret_env_key("ARCADIA_NZB_INTEGRATION_SAB_1"));
        assert!(!is_valid_secret_env_key("ARCADIA_NZB_INTEGRATION_"));
        assert!(!is_valid_secret_env_key("ARCADIA_DATABASE__PASSWORD"));
        assert!(!is_valid_secret_env_key("ARCADIA_API__JWT_SECRET"));
        assert!(!is_valid_secret_env_key("ARCADIA_NZB_INTEGRATION_lower"));
        assert!(!is_valid_secret_env_key("ARCADIA_NZB_INTEGRATION_BAD-KEY"));
    }

    #[test]
    fn validates_client_json_responses_and_rejects_failures() {
        assert!(check_client_json_ok("sabnzbd", r#"{"status":true,"nzo_ids":["1"]}"#).is_ok());
        assert!(check_client_json_ok("infinidysk", r#"{"version":"4.3.0"}"#).is_ok());
        assert!(check_client_json_ok("nzbget", r#"{"version":"1.1","result":"21.1"}"#).is_ok());
        assert!(check_client_json_ok("nzbget", r#"{"version":"1.1","result":42}"#).is_ok());

        assert!(check_client_json_ok("sabnzbd", "<html>login</html>").is_err());
        assert!(check_client_json_ok("sabnzbd", "[]").is_err());
        assert!(check_client_json_ok("sabnzbd", r#"{"status":false,"error":"bad key"}"#).is_err());
        assert!(check_client_json_ok("sabnzbd", r#"{"ok":true}"#).is_err());
        assert!(check_client_json_ok("nzbget", r#"{"error":{"message":"denied"}}"#).is_err());
        assert!(check_client_json_ok("nzbget", r#"{"result":null}"#).is_err());
        assert!(check_client_json_ok("nzbget", r#"{"result":0}"#).is_err());
        assert!(check_client_json_ok("nzbget", r#"{"result":-1}"#).is_err());
        assert!(check_client_json_ok("nzbget", r#"{"result":false}"#).is_err());
    }

    #[test]
    fn appends_subpath_without_wiping_proxy_prefix() {
        let Ok(mut u) = reqwest::Url::parse("https://homelab.example/sabnzbd") else {
            panic!("valid url");
        };
        append_subpath(&mut u, "/api");
        assert_eq!(u.path(), "/sabnzbd/api");
        append_subpath(&mut u, "/api");
        assert_eq!(u.path(), "/sabnzbd/api");

        let Ok(mut u2) = reqwest::Url::parse("https://homelab.example/") else {
            panic!("valid url");
        };
        append_subpath(&mut u2, "/jsonrpc");
        assert_eq!(u2.path(), "/jsonrpc");
    }
}
