//! # rust-time-js
//!
//! An ECMAScript-inspired date and time library for Rust.
//!
//! This crate provides [`DatetimeJS`], a structure for
//! representing and manipulating dates using semantics
//! inspired by JavaScript's `Date` object.
//!
//! ## Features
//!
//! - UTC-based date and time construction.
//! - Unix timestamp constructors.
//! - JavaScript-style date component getters.
//! - JavaScript-inspired date formatting.
//!
//! ## Month indexing
//!
//! Months are zero-indexed, following JavaScript
//! conventions:
//!
//! - `0` = January
//! - `11` = December
//!
//! ## Quick start
//!
//! ```
//! use rust_time_js::DatetimeJS;
//!
//! let date = DatetimeJS::new(
//!     2026, 11, 31, 14, 30, 0
//! );
//!
//! println!("{}", date.to_js_string());
//! ```
//!
//! ## Differences from JavaScript
//!
//! This crate uses UTC-based calculations and does
//! not provide every feature of JavaScript's `Date`
//! object.

#![warn(missing_docs)]
use chrono::Utc;

// "//" ordinary comment,
// "//!" Documents the enclosing crate or module,
// "///"Documents the item below it.

const MILLISECONDS_PER_SECOND: f64 = 1_000.0;
const SECONDS_PER_MINUTE: f64 = 60.0;
const MINUTES_PER_HOUR: f64 = 60.0;
const HOURS_PER_DAY: f64 = 24.0;
const MILLISECONDS_PER_MINUTE: f64 = MILLISECONDS_PER_SECOND * SECONDS_PER_MINUTE;
const MILLISECONDS_PER_HOUR: f64 = MILLISECONDS_PER_MINUTE * MINUTES_PER_HOUR;
const MILLISECONDS_PER_DAY: f64 = MILLISECONDS_PER_HOUR * HOURS_PER_DAY;
const MAX_TIME_VALUE: f64 = 8.64e15;

fn date_internals_day(tv: f64) -> f64 {
    (tv / MILLISECONDS_PER_DAY).floor()
}

fn date_internals_day_from_year(y: f64) -> f64 {
    let number_years_1 = y - 1970.0;
    let number_years_4 = ((y - 1969.0) / 4.0).floor();
    let number_years_100 = ((y - 1901.0) / 100.0).floor();
    let number_years_400 = ((y - 1601.0) / 400.0).floor();
    365.0 * number_years_1 + number_years_4 - number_years_100 + number_years_400
}

fn date_internals_time_from_year(y: f64) -> f64 {
    MILLISECONDS_PER_DAY * date_internals_day_from_year(y)
}

fn date_internals_year_from_time(tv: f64) -> f64 {
    // Outside the Date range, or non-finite, return NaN rather than risk a nonterminating loop.
    if !tv.is_finite() || tv.abs() > MAX_TIME_VALUE {
        return f64::NAN;
    }
    let mut y = (1970.0 + tv / (365.2425 * MILLISECONDS_PER_DAY)).floor();
    while date_internals_time_from_year(y) > tv {
        y -= 1.0;
    }
    while date_internals_time_from_year(y + 1.0) <= tv {
        y += 1.0;
    }
    y
}

fn date_internals_day_within_year(tv: f64) -> f64 {
    date_internals_day(tv) - date_internals_day_from_year(date_internals_year_from_time(tv))
}

fn date_internals_is_leap_year(y: f64) -> bool {
    (y % 4.0 == 0.0) && ((y % 100.0 != 0.0) || (y % 400.0 == 0.0))
}

fn date_internals_month_from_time(tv: f64) -> f64 {
    let y = date_internals_year_from_time(tv);
    let leap_year_offset = date_internals_is_leap_year(y) as u8 as f64;
    let day_within_year = date_internals_day_within_year(tv);
    if day_within_year.is_nan() {
        return f64::NAN;
    }
    if day_within_year < 31.0 {
        return 0.0;
    }
    if day_within_year < 59.0 + leap_year_offset {
        return 1.0;
    }
    if day_within_year < 90.0 + leap_year_offset {
        return 2.0;
    }
    if day_within_year < 120.0 + leap_year_offset {
        return 3.0;
    }
    if day_within_year < 151.0 + leap_year_offset {
        return 4.0;
    }
    if day_within_year < 181.0 + leap_year_offset {
        return 5.0;
    }
    if day_within_year < 212.0 + leap_year_offset {
        return 6.0;
    }
    if day_within_year < 243.0 + leap_year_offset {
        return 7.0;
    }
    if day_within_year < 273.0 + leap_year_offset {
        return 8.0;
    }
    if day_within_year < 304.0 + leap_year_offset {
        return 9.0;
    }
    if day_within_year < 334.0 + leap_year_offset {
        return 10.0;
    }
    11.0
}

