use reqwest::Url;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// Checks whether an IP address is safe for outbound requests.
///
/// Link-local (including cloud metadata `169.254.169.254`), loopback, unspecified,
/// multicast, and CGNAT are always blocked. RFC1918 / IPv6 ULA private ranges are
/// blocked unless the admin explicitly enabled `allow_private_lan` for homelab services.
pub fn is_ip_allowed(ip: IpAddr, allow_private_lan: bool) -> bool {
    let canonical = ip.to_canonical();
    match canonical {
        IpAddr::V4(v4) => is_ipv4_allowed(v4, allow_private_lan),
        IpAddr::V6(v6) => is_ipv6_allowed(v6, allow_private_lan),
    }
}

fn is_ipv4_allowed(ip: Ipv4Addr, allow_private_lan: bool) -> bool {
    if ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
    {
        return false;
    }
    let octets = ip.octets();
    // 0.0.0.0/8, 100.64.0.0/10 CGNAT, 192.0.0.0/24 IETF protocol, 198.18.0.0/15 benchmark, 240.0.0.0/4 reserved
    if octets[0] == 0
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
        || (octets[0] == 198 && (18..=19).contains(&octets[1]))
        || octets[0] >= 240
    {
        return false;
    }
    if ip.is_private() {
        return allow_private_lan;
    }
    true
}

fn is_ipv6_allowed(ip: Ipv6Addr, allow_private_lan: bool) -> bool {
    if ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() {
        return false;
    }
    let segs = ip.segments();
    let seg0 = segs[0];
    // fe80::/10 link-local, 2001:db8::/32 docs, 2001::/32 Teredo, 64:ff9b::/96 NAT64, 64:ff9b:1::/48 local NAT64, 2002::/16 6to4, ::/96 deprecated v4-compat
    if (seg0 & 0xffc0) == 0xfe80
        || (seg0 == 0x2001 && (segs[1] == 0x0db8 || segs[1] == 0))
        || (seg0 == 0x0064
            && segs[1] == 0xff9b
            && (segs[2] == 1 || segs[2..6].iter().all(|&s| s == 0)))
        || seg0 == 0x2002
        || segs[..6].iter().all(|&s| s == 0)
    {
        return false;
    }
    // fc00::/7 Unique Local Address (private LAN)
    if (seg0 & 0xfe00) == 0xfc00 {
        return allow_private_lan;
    }
    true
}

/// Validates an outbound integration URL (scheme, credentials, literal IP, and DNS resolution).
///
/// Returns `(url, pinned_resolve)` where `pinned_resolve` is `Some((host, socket_addrs))` for
/// domain targets so callers can pin reqwest to all validated IPs (defending against DNS rebinding
/// while preserving dual-stack IPv6/IPv4 fallback).
/// Always pair outbound requests with `reqwest::redirect::Policy::none()`.
pub async fn validate_outbound_url(
    raw_url: &str,
    allow_private_lan: bool,
) -> Result<(Url, Option<(String, Vec<SocketAddr>)>), String> {
    let url = Url::parse(raw_url.trim()).map_err(|e| format!("invalid URL: {e}"))?;
    match url.scheme() {
        "http" | "https" => {}
        other => return Err(format!("unsupported URL scheme '{other}'")),
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("embedded URL credentials are forbidden".to_owned());
    }
    let host = url
        .host_str()
        .ok_or_else(|| "URL is missing a host".to_owned())?;
    let host_lower = host.to_ascii_lowercase();
    if host_lower == "localhost" || host_lower.ends_with(".localhost") {
        return Err("localhost targets are forbidden".to_owned());
    }
    if host_lower == "metadata.google.internal" {
        return Err("cloud metadata endpoints are forbidden".to_owned());
    }

    let trimmed_host = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(literal_ip) = trimmed_host.parse::<IpAddr>() {
        if !is_ip_allowed(literal_ip, allow_private_lan) {
            return Err(format!("target IP {literal_ip} is blocked by SSRF policy"));
        }
        return Ok((url, None));
    }

    let port = url.port_or_known_default().unwrap_or(80);
    let addrs = tokio::net::lookup_host((trimmed_host, port))
        .await
        .map_err(|e| format!("DNS resolution failed for '{trimmed_host}': {e}"))?;

    let mut allowed_addrs = Vec::new();
    for addr in addrs {
        if !is_ip_allowed(addr.ip(), allow_private_lan) {
            return Err(format!(
                "host '{trimmed_host}' resolves to blocked IP {}",
                addr.ip()
            ));
        }
        allowed_addrs.push(addr);
    }

    if allowed_addrs.is_empty() {
        return Err(format!("host '{trimmed_host}' did not resolve to any IP"));
    }
    // Prefer IPv4 before IPv6 so IPv4-only homelab services connect on the first try.
    allowed_addrs.sort_by_key(|addr| addr.is_ipv6());
    let pinned_host = trimmed_host.to_owned();

    Ok((url, Some((pinned_host, allowed_addrs))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn blocks_loopback_metadata_and_bad_schemes() {
        assert!(
            validate_outbound_url("http://127.0.0.1:8080/api", false)
                .await
                .is_err()
        );
        assert!(
            validate_outbound_url("http://127.0.0.1:8080/api", true)
                .await
                .is_err()
        );
        assert!(
            validate_outbound_url("http://169.254.169.254/latest/meta-data/", true)
                .await
                .is_err()
        );
        assert!(
            validate_outbound_url("file:///etc/passwd", false)
                .await
                .is_err()
        );
        assert!(
            validate_outbound_url("http://user:pass@10.0.0.5/api", true)
                .await
                .is_err()
        );
        assert!(
            validate_outbound_url("http://localhost:9000", true)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn allows_rfc1918_only_when_opted_in() {
        assert!(
            validate_outbound_url("http://10.0.0.5:8080/api", false)
                .await
                .is_err()
        );
        assert!(
            validate_outbound_url("http://10.0.0.5:8080/api", true)
                .await
                .is_ok()
        );
        assert!(matches!(
            "93.184.216.34".parse::<IpAddr>(),
            Ok(ip) if is_ip_allowed(ip, false)
        ));
        assert!(matches!(
            "::1".parse::<IpAddr>(),
            Ok(ip) if !is_ip_allowed(ip, true)
        ));
        assert!(matches!(
            "fe80::1".parse::<IpAddr>(),
            Ok(ip) if !is_ip_allowed(ip, true)
        ));
        for blocked in [
            "192.0.0.1",
            "198.18.0.1",
            "240.0.0.1",
            "2001:db8::1",
            "2001::1",
            "64:ff9b::1.2.3.4",
            "64:ff9b:1::1",
            "2002:c000:0201::1",
            "::192.0.2.1",
        ] {
            let Ok(ip) = blocked.parse::<IpAddr>() else {
                panic!("valid ip literal: {blocked}");
            };
            assert!(!is_ip_allowed(ip, true), "expected {blocked} to be blocked");
            assert!(
                !is_ip_allowed(ip, false),
                "expected {blocked} to be blocked"
            );
        }
    }
}
