//! What a `DatePicker` binds besides a moment: a day on the calendar and a time on the clock,
//! neither in any time zone. A moment (a reminder's time) is an `i64` of ms since the Unix epoch,
//! as `twinui_notifications` takes it, picked in a zone the view names (`zone: local`).
//!
//! ```ignore
//! let birthday = twinui::Date::new(1990, 7, 14).unwrap();
//! let wake = twinui::Time::new(7, 30).unwrap();
//! assert_eq!(birthday.to_string(), "1990-07-14");
//! assert_eq!(wake.to_string(), "07:30");
//! ```

use std::fmt;

/// A day on the (proleptic Gregorian) calendar, in no time zone: what someone's birthday is.
/// From 0001-01-01 to 9999-12-31. Shown (`Text(day)`, `to_string`) as ISO 8601: "2026-11-08".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Date {
    /// Days since 1970-01-01.
    days: i32,
}

/// 0001-01-01 and 9999-12-31, in days since 1970-01-01.
const FIRST_DAY: i32 = -719_162;
const LAST_DAY: i32 = 2_932_896;

impl Date {
    /// 1970-01-01, the Unix epoch's day (and the default).
    pub const EPOCH: Date = Date { days: 0 };

    /// The day, if it's on the calendar (`Date::new(2026, 2, 30)` isn't) and in years 1 to 9999.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Date> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Date { days: days_from_civil(year, month, day) })
    }

    /// Today where the phone is: in its time zone right now.
    pub fn today() -> Date {
        let minutes = now_ms().div_euclid(60_000) + i64::from(crate::platform::utc_offset_minutes());
        Date::from_days_since_epoch(minutes.div_euclid(24 * 60) as i32)
    }

    /// The day `days` after 1970-01-01 (before it, if negative), held to years 1 to 9999.
    pub fn from_days_since_epoch(days: i32) -> Date {
        Date { days: days.clamp(FIRST_DAY, LAST_DAY) }
    }

    /// Days since 1970-01-01: negative before it. One day after another is one more.
    pub fn days_since_epoch(self) -> i32 {
        self.days
    }

    pub fn year(self) -> i32 {
        civil_from_days(self.days).0
    }

    /// 1 (January) to 12.
    pub fn month(self) -> u32 {
        civil_from_days(self.days).1
    }

    /// 1 to 31.
    pub fn day(self) -> u32 {
        civil_from_days(self.days).2
    }

    /// `days` later (earlier, if negative), held to years 1 to 9999.
    pub fn add_days(self, days: i32) -> Date {
        Date::from_days_since_epoch(self.days.saturating_add(days))
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = civil_from_days(self.days);
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Date({self})")
    }
}

/// A time on the clock, to the minute, in no time zone: when an alarm goes off each day. Shown
/// (`Text(wake)`, `to_string`) as 24-hour ISO 8601: "07:30".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Time {
    /// Minutes since midnight: 0 to 1439.
    minutes: u16,
}

impl Time {
    /// Midnight (and the default).
    pub const MIDNIGHT: Time = Time { minutes: 0 };

    /// The time, if `hour` is 0 to 23 and `minute` 0 to 59.
    pub fn new(hour: u32, minute: u32) -> Option<Time> {
        (hour < 24 && minute < 60).then(|| Time { minutes: (hour * 60 + minute) as u16 })
    }

    /// Now where the phone is: in its time zone, to the minute.
    pub fn now() -> Time {
        let minutes = now_ms().div_euclid(60_000) + i64::from(crate::platform::utc_offset_minutes());
        Time::from_minutes_since_midnight(minutes.rem_euclid(24 * 60) as u32)
    }

    /// `minutes` after midnight, held to the day (1439 at the most: 23:59).
    pub fn from_minutes_since_midnight(minutes: u32) -> Time {
        Time { minutes: minutes.min(24 * 60 - 1) as u16 }
    }

    /// Minutes since midnight: 0 to 1439.
    pub fn minutes_since_midnight(self) -> u32 {
        u32::from(self.minutes)
    }

    /// 0 to 23.
    pub fn hour(self) -> u32 {
        u32::from(self.minutes / 60)
    }

    /// 0 to 59.
    pub fn minute(self) -> u32 {
        u32::from(self.minutes % 60)
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour(), self.minute())
    }
}

impl fmt::Debug for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Time({self})")
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Howard Hinnant's days_from_civil: days since 1970-01-01.
fn days_from_civil(year: i32, month: u32, day: u32) -> i32 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month as i32 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// And back: (year, month, day).
fn civil_from_days(days: i32) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i32::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_its_days_since_the_epoch() {
        assert_eq!(Date::new(1970, 1, 1), Some(Date::EPOCH));
        assert_eq!(Date::new(2026, 11, 8).unwrap().days_since_epoch(), 20_765);
        assert_eq!(Date::new(1969, 12, 31).unwrap().days_since_epoch(), -1);
        assert_eq!(Date::new(1, 1, 1).unwrap().days_since_epoch(), FIRST_DAY);
        assert_eq!(Date::new(9999, 12, 31).unwrap().days_since_epoch(), LAST_DAY);
        let leap = Date::new(2024, 2, 29).unwrap();
        assert_eq!((leap.year(), leap.month(), leap.day()), (2024, 2, 29));
        assert_eq!(leap.add_days(1).to_string(), "2024-03-01");
        assert_eq!(format!("{:?}", leap), "Date(2024-02-29)");
    }

    #[test]
    fn every_day_goes_there_and_back() {
        for days in (FIRST_DAY..=LAST_DAY).step_by(97) {
            let date = Date::from_days_since_epoch(days);
            assert_eq!(Date::new(date.year(), date.month(), date.day()), Some(date), "{days}");
        }
    }

    #[test]
    fn what_isnt_on_the_calendar_isnt_a_date() {
        assert_eq!(Date::new(2026, 2, 29), None);
        assert_eq!(Date::new(1900, 2, 29), None);
        assert!(Date::new(2000, 2, 29).is_some());
        assert_eq!(Date::new(2026, 13, 1), None);
        assert_eq!(Date::new(2026, 4, 31), None);
        assert_eq!(Date::new(0, 1, 1), None);
        assert_eq!(Date::new(10_000, 1, 1), None);
        assert_eq!(Date::from_days_since_epoch(i32::MAX).to_string(), "9999-12-31");
        assert_eq!(Date::from_days_since_epoch(i32::MIN).to_string(), "0001-01-01");
    }

    #[test]
    fn a_time_is_minutes_since_midnight() {
        let wake = Time::new(7, 5).unwrap();
        assert_eq!((wake.hour(), wake.minute(), wake.minutes_since_midnight()), (7, 5, 425));
        assert_eq!(wake.to_string(), "07:05");
        assert_eq!(Time::new(24, 0), None);
        assert_eq!(Time::new(23, 60), None);
        assert_eq!(Time::from_minutes_since_midnight(5000).to_string(), "23:59");
        assert_eq!(Time::default(), Time::MIDNIGHT);
    }
}