fn date_internals_modulo(x: f64, y: f64) -> f64 {
    let remainder = x % y;
    if remainder < 0.0 {
        remainder + y
    } else if remainder == 0.0 {
        0.0
    } else {
        remainder
    }
}

fn date_internals_hour_from_time(tv: f64) -> f64 {
    date_internals_modulo((tv / MILLISECONDS_PER_HOUR).floor(), HOURS_PER_DAY)
}

fn date_internals_week_day(tv: f64) -> f64 {
    date_internals_modulo(date_internals_day(tv) + 4.0, 7.0)
}

// fn date_internals_time_within_day(tv: f64) -> f64 {
//     date_internals_modulo(tv, MILLISECONDS_PER_DAY)
// }

fn date_internals_date_from_time(tv: f64) -> f64 {
    let y = date_internals_year_from_time(tv);
    let leap_year_offset = date_internals_is_leap_year(y) as u8 as f64;
    let day_within_year = date_internals_day_within_year(tv);
    let month = date_internals_month_from_time(tv);
    if month.is_nan() {
        return f64::NAN;
    }
    match month as i32 {
        0 => day_within_year + 1.0,
        1 => day_within_year - 30.0,
        2 => day_within_year - 58.0 - leap_year_offset,
        3 => day_within_year - 89.0 - leap_year_offset,
        4 => day_within_year - 119.0 - leap_year_offset,
        5 => day_within_year - 150.0 - leap_year_offset,
        6 => day_within_year - 180.0 - leap_year_offset,
        7 => day_within_year - 211.0 - leap_year_offset,
        8 => day_within_year - 242.0 - leap_year_offset,
        9 => day_within_year - 272.0 - leap_year_offset,
        10 => day_within_year - 303.0 - leap_year_offset,
        11 => day_within_year - 333.0 - leap_year_offset,
        _ => unreachable!("Invalid month"),
    }
}

fn date_internals_minute_from_time(tv: f64) -> f64 {
    date_internals_modulo((tv / MILLISECONDS_PER_MINUTE).floor(), MINUTES_PER_HOUR)
}

fn date_internals_second_from_time(tv: f64) -> f64 {
    date_internals_modulo((tv / MILLISECONDS_PER_SECOND).floor(), SECONDS_PER_MINUTE)
}

// fn date_internals_millisecond_from_time(tv: f64) -> f64 {
//     date_internals_modulo(tv, MILLISECONDS_PER_SECOND)
// }

fn date_internals_to_integer_or_infinity(number: f64) -> f64 {
    if number.is_nan() || number == 0.0 {
        return 0.0;
    }
    if number.is_infinite() {
        return number;
    }
    number.trunc()
}

fn date_internals_make_time(hour: f64, minute: f64, second: f64, millisecond: f64) -> f64 {
    if !hour.is_finite() || !minute.is_finite() || !second.is_finite() || !millisecond.is_finite() {
        return f64::NAN;
    }
    let hour_mv = date_internals_to_integer_or_infinity(hour);
    let minute_mv = date_internals_to_integer_or_infinity(minute);
    let second_mv = date_internals_to_integer_or_infinity(second);
    let millisecond_mv = date_internals_to_integer_or_infinity(millisecond);
    (((hour_mv * MILLISECONDS_PER_HOUR) + (minute_mv * MILLISECONDS_PER_MINUTE))
        + (second_mv * MILLISECONDS_PER_SECOND))
        + millisecond_mv
}

