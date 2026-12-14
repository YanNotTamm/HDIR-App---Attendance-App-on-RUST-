use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use std::collections::HashSet;

pub fn parse_timezone(tz_str: &str) -> Tz {
    tz_str.parse::<Tz>().unwrap_or(chrono_tz::Asia::Jakarta)
}

pub fn local_date_for(utc_ts: DateTime<Utc>, tz_str: &str) -> String {
    let tz = parse_timezone(tz_str);
    utc_ts.with_timezone(&tz).format("%Y-%m-%d").to_string()
}

pub fn compute_late_minutes(
    utc_ts: DateTime<Utc>,
    shift_start: &str,
    grace_minutes: i64,
    tz_str: &str,
) -> i64 {
    let tz = parse_timezone(tz_str);
    let local_dt = utc_ts.with_timezone(&tz);
    let Ok(start_t) = NaiveTime::parse_from_str(shift_start, "%H:%M") else {
        return 0;
    };
    let actual_secs = local_dt.time().signed_duration_since(start_t).num_minutes();
    if actual_secs > grace_minutes {
        actual_secs
    } else {
        0
    }
}

pub fn compute_early_leave_minutes(
    utc_ts: DateTime<Utc>,
    shift_end: &str,
    tz_str: &str,
) -> i64 {
    let tz = parse_timezone(tz_str);
    let local_dt = utc_ts.with_timezone(&tz);
    let Ok(end_t) = NaiveTime::parse_from_str(shift_end, "%H:%M") else {
        return 0;
    };
    let early = end_t.signed_duration_since(local_dt.time()).num_minutes();
    if early > 0 {
        early
    } else {
        0
    }
}

/// Counts working days between start_date and end_date (inclusive)
/// based on shift `work_days` (1=Mon .. 7=Sun) and company `holidays`.
pub fn count_working_days(
    start: NaiveDate,
    end: NaiveDate,
    work_days_csv: &str,
    holiday_dates: &HashSet<String>,
) -> f64 {
    if end < start {
        return 0.0;
    }
    let work_set: HashSet<u32> = work_days_csv
        .split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .collect();

    let mut count = 0.0;
    let mut cur = start;
    while cur <= end {
        let iso_weekday = cur.weekday().number_from_monday();
        let date_str = cur.format("%Y-%m-%d").to_string();
        if work_set.contains(&iso_weekday) && !holiday_dates.contains(&date_str) {
            count += 1.0;
        }
        match cur.succ_opt() {
            Some(next) => cur = next,
            None => break,
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_late_minutes_jakarta() {
        // 08:20 WIB = 01:20 UTC
        let ts = Utc.with_ymd_and_hms(2026, 12, 14, 1, 20, 0).unwrap();
        assert_eq!(compute_late_minutes(ts, "08:00", 15, "Asia/Jakarta"), 20);
        // 08:10 WIB within 15 min grace -> 0
        let ts2 = Utc.with_ymd_and_hms(2026, 12, 14, 1, 10, 0).unwrap();
        assert_eq!(compute_late_minutes(ts2, "08:00", 15, "Asia/Jakarta"), 0);
    }

    #[test]
    fn test_count_working_days_skips_weekend_and_holiday() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(); // Mon
        let end = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap(); // Sun
        let mut holidays = HashSet::new();
        holidays.insert("2026-12-25".to_string()); // Fri
        let days = count_working_days(start, end, "1,2,3,4,5", &holidays);
        assert_eq!(days, 4.0);
    }
}
