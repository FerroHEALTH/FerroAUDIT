// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The `Retry-After` field of an HTTP answer (RFC 9110 §10.2.3): how long
//! the server asks a client to wait before its next request, as a number of
//! seconds or as an HTTP-date (RFC 9110 §5.6.7).
//!
//! A field that is absent, that is neither form, or whose wait is not in the
//! future names no wait, and the client's own backoff applies. The FHIR
//! Feed's forwarder reads its repository's answers through [`delay`], and a
//! product's own HTTP client reads its answers through the same function.
//!
//! ```
//! use std::time::Duration;
//!
//! use http::header::RETRY_AFTER;
//! use http::{HeaderMap, HeaderValue};
//! use ihe_atna::retry_after::delay;
//! use jiff::Timestamp;
//!
//! let now: Timestamp = "2026-12-01T12:00:00Z".parse()?;
//! let mut headers = HeaderMap::new();
//!
//! headers.insert(RETRY_AFTER, HeaderValue::from_static("120"));
//! assert_eq!(Some(Duration::from_secs(120)), delay(&headers, now));
//!
//! headers.insert(RETRY_AFTER, HeaderValue::from_static("Tue, 01 Dec 2026 12:01:30 GMT"));
//! assert_eq!(Some(Duration::from_secs(90)), delay(&headers, now));
//!
//! headers.insert(RETRY_AFTER, HeaderValue::from_static("soon"));
//! assert_eq!(None, delay(&headers, now));
//! # Ok::<(), jiff::Error>(())
//! ```

use std::time::Duration;

use http::HeaderMap;
use http::header::RETRY_AFTER;
use jiff::Timestamp;
use jiff::fmt::rfc2822::DateTimeParser;
use jiff::fmt::strtime;
use jiff::tz::{Offset, TimeZone};

/// The obsolete RFC 850 form of an HTTP-date, `Sunday, 06-Nov-94 08:49:37
/// GMT` (RFC 9110 §5.6.7).
const RFC_850: &str = "%A, %d-%b-%y %H:%M:%S GMT";
/// The ANSI C `asctime()` form of an HTTP-date, `Sun Nov  6 08:49:37 1994`
/// (RFC 9110 §5.6.7).
const ASCTIME: &str = "%a %b %e %H:%M:%S %Y";

/// The wait the `Retry-After` field of `headers` names, counted from `now`.
///
/// The field is `delay-seconds` or an HTTP-date in any of the three forms a
/// recipient must accept, IMF-fixdate, RFC 850 and asctime (RFC 9110
/// §10.2.3, §5.6.7); a two-digit RFC 850 year more than 50 years after
/// `now` is the most recent past year with the same last two digits. A
/// `delay-seconds` past `u64` is [`u64::MAX`] seconds, which a caller holds
/// to its own bound.
///
/// Returns `None` when the field is absent, is neither form, or names no
/// wait past `now`. Pass the instant the answer arrived as `now`, so a date
/// is read against the clock that received it. Never panics.
#[must_use]
pub fn delay(headers: &HeaderMap, now: Timestamp) -> Option<Duration> {
    // NOTE: RFC 9110 §10.2.3 has a client wait as the field asks; a field it cannot read asks
    // nothing, so the client's own backoff applies and no request waits on a broken value.
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    let wait = if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
        // NOTE: delay-seconds is 1*DIGIT (RFC 9110 §10.2.3); a number past u64 is a wait past
        // any bound the client holds it to.
        Duration::from_secs(value.parse().unwrap_or(u64::MAX))
    } else {
        Duration::try_from(http_date(value, now)?.duration_since(now)).ok()?
    };
    Some(wait).filter(|wait| !wait.is_zero())
}