fn date_internals_make_day(year: f64, month: f64, day: f64) -> f64 {
    if !year.is_finite() || !month.is_finite() || !day.is_finite() {
        return f64::NAN;
    }
    let year_mv = date_internals_to_integer_or_infinity(year);
    let month_mv = date_internals_to_integer_or_infinity(month);
    let day_mv = date_internals_to_integer_or_infinity(day);
    let balanced_year = year_mv + (month_mv / 12.0).floor();
    if !balanced_year.is_finite() {
        return f64::NAN;
    }
    let balanced_month_mv = date_internals_modulo(month_mv, 12.0);
    let month_offsets = [
        0.0, 31.0, 59.0, 90.0, 120.0, 151.0, 181.0, 212.0, 243.0, 273.0, 304.0, 334.0,
    ];
    let month_index = balanced_month_mv as usize;
    let mut offset = month_offsets[month_index];
    if balanced_month_mv >= 2.0 && date_internals_is_leap_year(balanced_year) {
        offset += 1.0;
    }
    let tv = date_internals_time_from_year(balanced_year) + (offset * MILLISECONDS_PER_DAY);
    if !tv.is_finite() || tv.abs() > MAX_TIME_VALUE {
        return f64::NAN;
    }
    if date_internals_year_from_time(tv) != balanced_year
        || date_internals_month_from_time(tv) != balanced_month_mv
        || date_internals_date_from_time(tv) != 1.0
    {
        return f64::NAN;
    }
    (date_internals_day(tv) + day_mv) - 1.0
}

fn date_internals_make_date(day: f64, time: f64) -> f64 {
    if !day.is_finite() || !time.is_finite() {
        return f64::NAN;
    }
    let tv = (day * MILLISECONDS_PER_DAY) + time;
    if !tv.is_finite() {
        return f64::NAN;
    }
    tv
}

// fn date_internals_make_full_year(year: f64) -> f64 {
//     if !year.is_finite() {
//         return f64::NAN;
//     }
//     let truncated = date_internals_to_integer_or_infinity(year);
//     if (0.0..=99.0).contains(&truncated) {
//         return 1900.0 + truncated;
//     }
//     truncated
// }

fn date_internals_time_clip(time: f64) -> f64 {
    if !time.is_finite() || time.abs() > MAX_TIME_VALUE {
        return f64::NAN;
    }
    date_internals_to_integer_or_infinity(time)
}

fn utc(year: f64, month: f64, day: f64, hour: f64, minute: f64, second: f64) -> f64 {
    let datetime_ms = date_internals_time_clip(date_internals_make_date(
        date_internals_make_day(year, month, day),
        date_internals_make_time(hour, minute, second, 0.0),
    ));
    datetime_ms
}

/// A JavaScript-inspired date and time representation.
///
/// Stores a timestamp in milliseconds relative to
/// the Unix epoch.
///
/// Provides methods for constructing, inspecting and
/// formatting dates using ECMAScript-inspired semantics.
///
/// # Examples
///
/// ```
/// use rust_time_js::DatetimeJS;
///
/// let date = DatetimeJS::from_date(2026, 12, 31);
/// println!("{}", date.to_js_date_string());
/// ```
#[derive(Debug, Clone, Copy)]
pub struct DatetimeJS {
    datetime_value_ms: f64,
}

