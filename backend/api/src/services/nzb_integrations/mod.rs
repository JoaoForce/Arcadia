pub mod adapter;
pub mod ssrf;

pub use adapter::{
    CircuitBreakerRegistry, HealthCheckTarget, INTEGRATION_SECRET_ENV_PREFIX,
    IntegrationCheckResult, PushNzbTarget, WebhookTarget, build_ssrf_safe_client,
    check_integration_health, is_supported_integration_kind, is_valid_secret_env_key,
    push_nzb_to_nzbget, push_nzb_to_sabnzbd, send_webhook_event,
};
pub use ssrf::{is_ip_allowed, validate_outbound_url};