/// The instant the HTTP-date `value` names, in any of the three forms a
/// recipient must accept (RFC 9110 §5.6.7), or `None` for a value that is
/// none of them.
fn http_date(value: &str, now: Timestamp) -> Option<Timestamp> {
    if let Ok(date) = DateTimeParser::new().parse_timestamp(value) {
        return Some(date);
    }
    if let Ok(mut broken) = strtime::parse(RFC_850, value) {
        let year = rfc_850_year(broken.year()?, now)?;
        broken.set_year(Some(year)).ok()?;
        // The weekday fits the year as parsed, which the RFC rule may have moved.
        broken.set_weekday(None);
        return Offset::UTC.to_timestamp(broken.to_datetime().ok()?).ok();
    }
    let broken = strtime::parse(ASCTIME, value).ok()?;
    Offset::UTC.to_timestamp(broken.to_datetime().ok()?).ok()
}

/// The year of the two-digit year `parsed` an RFC 850 date names, read
/// from `now`: a year more than 50 years in the future is the most recent
/// past year with the same last two digits (RFC 9110 §5.6.7).
fn rfc_850_year(parsed: i16, now: Timestamp) -> Option<i16> {
    let this = now.to_zoned_datetime(TimeZone::UTC).year();
    let year = this
        .checked_sub(this.rem_euclid(100))?
        .checked_add(parsed.rem_euclid(100))?;
    if year > this.checked_add(50)? {
        year.checked_sub(100)
    } else {
        Some(year)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use http::header::RETRY_AFTER;
    use http::{HeaderMap, HeaderValue};
    use jiff::Timestamp;

    use super::delay;

    /// 2026-12-01T12:00:00Z.
    fn now() -> Timestamp {
        "2026-12-01T12:00:00Z".parse().expect("a timestamp")
    }

    fn asked(value: &str) -> Option<Duration> {
        let mut headers = HeaderMap::new();
        headers.insert(RETRY_AFTER, HeaderValue::from_str(value).expect("a value"));
        delay(&headers, now())
    }

    #[test]
    fn delay_seconds_is_the_wait() {
        assert_eq!(Some(Duration::from_secs(120)), asked("120"));
        assert_eq!(Some(Duration::from_secs(1)), asked(" 1 "));
    }

    #[test]
    fn a_delay_past_u64_is_the_longest_wait() {
        assert_eq!(
            Some(Duration::from_secs(u64::MAX)),
            asked("99999999999999999999999")
        );
    }

    #[test]
    fn an_imf_fixdate_is_the_wait_until_it() {
        assert_eq!(
            Some(Duration::from_secs(90)),
            asked("Tue, 01 Dec 2026 12:01:30 GMT")
        );
    }

    #[test]
    fn an_rfc_850_date_is_the_wait_until_it() {
        assert_eq!(
            Some(Duration::from_secs(90)),
            asked("Tuesday, 01-Dec-26 12:01:30 GMT")
        );
    }

    #[test]
    fn an_asctime_date_is_the_wait_until_it() {
        assert_eq!(
            Some(Duration::from_secs(90)),
            asked("Tue Dec  1 12:01:30 2026")
        );
    }

    /// RFC 9110 §5.6.7: a two-digit year more than 50 years ahead is the
    /// most recent past year with the same last two digits.
    #[test]
    fn an_rfc_850_year_more_than_50_years_ahead_is_in_the_past() {
        assert_eq!(None, asked("Sunday, 06-Nov-94 08:49:37 GMT"), "1994");
        assert_eq!(
            Some(Duration::from_hours((20 * 365 + 5) * 24)),
            asked("Thursday, 01-Dec-46 12:00:00 GMT"),
            "2046, twenty years and five leap days ahead"
        );
    }

    #[test]
    fn a_date_not_in_the_future_names_no_wait() {
        assert_eq!(None, asked("Tue, 01 Dec 2026 12:00:00 GMT"));
        assert_eq!(None, asked("Sun, 06 Nov 1994 08:49:37 GMT"));
        assert_eq!(None, asked("0"));
    }

    #[test]
    fn a_value_of_neither_form_names_no_wait() {
        for value in ["", "soon", "-5", "1.5", "12 s", "Tue, 01 Dec 2026"] {
            assert_eq!(None, asked(value), "{value:?}");
        }
        assert_eq!(None, delay(&HeaderMap::new(), now()), "no field");
    }
}
