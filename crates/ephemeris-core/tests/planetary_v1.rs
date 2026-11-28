// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): exercise the v1 contract with caller-supplied DE441.
use virgostars_ephemeris_core::calendar::{Calendar, TimeScale};
use virgostars_ephemeris_core::calendar_decimal_hours::{julday_f64, DecimalHourDateTime};
use virgostars_ephemeris_core::de441::{Body, De441};
use virgostars_ephemeris_core::mvp_planets::{planets_ut1, PlanetaryTime};
use virgostars_ephemeris_core::planetary_v1::{calculate_ut1, ErrorKind, Ut1Time, PLANETS};

#[test]
#[ignore = "requires a full classic DE441 file in DE441_PATH"]
fn v1_preserves_the_shared_core_and_explicit_time_at_full_range_boundaries() {
    let mut eph = De441::open(std::env::var_os("DE441_PATH").expect("DE441_PATH required"))
        .expect("classic DE441 required");
    let start_of = |year| {
        julday_f64(
            DecimalHourDateTime {
                year,
                month: 1,
                day: 1,
                decimal_hour: 0.0,
                scale: TimeScale::Ut1,
            },
            Calendar::ProlepticGregorian,
        )
        .unwrap()
    };
    let start = start_of(-12999);
    let end = start_of(4000);
    let time = |jd_ut1| Ut1Time {
        jd_ut1,
        delta_t_seconds: 0.0,
        uncertainty_seconds: 2.0,
        source: "synthetic test",
    };
    for jd_ut1 in [start, 2_451_545.0, end.next_down()] {
        let v1 = calculate_ut1(&mut eph, &PLANETS, time(jd_ut1)).unwrap();
        let reference = planets_ut1(
            &mut eph,
            &PLANETS,
            PlanetaryTime {
                jd_ut1,
                delta_t_seconds: 0.0,
                uncertainty_seconds: 2.0,
                source: "synthetic test",
            },
        )
        .unwrap();
        assert_eq!(v1.epoch.jd_ut1, jd_ut1);
        assert_eq!(v1.epoch.jd_tt, reference.epoch.jd_tt);
        assert_eq!(v1.epoch.jd_tdb, reference.epoch.jd_tdb.0);
        assert_eq!(v1.epoch.delta_t_source, "synthetic test");
        assert_eq!(v1.epoch.uncertainty_seconds, 2.0);
        assert_eq!(v1.positions.len(), PLANETS.len());
        for (position, expected) in v1.positions.iter().zip(&reference.positions) {
            assert_eq!(position.target, expected.body);
            assert_eq!(
                position.ecliptic_longitude_deg,
                expected.rates.base.longitude_deg
            );
            assert_eq!(
                position.ecliptic_latitude_deg,
                expected.rates.base.latitude_deg
            );
            assert_eq!(position.distance_au, expected.rates.base.distance_au);
            assert_eq!(
                position.right_ascension_deg,
                expected.equatorial.right_ascension_deg
            );
            assert_eq!(
                position.declination_deg,
                expected.equatorial.declination_deg
            );
            assert_eq!(
                position.compatibility_longitude_deg_per_tdb_day,
                expected.rates.longitude_deg_per_tdb_day
            );
            assert_eq!(
                position.compatibility_latitude_deg_per_tdb_day,
                expected.rates.latitude_deg_per_tdb_day
            );
            assert_eq!(
                position.compatibility_distance_au_per_tdb_day,
                expected.rates.radial_au_per_tdb_day
            );
            assert_eq!(
                position.radial_correction_applied,
                expected.rates.radial_correction_applied
            );
        }
    }
    assert_eq!(
        calculate_ut1(&mut eph, &PLANETS, time(end))
            .unwrap_err()
            .kind(),
        ErrorKind::OutOfRange
    );
    assert_eq!(
        calculate_ut1(&mut eph, &[Body::Sun, Body::Sun], time(2_451_545.0))
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidTargets
    );
    assert_eq!(
        calculate_ut1(
            &mut eph,
            &[Body::Sun],
            Ut1Time {
                source: " ",
                ..time(2_451_545.0)
            }
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidSource
    );
    assert_eq!(
        calculate_ut1(
            &mut eph,
            &[Body::Sun],
            Ut1Time {
                uncertainty_seconds: -1.0,
                ..time(2_451_545.0)
            }
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidTime
    );
}
