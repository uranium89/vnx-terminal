use chrono::{DateTime, Datelike, NaiveTime, Timelike, Utc, Weekday};
use chrono_tz::Asia::Ho_Chi_Minh;

pub fn market_phase_at(now_utc: DateTime<Utc>) -> &'static str {
    let vn = now_utc.with_timezone(&Ho_Chi_Minh);
    if matches!(vn.weekday(), Weekday::Sat | Weekday::Sun) {
        return "closed";
    }
    let t = NaiveTime::from_hms_opt(vn.hour(), vn.minute(), vn.second()).unwrap();
    let open = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
    let lunch_start = NaiveTime::from_hms_opt(11, 30, 0).unwrap();
    let lunch_end = NaiveTime::from_hms_opt(13, 0, 0).unwrap();
    let close = NaiveTime::from_hms_opt(15, 0, 0).unwrap();
    if t < open || t >= close {
        "closed"
    } else if t >= lunch_start && t < lunch_end {
        "lunch"
    } else {
        "open"
    }
}

pub fn market_phase() -> &'static str {
    market_phase_at(Utc::now())
}

pub fn now_hhmmss_vn() -> String {
    Utc::now()
        .with_timezone(&Ho_Chi_Minh)
        .format("%H:%M:%S")
        .to_string()
}

pub fn today_iso_vn() -> String {
    Utc::now()
        .with_timezone(&Ho_Chi_Minh)
        .format("%Y-%m-%d")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_market_phase_vn_hours() {
        // Friday 2026-12-25: 10:00 VN = 03:00 UTC -> open
        assert_eq!(market_phase_at(Utc.with_ymd_and_hms(2026, 12, 25, 3, 0, 0).unwrap()), "open");
        // 12:00 VN = 05:00 UTC -> lunch
        assert_eq!(market_phase_at(Utc.with_ymd_and_hms(2026, 12, 25, 5, 0, 0).unwrap()), "lunch");
        // 14:00 VN = 07:00 UTC -> open
        assert_eq!(market_phase_at(Utc.with_ymd_and_hms(2026, 12, 25, 7, 0, 0).unwrap()), "open");
        // 15:30 VN = 08:30 UTC -> closed
        assert_eq!(market_phase_at(Utc.with_ymd_and_hms(2026, 12, 25, 8, 30, 0).unwrap()), "closed");
        // Saturday 2026-12-26 10:00 VN -> closed
        assert_eq!(market_phase_at(Utc.with_ymd_and_hms(2026, 12, 26, 3, 0, 0).unwrap()), "closed");
    }
}
