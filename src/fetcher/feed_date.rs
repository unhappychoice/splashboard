//! Bridges feed-rs entry dates (jiff) into the chrono types the rest of the crate uses.
use chrono::{DateTime, Utc};
use feed_rs::model::Entry;
use jiff::ZonedDateTime;

/// The entry's `published` date, falling back to `updated`, as UTC.
pub(crate) fn entry_date(entry: &Entry) -> Option<DateTime<Utc>> {
    entry
        .published
        .as_ref()
        .or(entry.updated.as_ref())
        .and_then(to_utc)
}

fn to_utc(dt: &ZonedDateTime) -> Option<DateTime<Utc>> {
    let ts = dt.timestamp();
    DateTime::from_timestamp(ts.as_second(), ts.subsec_nanosecond() as u32)
}

/// Builds the jiff value feed-rs expects from a chrono UTC date, for test fixtures.
#[cfg(test)]
pub(crate) fn zoned(dt: DateTime<Utc>) -> ZonedDateTime {
    jiff::Timestamp::new(dt.timestamp(), dt.timestamp_subsec_nanos() as i32)
        .unwrap()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn entry_date_prefers_published_over_updated() {
        let published = Utc.with_ymd_and_hms(2026, 4, 26, 12, 0, 0).unwrap();
        let entry = Entry {
            published: Some(zoned(published)),
            updated: Some(zoned(Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap())),
            ..Default::default()
        };
        assert_eq!(entry_date(&entry), Some(published));
    }

    #[test]
    fn entry_date_falls_back_to_updated() {
        let updated = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let entry = Entry {
            updated: Some(zoned(updated)),
            ..Default::default()
        };
        assert_eq!(entry_date(&entry), Some(updated));
    }

    #[test]
    fn entry_date_is_none_without_dates() {
        assert_eq!(entry_date(&Entry::default()), None);
    }
}
