//! Lengths of time, in milliseconds as every time here is.
pub const SECOND: i64 = 1000;
pub const MINUTE: i64 = 60 * SECOND;
pub const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;

/// The day a time falls on by UTC, as `2027-02-01`.
pub fn day(at: i64) -> String {
    // Years are counted from a March, so that a leap day is the last of one, and by 400 of them, which are always as long.
    let days = at.div_euclid(DAY) + 719_468;
    let (era, of_era) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let (day, late) = (of_year - (153 * month + 2) / 5 + 1, month >= 10);
    let month = if late { month - 9 } else { month + 3 };
    format!("{:04}-{month:02}-{day:02}", year + era * 400 + i64::from(late))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_the_calendars() {
        let days =
            [(0, "1970-01-01"), (-1, "1969-12-31"), (59, "1970-03-01"), (11_016, "2000-02-29"), (20_854, "2027-02-05"), (47_540, "2100-02-28")];
        for (at, said) in days {
            assert_eq!([day(at * DAY), day(at * DAY + DAY - 1)], [said, said]);
        }
        assert_eq!(day(47_541 * DAY), "2100-03-01", "no leap year");
    }
}
