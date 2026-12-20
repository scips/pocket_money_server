//! RFC 3339 UTC helpers (AGENTS.md §8).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};

use crate::shared::error::{AppError, Result};

/// Format an instant as RFC 3339 with a `Z` suffix.
#[must_use]
pub fn rfc3339(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Parse an RFC 3339 instant; the offset is converted to UTC.
///
/// # Errors
/// Returns [`AppError::Validation`] for a malformed timestamp.
pub fn parse_instant(raw: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|_| AppError::validation("timestamp must be RFC 3339"))
}

/// Parse a calendar date (`YYYY-MM-DD`, UTC).
///
/// # Errors
/// Returns [`AppError::Validation`] for a malformed date.
pub fn parse_date(raw: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| AppError::validation("date must be YYYY-MM-DD"))
}

/// Midnight UTC of a date, as an instant.
#[must_use]
pub fn start_of_day(date: NaiveDate) -> DateTime<Utc> {
    Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap_or_default())
}

/// Last second of a date in UTC, as an instant.
#[must_use]
pub fn end_of_day(date: NaiveDate) -> DateTime<Utc> {
    Utc.from_utc_datetime(&date.and_hms_opt(23, 59, 59).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use chrono::Datelike;

    use super::*;

    #[test]
    fn formats_with_z_suffix() {
        let at = Utc.with_ymd_and_hms(2026, 3, 4, 5, 6, 7).unwrap();
        assert_eq!(rfc3339(at), "2026-03-04T05:06:07Z");
    }

    #[test]
    fn parses_and_normalizes_offsets() {
        let parsed = parse_instant("2026-03-04T05:06:07+01:00").unwrap();
        assert_eq!(parsed, Utc.with_ymd_and_hms(2026, 3, 4, 4, 6, 7).unwrap());
        assert!(parse_instant("not-a-date").is_err());
    }

    #[test]
    fn parses_dates() {
        assert_eq!(parse_date("2026-02-28").unwrap().day(), 28);
        assert!(parse_date("2026-13-01").is_err());
    }
}