impl DatetimeJS {
    // this is a static method
    /// Creates a new date and time in UTC.
    ///
    /// Accepts all date and time components except
    /// milliseconds.
    ///
    /// # Arguments
    ///
    /// * `year` - Full year.
    /// * `month` - Zero-indexed month (0 = January).
    /// * `day` - Day of the month, starting at 1.
    /// * `hour` - Hour of the day.
    /// * `minute` - Minute of the hour.
    /// * `second` - Second of the minute.
    ///
    /// Components may be normalized when they exceed
    /// their usual ranges.
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_time_js::DatetimeJS;
    ///
    /// let date = DatetimeJS::new(
    ///     2026, 11, 31, 14, 30, 0
    /// );
    /// ```
    pub fn new(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Self {
        let tv = utc(
            year as f64,
            month as f64,
            day as f64,
            hour as f64,
            minute as f64,
            second as f64,
        );
        Self {
            datetime_value_ms: tv,
        }
    }

    /// Creates an instance representing the current time.
    ///
    /// Similar to JavaScript's `Date.now()`, but returns
    /// a `DatetimeJS` instance rather than a numeric timestamp.
    pub fn now() -> Self {
        // get now from chrono
        Self {
            datetime_value_ms: Utc::now().timestamp_millis() as f64,
        }
    }

    /// Creates a date from a Unix timestamp in milliseconds.
    ///
    /// The timestamp is measured relative to
    /// 1970-01-01T00:00:00Z.
    pub fn from_datetime_value_ms(datetime_value_ms: i64) -> Self {
        Self {
            datetime_value_ms: datetime_value_ms as f64,
        }
    }

    /// Creates a date from a Unix timestamp in seconds.
    ///
    /// The timestamp is measured relative to
    /// 1970-01-01T00:00:00Z.
    pub fn from_datetime_value_s(datetime_value_s: i64) -> Self {
        Self {
            datetime_value_ms: (datetime_value_s as f64) * MILLISECONDS_PER_SECOND,
        }
    }

    /// Creates a date at midnight UTC.
    ///
    /// The hour, minute and second are set to zero.
    ///
    /// The month is zero-indexed.
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_time_js::DatetimeJS;
    ///
    /// let date = DatetimeJS::from_date(2026, 11, 31);
    /// ```
    pub fn from_date(year: i32, month: u8, day: u8) -> Self {
        let tv = utc(year as f64, month as f64, day as f64, 0.0, 0.0, 0.0);
        Self {
            datetime_value_ms: tv,
        }
    }

    // this is an instance method
    /// Returns the full UTC year.
    ///
    /// Similar to JavaScript's
    /// `Date.prototype.getFullYear()`.
    pub fn get_full_year(&self) -> i32 {
        date_internals_year_from_time(self.datetime_value_ms) as i32
    }

    /// Returns the full UTC year - 1900.
    ///
    /// Similar to JavaScript's
    /// `Date.prototype.getYear()`.
    pub fn get_year(&self) -> i32 {
        date_internals_year_from_time(self.datetime_value_ms) as i32 - 1900
    }

    /// Returns the zero-indexed UTC month.
    ///
    /// Returns a value from `0` (January) to
    /// `11` (December).
    pub fn get_month(&self) -> u8 {
        date_internals_month_from_time(self.datetime_value_ms) as u8
    }

    /// Returns the UTC day of the month.
    ///
    /// Returns a value from `1` to `31` for
    /// valid dates.
    pub fn get_date(&self) -> u8 {
        date_internals_date_from_time(self.datetime_value_ms) as u8
    }

    /// Returns the zero-indexed UTC weekday.
    ///
    /// - `0` = Sunday
    /// - `1` = Monday
    /// - ...
    /// - `6` = Saturday
    pub fn get_day(&self) -> u8 {
        date_internals_week_day(self.datetime_value_ms) as u8
    }

    /// get hours (0 to 23)
    pub fn get_hours(&self) -> u8 {
        date_internals_hour_from_time(self.datetime_value_ms) as u8
    }

    /// get minutes (0 to 59)
    pub fn get_minutes(&self) -> u8 {
        date_internals_minute_from_time(self.datetime_value_ms) as u8
    }

    /// get seconds (0 to 59)
    pub fn get_seconds(&self) -> u8 {
        date_internals_second_from_time(self.datetime_value_ms) as u8
    }

    /// Formats the date as an ISO-style UTC string.
    ///
    /// The output has second precision and does not
    /// include fractional seconds.
    ///
    /// # Example output
    ///
    /// `2026-12-31T14:30:45Z`
    pub fn to_string(&self) -> String {
        let y = date_internals_year_from_time(self.datetime_value_ms) as i32;
        let m = date_internals_month_from_time(self.datetime_value_ms) as u8;
        let d = date_internals_date_from_time(self.datetime_value_ms) as u8;
        let h = date_internals_hour_from_time(self.datetime_value_ms) as u8;
        let i = date_internals_minute_from_time(self.datetime_value_ms) as u8;
        let s = date_internals_second_from_time(self.datetime_value_ms) as u8;
        format!(
            "{:04.0}-{:02.0}-{:02.0}T{:02.0}:{:02.0}:{:02.0}Z",
            y,
            m + 1,
            d,
            h,
            i,
            s
        )
    }

    /// Formats the date as an ISO-style UTC string.
    ///
    /// The fractional seconds are currently always
    /// formatted as `.000`.
    ///
    /// # Example output
    ///
    /// `2026-12-31T14:30:45.000Z`
    pub fn to_iso_string(&self) -> String {
        let y = date_internals_year_from_time(self.datetime_value_ms) as i32;
        let m = date_internals_month_from_time(self.datetime_value_ms) as u8;
        let d = date_internals_date_from_time(self.datetime_value_ms) as u8;
        let h = date_internals_hour_from_time(self.datetime_value_ms) as u8;
        let i = date_internals_minute_from_time(self.datetime_value_ms) as u8;
        let s = date_internals_second_from_time(self.datetime_value_ms) as u8;
        format!(
            "{:04.0}-{:02.0}-{:02.0}T{:02.0}:{:02.0}:{:02.0}.000Z",
            y,
            m + 1,
            d,
            h,
            i,
            s
        )
    }

    /// Date.prototype.toString
    pub fn to_js_string(&self) -> String {
        let y = date_internals_year_from_time(self.datetime_value_ms) as i32;
        let d = date_internals_date_from_time(self.datetime_value_ms) as u8;
        let h = date_internals_hour_from_time(self.datetime_value_ms) as u8;
        let i = date_internals_minute_from_time(self.datetime_value_ms) as u8;
        let s = date_internals_second_from_time(self.datetime_value_ms) as u8;
        let month = &self.get_month_full_name()[0..3];
        let day = &self.get_day_full_name()[0..3];
        format!(
            "{} {} {:02.0} {:04.0} {:02.0}:{:02.0}:{:02.0} GMT+0000",
            day, month, d, y, h, i, s,
        )
    }

    /// Returns a UTC date string ending in `UTC`.
    ///
    /// Similar to JavaScript's `Date.prototype.toUTCString()`,
    /// but uses the `UTC` suffix instead of `GMT`.
    pub fn to_js_utc_string(&self) -> String {
        let y = date_internals_year_from_time(self.datetime_value_ms) as i32;
        let d = date_internals_date_from_time(self.datetime_value_ms) as u8;
        let h = date_internals_hour_from_time(self.datetime_value_ms) as u8;
        let i = date_internals_minute_from_time(self.datetime_value_ms) as u8;
        let s = date_internals_second_from_time(self.datetime_value_ms) as u8;
        let month = &self.get_month_full_name()[0..3];
        let day = &self.get_day_full_name()[0..3];
        format!(
            "{}, {:02.0} {} {:04.0} {:02.0}:{:02.0}:{:02.0} UTC",
            day, d, month, y, h, i, s,
        )
    }

    /// Returns a UTC date string ending in `GMT`.
    ///
    /// Similar to JavaScript's
    /// `Date.prototype.toUTCString()`.
    pub fn to_js_gmt_string(&self) -> String {
        let y = date_internals_year_from_time(self.datetime_value_ms) as i32;
        let d = date_internals_date_from_time(self.datetime_value_ms) as u8;
        let h = date_internals_hour_from_time(self.datetime_value_ms) as u8;
        let i = date_internals_minute_from_time(self.datetime_value_ms) as u8;
        let s = date_internals_second_from_time(self.datetime_value_ms) as u8;
        let month = &self.get_month_full_name()[0..3];
        let day = &self.get_day_full_name()[0..3];
        format!(
            "{}, {:02.0} {} {:04.0} {:02.0}:{:02.0}:{:02.0} GMT",
            day, d, month, y, h, i, s,
        )
    }

    /// Formats the date using a JavaScript-style string.
    ///
    /// like Date.prototype.toDateString
    ///
    /// Example: `Thu Dec 31 2026`.
    pub fn to_js_date_string(&self) -> String {
        let y = date_internals_year_from_time(self.datetime_value_ms) as i32;
        let d = date_internals_date_from_time(self.datetime_value_ms) as u8;
        let month = &self.get_month_full_name()[0..3];
        let day = &self.get_day_full_name()[0..3];
        format!("{} {} {:02.0} {:04.0}", day, month, d, y)
    }

    /// Formats the time using a JavaScript-style string.
    ///
    /// like Date.prototype.toTimeString
    ///
    /// Example: `14:30:45 GMT+0000`.
    pub fn to_js_time_string(&self) -> String {
        let h = date_internals_hour_from_time(self.datetime_value_ms) as u8;
        let i = date_internals_minute_from_time(self.datetime_value_ms) as u8;
        let s = date_internals_second_from_time(self.datetime_value_ms) as u8;
        format!("{:02.0}:{:02.0}:{:02.0} GMT+0000", h, i, s)
    }

    /// Returns the full English name of the month.
    pub fn get_month_full_name(&self) -> &str {
        match date_internals_month_from_time(self.datetime_value_ms) as i32 {
            0 => "January",
            1 => "February",
            2 => "March",
            3 => "April",
            4 => "May",
            5 => "June",
            6 => "July",
            7 => "August",
            8 => "September",
            9 => "October",
            10 => "November",
            11 => "December",
            _ => unreachable!("Invalid month"),
        }
    }

    /// Returns the full English name of the weekday.
    pub fn get_day_full_name(&self) -> &str {
        match date_internals_week_day(self.datetime_value_ms) as i32 {
            0 => "Sunday",
            1 => "Monday",
            2 => "Tuesday",
            3 => "Wednesday",
            4 => "Thursday",
            5 => "Friday",
            6 => "Saturday",
            _ => unreachable!("Invalid Day"),
        }
    }
}
