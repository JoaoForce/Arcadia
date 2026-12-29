use actix_web::{
    Error, HttpMessage,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
};
use tracing::Span;
use tracing_actix_web::{DefaultRootSpanBuilder, RequestId, RootSpanBuilder};

/// Tracing span builder that omits `http.target` when the query string carries secrets
/// (such as Newznab `apikey`), keeping `http.route` for observability without leaking credentials.
pub struct RedactingRootSpanBuilder;

impl RootSpanBuilder for RedactingRootSpanBuilder {
    fn on_request_start(request: &ServiceRequest) -> Span {
        let connection_info = request.connection_info();
        let http_route = request.match_pattern().unwrap_or_else(|| "default".into());
        let decoded_query =
            url::form_urlencoded::parse(request.query_string().as_bytes()).any(|(k, _)| {
                let lower = k.to_ascii_lowercase();
                lower == "apikey" || lower == "api_key"
            });
        let raw_lower = request.query_string().to_ascii_lowercase();
        let is_newznab = request.path().eq_ignore_ascii_case("/api/newznab");
        let query_has_secret = decoded_query
            || raw_lower.contains("apikey")
            || raw_lower.contains("api_key")
            || (is_newznab && !raw_lower.is_empty());
        let target = if query_has_secret {
            format!("{}?<redacted>", request.path())
        } else {
            request.uri().to_string()
        };

        tracing::info_span!(
            "HTTP request",
            http.method = %request.method(),
            http.route = %http_route,
            http.target = %target,
            http.flavor = ?request.version(),
            http.scheme = %connection_info.scheme(),
            http.host = %connection_info.host(),
            http.client_ip = %connection_info.realip_remote_addr().unwrap_or(""),
            http.user_agent = %request
                .headers()
                .get("User-Agent")
                .and_then(|h| h.to_str().ok())
                .unwrap_or(""),
            http.status_code = tracing::field::Empty,
            otel.name = %format!("{} {}", request.method(), http_route),
            otel.kind = "server",
            otel.status_code = tracing::field::Empty,
            request_id = %request.extensions().get::<RequestId>().copied().map(|id| id.to_string()).unwrap_or_default(),
            exception.message = tracing::field::Empty,
            exception.details = tracing::field::Empty,
        )
    }

    fn on_request_end<B: MessageBody>(span: Span, outcome: &Result<ServiceResponse<B>, Error>) {
        DefaultRootSpanBuilder::on_request_end(span, outcome);
    }
}
