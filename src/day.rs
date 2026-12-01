//! Offline facts about a calendar day for the Day widget: Polish name days and
//! holidays, sunrise and sunset from the weather location, and the moon phase.
//! Nothing here reads the network; every value is computed or bundled.
use time::{Date, Duration, Month, OffsetDateTime, UtcOffset};

const NAME_DAYS: &str = include_str!("../assets/day/name-days-pl.tsv");

/// Today's Polish name days in the genitive case, e.g. "Natalii, Eligiusza".
pub fn name_days(date: Date) -> Option<&'static str> {
    let key = format!("{:02}-{:02}\t", u8::from(date.month()), date.day());
    NAME_DAYS
        .lines()
        .find_map(|line| line.strip_prefix(&key))
        .map(str::trim)
        .filter(|names| !names.is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observance {
    pub name: &'static str,
    /// A statutory day off work in Poland.
    pub public: bool,
}

const FIXED: &[(u8, u8, &str, bool)] = &[
    (1, 1, "Nowy Rok", true),
    (1, 6, "Trzech Króli", true),
    (1, 21, "Dzień Babci", false),
    (1, 22, "Dzień Dziadka", false),
    (2, 14, "Walentynki", false),
    (3, 8, "Dzień Kobiet", false),
    (4, 1, "Prima aprilis", false),
    (5, 1, "Święto Pracy", true),
    (5, 2, "Dzień Flagi", false),
    (5, 3, "Święto Konstytucji 3 Maja", true),
    (5, 26, "Dzień Matki", false),
    (6, 1, "Dzień Dziecka", false),
    (6, 23, "Dzień Ojca", false),
    (8, 15, "Wniebowzięcie NMP", true),
    (9, 30, "Dzień Chłopaka", false),
    (10, 14, "Dzień Nauczyciela", false),
    (10, 31, "Halloween", false),
    (11, 1, "Wszystkich Świętych", true),
    (11, 2, "Zaduszki", false),
    (11, 11, "Święto Niepodległości", true),
    (11, 29, "Andrzejki", false),
    (12, 6, "Mikołajki", false),
    // A statutory day off since 2025.
    (12, 24, "Wigilia", true),
    (12, 25, "Boże Narodzenie", true),
    (12, 26, "Drugi dzień świąt", true),
    (12, 31, "Sylwester", false),
];

/// Days relative to Easter Sunday.
const MOVABLE: &[(i64, &str, bool)] = &[
    (-52, "Tłusty czwartek", false),
    (-46, "Środa Popielcowa", false),
    (-2, "Wielki Piątek", false),
    (-1, "Wielka Sobota", false),
    (0, "Wielkanoc", true),
    (1, "Poniedziałek Wielkanocny", true),
    (49, "Zielone Świątki", true),
    (60, "Boże Ciało", true),
];

/// Gregorian Easter Sunday (anonymous Gregorian algorithm).
pub fn easter(year: i32) -> Date {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    Date::from_calendar_date(year, Month::try_from(month as u8).unwrap(), day as u8).unwrap()
}

/// Polish holidays and popular observances on this date, statutory days first.
pub fn observances(date: Date) -> Vec<Observance> {
    let mut found: Vec<Observance> = FIXED
        .iter()
        .filter(|(month, day, ..)| u8::from(date.month()) == *month && date.day() == *day)
        .map(|(_, _, name, public)| Observance {
            name,
            public: *public,
        })
        .collect();
    let offset = (date - easter(date.year())).whole_days();
    found.extend(
        MOVABLE
            .iter()
            .filter(|(days, ..)| *days == offset)
            .map(|(_, name, public)| Observance {
                name,
                public: *public,
            }),
    );
    found.sort_by_key(|observance| !observance.public);
    found
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sun {
    Times {
        rise: OffsetDateTime,
        set: OffsetDateTime,
    },
    /// The sun stays above the horizon all day.
    PolarDay,
    /// The sun stays below the horizon all day.
    PolarNight,
}

impl Sun {
    pub fn day_length(self) -> Duration {
        match self {
            Self::Times { rise, set } => set - rise,
            Self::PolarDay => Duration::DAY,
            Self::PolarNight => Duration::ZERO,
        }
    }
}

const UNIX_EPOCH_JULIAN: f64 = 2440587.5;
const J2000: f64 = 2451545.;

/// Sunrise and sunset for a local date, from the sunrise equation with standard
/// refraction (-0.833°). Accurate to about a minute at populated latitudes.
pub fn sun(date: Date, latitude: f64, longitude: f64, offset: UtcOffset) -> Sun {
    let midnight = date.midnight().assume_offset(offset).unix_timestamp() as f64;
    // The local date's noon, as days since J2000 at the observer's longitude.
    let noon = (midnight + 43_200.) / 86_400. + UNIX_EPOCH_JULIAN;
    let n = (noon - J2000 + 0.0008).round();
    let mean_noon = n - longitude / 360.;
    let anomaly = (357.5291 + 0.985_600_28 * mean_noon)
        .rem_euclid(360.)
        .to_radians();
    let center =
        1.9148 * anomaly.sin() + 0.02 * (2. * anomaly).sin() + 0.0003 * (3. * anomaly).sin();
    let ecliptic = (anomaly.to_degrees() + center + 180. + 102.9372)
        .rem_euclid(360.)
        .to_radians();
    let transit = J2000 + mean_noon + 0.0053 * anomaly.sin() - 0.0069 * (2. * ecliptic).sin();
    let declination = (ecliptic.sin() * 23.4397_f64.to_radians().sin()).asin();
    let latitude = latitude.to_radians();
    let cos_hour = ((-0.833_f64).to_radians().sin() - latitude.sin() * declination.sin())
        / (latitude.cos() * declination.cos());
    if cos_hour > 1. {
        return Sun::PolarNight;
    }
    if cos_hour < -1. {
        return Sun::PolarDay;
    }
    let hour = cos_hour.acos().to_degrees() / 360.;
    let at = |julian: f64| {
        let seconds = ((julian - UNIX_EPOCH_JULIAN) * 86_400.).round() as i64;
        OffsetDateTime::from_unix_timestamp(seconds)
            .unwrap_or(OffsetDateTime::UNIX_EPOCH)
            .to_offset(offset)
    };
    Sun::Times {
        rise: at(transit - hour),
        set: at(transit + hour),
    }
}

/// The eight conventional phases, in order from the new moon.
pub const MOON_PHASES: [&str; 8] = [
    "new",
    "waxing-crescent",
    "first-quarter",
    "waxing-gibbous",
    "full",
    "waning-gibbous",
    "last-quarter",
    "waning-crescent",
];

const SYNODIC_MONTH: f64 = 29.530_588_853;
/// The new moon of 6 January 2000, 18:14 UTC.
const KNOWN_NEW_MOON: f64 = 2_451_550.259_7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    /// An index into `MOON_PHASES`.
    pub phase: usize,
    /// The lit fraction of the disk, 0 to 1.
    pub illumination: f64,
}

/// The moon's mean phase, which can differ from exact ephemerides by up to a day.
pub fn moon(now: OffsetDateTime) -> Moon {
    let julian = now.unix_timestamp() as f64 / 86_400. + UNIX_EPOCH_JULIAN;
    let age = ((julian - KNOWN_NEW_MOON) / SYNODIC_MONTH).rem_euclid(1.);
    Moon {
        phase: (age * 8. + 0.5) as usize % 8,
        illumination: (1. - (age * std::f64::consts::TAU).cos()) / 2.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u8, day: u8) -> Date {
        Date::from_calendar_date(year, Month::try_from(month).unwrap(), day).unwrap()
    }

    fn hours(hours: i8) -> UtcOffset {
        UtcOffset::from_hms(hours, 0, 0).unwrap()
    }

    fn utc(date: Date, hour: u8, minute: u8) -> OffsetDateTime {
        date.with_hms(hour, minute, 0).unwrap().assume_utc()
    }

    #[test]
    fn every_day_of_a_leap_year_has_name_days() {
        let mut date = day(2028, 1, 1);
        while date.year() == 2028 {
            let names = name_days(date).unwrap_or_else(|| panic!("{date} has no name days"));
            assert!(!names.trim().is_empty(), "{date}");
            date = date.next_day().unwrap();
        }
        assert_eq!(name_days(day(2026, 12, 1)), Some("Natalii, Eligiusza"));
        assert_eq!(name_days(day(2026, 1, 1)), Some("Mieczysława, Mieszka"));
    }

    #[test]
    fn easter_and_movable_feasts_follow_the_gregorian_computus() {
        for (year, easter_day) in [
            (2024, day(2024, 3, 31)),
            (2025, day(2025, 4, 20)),
            (2026, day(2026, 4, 5)),
            (2027, day(2027, 3, 28)),
            (2038, day(2038, 4, 25)),
        ] {
            assert_eq!(easter(year), easter_day);
        }
        let names = |day| {
            observances(day)
                .into_iter()
                .map(|o| (o.name, o.public))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(day(2026, 4, 6)), [("Poniedziałek Wielkanocny", true)]);
        assert_eq!(names(day(2026, 6, 4)), [("Boże Ciało", true)]);
        assert_eq!(names(day(2026, 2, 12)), [("Tłusty czwartek", false)]);
        assert_eq!(names(day(2026, 12, 24)), [("Wigilia", true)]);
        assert_eq!(names(day(2026, 12, 6)), [("Mikołajki", false)]);
        assert!(observances(day(2026, 12, 1)).is_empty());
    }

    fn minutes(time: OffsetDateTime) -> i64 {
        i64::from(time.hour()) * 60 + i64::from(time.minute())
    }

    #[test]
    fn sunrise_and_sunset_match_published_times_for_warsaw() {
        // Warsaw, published civil times rounded to the minute.
        let (lat, lon) = (52.2297, 21.0122);
        for (date, offset, rise, set) in [
            (day(2026, 12, 1), hours(1), 7 * 60 + 22, 15 * 60 + 27),
            (day(2026, 6, 21), hours(2), 4 * 60 + 14, 21 * 60 + 1),
        ] {
            let Sun::Times { rise: r, set: s } = sun(date, lat, lon, offset) else {
                panic!("{date} has a sunrise in Warsaw");
            };
            assert_eq!(r.date(), date);
            assert!((minutes(r) - rise).abs() <= 3, "{date} rise {r}");
            assert!((minutes(s) - set).abs() <= 3, "{date} set {s}");
        }
        let short = sun(day(2026, 12, 21), lat, lon, hours(1)).day_length();
        let long = sun(day(2026, 6, 21), lat, lon, hours(2)).day_length();
        assert!(short < Duration::hours(8) && long > Duration::hours(16));
    }

    #[test]
    fn polar_latitudes_report_midnight_sun_and_polar_night() {
        // Tromsø.
        assert_eq!(sun(day(2026, 6, 21), 69.65, 18.96, hours(2)), Sun::PolarDay);
        assert_eq!(
            sun(day(2026, 12, 21), 69.65, 18.96, hours(1)),
            Sun::PolarNight
        );
    }

    #[test]
    fn moon_phases_match_known_new_and_full_moons() {
        // The total solar eclipse of 8 April 2024 happened at new moon.
        let new = moon(utc(day(2024, 4, 8), 18, 0));
        assert_eq!(MOON_PHASES[new.phase], "new");
        assert!(new.illumination < 0.02);
        // Full moon of 23 April 2024, 23:49 UTC.
        let full = moon(utc(day(2024, 4, 23), 23, 0));
        assert_eq!(MOON_PHASES[full.phase], "full");
        assert!(full.illumination > 0.98);
        // A week after new moon is the first quarter.
        let quarter = moon(utc(day(2024, 4, 15), 18, 0));
        assert_eq!(MOON_PHASES[quarter.phase], "first-quarter");
    }
}
