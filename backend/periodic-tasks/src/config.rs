use std::num::{NonZeroI64, NonZeroU64};

use serde::Deserialize;

/// The `periodic_tasks` section of the `config.yml` file. The service running the tasks owns the
/// rest of the configuration, and hands this section over.
#[derive(Clone, Debug, Deserialize)]
pub struct PeriodicTasksConfig {
    /// Custom formula for bonus points calculation.
    /// Available variables: `seedtime`, `seeders` and `size`.
    pub bonus_points_formula: String,
    /// Interval for user class promotion/demotion checks, in seconds.
    pub user_class_changes_seconds: u64,
    /// Interval for seedtime and bonus points updates, in seconds.
    pub seedtime_and_bonus_points_update_seconds: u64,
    /// Interval for user torrent stats updates (seeding, leeching, snatched, seeding size),
    /// in seconds.
    pub user_torrent_stats_update_seconds: u64,
    /// Interval for checking and banning inactive users, in seconds.
    pub inactive_user_ban_seconds: u64,
    /// Interval for clearing expired user warnings, in seconds.
    pub expired_warnings_seconds: u64,
    /// Interval for aggregating artist peer stats from torrents, in seconds.
    pub artist_peer_stats_update_seconds: u64,
    /// Interval for evaluating user auto-badges, in seconds.
    pub user_badges_evaluation_seconds: u64,
    /// Interval for removing the resolved and stale announce errors, in seconds.
    pub announce_errors_cleanup_seconds: u64,
    /// Announce errors not seen again within this delay are considered stale and removed,
    /// in seconds. Must be longer than the tracker's announce interval.
    pub announce_errors_retention_seconds: u64,
    /// Interval for asking the providers (TMDB and the scraper plugins) for the ratings due, in
    /// seconds.
    pub public_ratings_fetch_seconds: u64,
    /// A rating is asked for again this long after the last attempt, whatever its outcome, in
    /// seconds. The scraper plugins decide themselves whether their rating needs a refresh.
    /// Non zero, or a rating would be due again as soon as it is asked for, and fetched endlessly.
    pub public_ratings_retry_seconds: NonZeroU64,
    /// Maximum amount of ratings asked for at each fetch. Non zero, or a fetch would never end.
    pub public_ratings_batch_size: NonZeroI64,
    /// Interval for removing the reseed requests of torrents that are healthy again, in seconds.
    #[serde(default = "default_reseed_request_cleanup_seconds")]
    pub reseed_request_cleanup_seconds: u64,
    /// Interval for creating, cancelling and confirming the hit and runs, in seconds.
    #[serde(default = "default_hit_and_runs_update_seconds")]
    pub hit_and_runs_update_seconds: u64,
    /// When `true`, skips legacy BitTorrent-only background jobs (seedtime/ratio/peers/H&R/announce).
    #[serde(default)]
    pub disable_legacy_bittorrent_tasks: bool,
}

fn default_reseed_request_cleanup_seconds() -> u64 {
    900
}

fn default_hit_and_runs_update_seconds() -> u64 {
    1800
}

/// Validates and converts a formula string to SQL expression using strict token allowlisting.
/// Allowed tokens: numeric literals, arithmetic operators (`+ - * / ( ) ,`), exact variable
/// names (`seedtime`, `seeders`, `size`), and pure scalar math functions.
pub fn formula_to_sql(formula: &str, seeders_expression: &str) -> Result<String, &'static str> {
    let mut out = String::with_capacity(formula.len().saturating_add(32));
    let mut chars = formula.chars().peekable();
    let mut emitted_token = false;

    while let Some(&ch) = chars.peek() {
        if ch.is_ascii_whitespace() {
            out.push(' ');
            chars.next();
        } else if matches!(ch, '+' | '-' | '*' | '/' | '(' | ')' | ',') {
            out.push(ch);
            chars.next();
        } else if ch.is_ascii_digit() || ch == '.' {
            let mut dot_seen = false;
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    out.push(d);
                    chars.next();
                } else if d == '.' && !dot_seen {
                    dot_seen = true;
                    out.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            emitted_token = true;
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let mut ident = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_ascii_alphanumeric() || c == '_' {
                    ident.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            match ident.as_str() {
                "seedtime" => out.push_str("ta.total_seed_time"),
                "seeders" => out.push_str(seeders_expression),
                "size" => out.push_str("t.size"),
                _ => match ident.to_ascii_uppercase().as_str() {
                    func @ ("LN" | "LOG" | "LOG10" | "SQRT" | "ABS" | "FLOOR" | "CEIL"
                    | "CEILING" | "ROUND" | "EXP" | "POWER" | "POW" | "GREATEST"
                    | "LEAST") => out.push_str(func),
                    _ => return Err("Formula contains unsupported identifier"),
                },
            }
            emitted_token = true;
        } else {
            return Err("Formula contains invalid characters");
        }
    }

    if !emitted_token {
        return Err("Formula is empty");
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_to_sql_allows_safe_tokens_and_rejects_functions() {
        assert_eq!(
            formula_to_sql("(size / (seeders + 1)) * (seedtime / 3600)", "t.seeders"),
            Ok("(t.size / (t.seeders + 1)) * (ta.total_seed_time / 3600)".to_owned())
        );
        assert_eq!(
            formula_to_sql("LN(seedtime * size / 1000000000) + seeders", "t.seeders"),
            Ok("LN(ta.total_seed_time * t.size / 1000000000) + t.seeders".to_owned())
        );
        assert_eq!(
            formula_to_sql("greatest(1, power(size, 0.5))", "t.seeders"),
            Ok("GREATEST(1, POWER(t.size, 0.5))".to_owned())
        );
        assert!(formula_to_sql("pg_sleep(5)", "t.seeders").is_err());
        assert!(formula_to_sql("1; DROP TABLE users", "t.seeders").is_err());
        assert!(formula_to_sql("size_bonus", "t.seeders").is_err());
    }
}
