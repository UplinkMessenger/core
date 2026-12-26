//! Lengths of time, in milliseconds as every time here is.
use crate::wire;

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

wire! {
    /// From when on the calendar of a place is how far ahead of UTC, in milliseconds. Summer time changes it.
    pub struct Ahead {
        pub from: i64,
        pub by: i64,
    }
}

/// The calendar of the place where the core runs, which it is told: the oldest first.
#[derive(Clone, Default)]
pub struct Calendar(pub Vec<Ahead>);

impl Calendar {
    /// The day a time falls on there, by how many there were since 1970.
    pub fn day(&self, at: i64) -> i64 {
        let since = self.0.iter().rfind(|it| it.from <= at).or(self.0.first());
        at.saturating_add(since.map_or(0, |it| it.by)).div_euclid(DAY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_begins_at_midnight_there() {
        let calendar = Calendar(vec![Ahead { from: 10 * DAY, by: HOUR }, Ahead { from: 20 * DAY, by: 2 * HOUR }]);
        let days = [(5 * DAY - HOUR, 5), (15 * DAY - HOUR - 1, 14), (15 * DAY - HOUR, 15), (25 * DAY - 2 * HOUR, 25), (25 * DAY - 2 * HOUR - 1, 24)];
        for (at, day) in days {
            assert_eq!(calendar.day(at), day);
        }
        assert_eq!([Calendar::default().day(-1), calendar.day(i64::MAX)], [-1, i64::MAX / DAY]);
    }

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
