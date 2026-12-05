//! Calendar dates: what the date prompt answers with and the calendar widget shows.

use std::fmt;
use std::str::FromStr;

use crate::Rgb;
use crate::style::palette::{MUTED, ROSE, SOFT, TEXT, TRACK};
use crate::style::{bold, mix, paint, paint_on, underline};

/// A calendar date, as returned by [`prompt::date`](crate::prompt::date) and shown by
/// [`app::Calendar`](crate::app::Calendar). Shown and parsed as `YYYY-MM-DD`.
///
/// Always a day that exists: make one with [`Date::new`], which turns down a 13th month or a
/// February 30th, or parse one from text.
///
/// ```
/// use tinsel::prompt::Date;
///
/// let pi_day = Date::new(2026, 3, 14).unwrap();
/// assert_eq!((pi_day.year(), pi_day.month(), pi_day.day()), (2026, 3, 14));
/// assert_eq!("2026-03-14".parse(), Ok(pi_day));
/// assert_eq!(Date::new(2026, 2, 30), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    // private so every Date is valid; the calendar code relies on that
    year: i32,
    month: u8,
    day: u8,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Date {
    /// A date, if it exists (no February 30th).
    pub fn new(year: i32, month: u8, day: u8) -> Option<Date> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)).then_some(Date {
            year,
            month,
            day,
        })
    }

    /// The year, e.g. 2026.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, 1-12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u8 {
        self.day
    }

    /// Today, in the local time zone where that can be found (Unix), otherwise in UTC.
    pub fn today() -> Date {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let days = (secs + crate::term::utc_offset_secs(secs)).div_euclid(86_400);
        Date::from_unix_days(days).unwrap_or(Date {
            year: 1970,
            month: 1,
            day: 1,
        })
    }

    /// Days since 1970-01-01, less than 0 before it: a day as a number, to count between,
    /// keep or group by.
    ///
    /// ```
    /// use tinsel::prompt::Date;
    ///
    /// assert_eq!(Date::new(1970, 1, 2).unwrap().unix_days(), 1);
    /// let (a, b) = (Date::new(2026, 2, 27).unwrap(), Date::new(2026, 3, 2).unwrap());
    /// assert_eq!(b.unix_days() - a.unix_days(), 3);
    /// ```
    pub fn unix_days(self) -> i64 {
        // Howard Hinnant's days_from_civil
        let y = self.year as i64 - (self.month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `z` days after 1970-01-01 (before, for less than 0), unless its year doesn't
    /// fit in an `i32`.
    ///
    /// ```
    /// use tinsel::prompt::Date;
    ///
    /// assert_eq!(Date::from_unix_days(20_791), Date::new(2026, 12, 4));
    /// assert_eq!(Date::from_unix_days(-1), Date::new(1969, 12, 31));
    /// ```
    pub fn from_unix_days(z: i64) -> Option<Date> {
        let z = z.checked_add(719_468)?;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = i32::try_from(yoe + era * 400 + (month <= 2) as i64).ok()?;
        Some(Date { year, month, day })
    }

    /// `n` days on (back, for less than 0), or the same day if that would leave the years an
    /// `i32` can hold.
    ///
    /// ```
    /// use tinsel::prompt::Date;
    ///
    /// let day = Date::new(2026, 12, 31).unwrap();
    /// assert_eq!(day.add_days(1), Date::new(2027, 1, 1).unwrap());
    /// ```
    #[must_use]
    pub fn add_days(self, n: i64) -> Date {
        self.unix_days()
            .checked_add(n)
            .and_then(Date::from_unix_days)
            .unwrap_or(self)
    }

    /// The same day `n` months on, or the month's last day if it's shorter. Stays put if
    /// that would leave the years an `i32` can hold.
    ///
    /// ```
    /// use tinsel::prompt::Date;
    ///
    /// let day = Date::new(2026, 1, 31).unwrap();
    /// assert_eq!(day.add_months(1), Date::new(2026, 2, 28).unwrap());
    /// ```
    #[must_use]
    pub fn add_months(self, n: i32) -> Date {
        // use i64 so no i32 year plus month count can overflow
        let m = i64::from(self.year) * 12 + i64::from(self.month) - 1 + i64::from(n);
        let Ok(year) = i32::try_from(m.div_euclid(12)) else {
            return self;
        };
        let month = (m.rem_euclid(12) + 1) as u8;
        Date {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        }
    }

    /// The day of the week, 0 for Monday through 6 for Sunday.
    pub fn weekday(self) -> usize {
        // 1970-01-01 was a Thursday
        (self.unix_days() + 3).rem_euclid(7) as usize
    }
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Date, String> {
        let bad = || format!("“{s}” isn't a date like 2026-03-14");
        let mut parts = s.trim().splitn(3, '-');
        let mut next = || parts.next().and_then(|p| p.parse::<i32>().ok()).ok_or_else(bad);
        let (y, m, d) = (next()?, next()?, next()?);
        let (m, d) = (u8::try_from(m).map_err(|_| bad())?, u8::try_from(d).map_err(|_| bad())?);
        Date::new(y, m, d).ok_or_else(bad)
    }
}

/// A month laid out Monday to Sunday, the chosen day as a pill and today underlined, each
/// line starting with `indent`, and the days in `marks` in their colours.
pub(crate) fn month(at: Date, today: Date, indent: &str, marks: &[(Date, Rgb)]) -> Vec<String> {
    let first = Date { day: 1, ..at };
    // a Date's month is always 1-12, but drawing a calendar shouldn't panic regardless
    let name = MONTHS.get(usize::from(at.month).wrapping_sub(1)).unwrap_or(&"");
    let title = format!("{name} {}", at.year);
    let mut lines = vec![
        format!("{indent}   {}", paint(TEXT, &title)),
        format!("{indent}{}", paint(MUTED, " Mo  Tu  We  Th  Fr  Sa  Su")),
    ];
    let mut row = indent.to_string() + &"    ".repeat(first.weekday());
    for day in 1..=days_in_month(at.year, at.month) {
        let d = Date { day, ..at };
        let num = format!("{day:>2}");
        let mark = marks.iter().rev().find(|(m, _)| *m == d).map(|(_, c)| *c);
        row += &if d == at {
            paint_on(ROSE, mix(TRACK, ROSE, 0.28), &format!(" {num} "))
        } else if d == today {
            format!(" {} ", underline(&paint(mark.unwrap_or(ROSE), &num)))
        } else if let Some(color) = mark {
            format!(" {} ", bold(&paint(color, &num)))
        } else {
            format!(" {} ", paint(SOFT, &num))
        };
        if d.weekday() == 6 {
            lines.push(std::mem::replace(&mut row, indent.into()));
        }
    }
    if row.trim() != "" {
        lines.push(row);
    }
    lines
}
