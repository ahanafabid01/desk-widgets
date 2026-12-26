// Calendar arithmetic, and dates written the way this PC is set up.
use crate::win::*;
use std::ptr::null;

/// Days since 1 January 1970.
pub fn number(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - (m <= 2) as i64;
    let era = y.div_euclid(400);
    let (yoe, doy) = (y - era * 400, (153 * ((m as i64 + 9) % 12) + 2) / 5 + d as i64 - 1);
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
pub fn date(n: i64) -> (i32, u32, u32) {
    let z = n + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    ((yoe + era * 400 + (m <= 2) as i64) as i32, m, (doy - (153 * mp + 2) / 5 + 1) as u32)
}
/// The first of the 42 days on a month's page, for a week that starts on `first` (0 is Monday).
pub fn page(y: i32, m: u32, first: u32) -> i64 { let n = number(y, m, 1); n - (n + 3 - first as i64).rem_euclid(7) }
pub fn add_months(y: i32, m: u32, by: i32) -> (i32, u32) { let n = y * 12 + m as i32 - 1 + by; (n.div_euclid(12), n.rem_euclid(12) as u32 + 1) }

pub fn now() -> SYSTEMTIME { let mut t = SYSTEMTIME::default(); unsafe { GetLocalTime(&mut t); } t }
pub fn first_day() -> u32 { let mut n = 0; unsafe { GetLocaleInfoEx(null(), 0x2000_100C, &mut n, 2); } n.min(6) }
/// `flags`: 2 the long date, 8 month and year, 0 the given picture.
/// Whether this country's clocks go to 24.
pub fn uses_24_hours() -> bool { let mut n = 0; unsafe { GetLocaleInfoEx(null(), 0x2000_0023, &mut n, 2); } n == 1 }
/// How this country writes a month and a day.
pub fn month_day() -> String { let mut b = [0u16; 80]; unsafe { GetLocaleInfoEx(null(), 0x78, b.as_mut_ptr() as *mut u32, 80); } narrow(&b) }
pub fn text(n: i64, flags: u32, picture: &str) -> String {
    let (y, m, d) = date(n);
    let (t, p, mut b) = (SYSTEMTIME { y: y as u16, m: m as u16, d: d as u16, ..Default::default() }, wide(picture), [0u16; 96]);
    unsafe { GetDateFormatEx(null(), flags, &t, if flags == 0 { p.as_ptr() } else { null() }, b.as_mut_ptr(), 96, null()); }
    narrow(&b)
}
pub fn clock(t: &SYSTEMTIME) -> String { let mut b = [0u16; 64]; unsafe { GetTimeFormatEx(null(), 2, t, null(), b.as_mut_ptr(), 64); } narrow(&b) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn calendar() {
        assert_eq!((number(1970, 1, 1), number(2000, 3, 1), number(2026, 12, 26)), (0, 11017, 20813));
        for n in -200_000..200_000 { let (y, m, d) = date(n); assert_eq!(number(y, m, d), n); }
        for first in 0..7 { for i in 0..600 { let (y, m) = add_months(2000, 1, i); let p = page(y, m, first); assert_eq!((p + 3).rem_euclid(7), first as i64); assert!((0..7).contains(&(number(y, m, 1) - p))); } }
        assert_eq!((add_months(2026, 12, 1), add_months(2026, 1, -1), add_months(2026, 5, -29)), ((2027, 1), (2025, 12), (2023, 12)));
    }
}
