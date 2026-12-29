use opentelemetry::KeyValue;
use opentelemetry::metrics::Counter;
use std::sync::OnceLock;

static INSTRUMENTS: OnceLock<Instruments> = OnceLock::new();

#[derive(Debug)]
pub struct Instruments {
    pub errors: Counter<u64>,
    pub nzb_uploads: Counter<u64>,
    pub nzb_downloads: Counter<u64>,
    pub nzb_searches: Counter<u64>,
    pub nzb_security_rejections: Counter<u64>,
    pub nzb_integration_calls: Counter<u64>,
}

pub fn register(service_name: &str) {
    let scope = opentelemetry::InstrumentationScope::builder(service_name.to_string()).build();
    let meter = opentelemetry::global::meter_with_scope(scope);

    let instruments = Instruments {
        errors: meter
            .u64_counter("http.errors")
            .with_description("Total number of HTTP error responses")
            .build(),
        nzb_uploads: meter
            .u64_counter("nzb.uploads")
            .with_description("Total NZB uploads indexed or rejected")
            .build(),
        nzb_downloads: meter
            .u64_counter("nzb.downloads")
            .with_description("Total NZB downloads served")
            .build(),
        nzb_searches: meter
            .u64_counter("nzb.searches")
            .with_description("Total NZB searches executed")
            .build(),
        nzb_security_rejections: meter
            .u64_counter("nzb.security_rejections")
            .with_description("Total NZB/Newznab security or quota rejections")
            .build(),
        nzb_integration_calls: meter
            .u64_counter("nzb.integration_calls")
            .with_description("Total outbound NZB integration calls")
            .build(),
    };

    let _ = INSTRUMENTS.set(instruments);
}

pub fn record_error(error_variant: &str, status_code: u16) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments.errors.add(
            1,
            &[
                KeyValue::new("error", error_variant.to_string()),
                KeyValue::new("status_code", i64::from(status_code)),
            ],
        );
    }
}

pub fn record_nzb_upload(result: &'static str) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments
            .nzb_uploads
            .add(1, &[KeyValue::new("result", result)]);
    }
}

pub fn record_nzb_download(source: &'static str) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments
            .nzb_downloads
            .add(1, &[KeyValue::new("source", source)]);
    }
}

pub fn record_nzb_search(interface: &'static str) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments
            .nzb_searches
            .add(1, &[KeyValue::new("interface", interface)]);
    }
}

pub fn record_nzb_security_rejection(reason: &'static str) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments
            .nzb_security_rejections
            .add(1, &[KeyValue::new("reason", reason)]);
    }
}

pub fn record_nzb_integration_call(kind: &str, result: &'static str) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments.nzb_integration_calls.add(
            1,
            &[
                KeyValue::new("kind", kind.to_owned()),
                KeyValue::new("result", result),
            ],
        );
    }
}
