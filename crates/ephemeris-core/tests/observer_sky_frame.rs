// The contents of this file are subject to the Common Public Attribution License Version 1.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at https://opensource.org/license/CPAL-1.0.
// Original VirgoStars-Ephemeris code, Copyright (c) 2026 Cesare-ml and contributors.
// Modification (2026-12-02): test the house-independent observer sky frame.

use virgostars_ephemeris_core::calendar::{Calendar, TimeScale};
use virgostars_ephemeris_core::calendar_decimal_hours::{julday_f64, DecimalHourDateTime};
use virgostars_ephemeris_core::historical_orientation::{
    experimental_house_angles, experimental_observer_sky_frame,
};
use virgostars_ephemeris_core::horizon::{
    equatorial_to_horizontal, local_apparent_sidereal_deg, observer_sky_frame, HorizonError,
};
use virgostars_ephemeris_core::house_angles::{house_angles, HouseAnglesError};

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} vs {expected}"
    );
}
fn angle_near(actual: f64, expected: f64, tolerance: f64) {
    near(
        (actual - expected + 180.0).rem_euclid(360.0) - 180.0,
        0.0,
        tolerance,
    );
}

#[test]
fn frame_agrees_with_existing_house_context_where_defined() {
    for (ut1, tt) in [(2_451_545.0, 2_451_545.0), (2_460_000.0, 2_460_000.0008)] {
        for lon in [-180.0, -30.0, 0.0, 45.0, 180.0] {
            let frame = observer_sky_frame(ut1, tt, lon).unwrap();
            assert!((0.0..360.0).contains(&frame.armc_deg));
            for lat in [-89.999, -75.0, 0.0, 75.0, 89.999] {
                let old = house_angles(ut1, tt, lat, lon).unwrap();
                angle_near(frame.armc_deg, old.armc_deg, 1e-12);
                near(frame.true_obliquity_deg, old.true_obliquity_deg, 1e-12);
            }
            angle_near(
                local_apparent_sidereal_deg(ut1, tt, lon).unwrap(),
                frame.armc_deg,
                1e-12,
            );
        }
    }
}

#[test]
fn j2000_uses_independent_usno_sidereal_reference_and_wraps_longitude() {
    // USNO approximate GMST formula gives 18.697375 h at J2000 UT1, i.e.
    // 280.460625°. GAST differs by the equation of equinoxes, so the wide
    // 0.05° tolerance tests the epoch and units without claiming precision.
    // https://aa.usno.navy.mil/faq/GAST
    let zero = observer_sky_frame(2_451_545.0, 2_451_545.0, 0.0).unwrap();
    angle_near(zero.armc_deg, 280.460625, 0.05);
    near(zero.true_obliquity_deg, 23.4372, 0.001);
    let east = observer_sky_frame(2_451_545.0, 2_451_545.0, 45.0).unwrap();
    angle_near(east.armc_deg, zero.armc_deg + 45.0, 1e-12);
    angle_near(
        observer_sky_frame(2_451_545.0, 2_451_545.0, -360.0)
            .unwrap()
            .armc_deg,
        zero.armc_deg,
        1e-12,
    );
}

#[test]
fn exact_poles_match_independent_horizontal_geometry_and_local_meridian() {
    // From USNO sin(h)=sin(phi)sin(dec)+cos(phi)cos(dec)cos(H):
    // at N h=dec, at S h=-dec; azimuth is referenced to the chosen meridian.
    // https://aa.usno.navy.mil/faq/alt_az
    let frame = observer_sky_frame(2_451_545.0, 2_451_545.0, 0.0).unwrap();
    let rotated = observer_sky_frame(2_451_545.0, 2_451_545.0, 45.0).unwrap();
    for (lat, expected_alt, expected_az, rotated_az) in
        [(90.0, 23.5, 180.0, 225.0), (-90.0, -23.5, 0.0, 315.0)]
    {
        let at_pole = equatorial_to_horizontal(frame.armc_deg, 23.5, frame.armc_deg, lat).unwrap();
        near(at_pole.true_altitude_deg, expected_alt, 1e-12);
        angle_near(at_pole.azimuth_north_east_deg, expected_az, 1e-12);
        let at_rotated =
            equatorial_to_horizontal(frame.armc_deg, 23.5, rotated.armc_deg, lat).unwrap();
        near(at_rotated.true_altitude_deg, expected_alt, 1e-12);
        angle_near(at_rotated.azimuth_north_east_deg, rotated_az, 1e-12);
        let near_pole = equatorial_to_horizontal(
            frame.armc_deg,
            23.5,
            frame.armc_deg,
            lat.signum() * 89.999999,
        )
        .unwrap();
        near(near_pole.true_altitude_deg, at_pole.true_altitude_deg, 2e-6);
        angle_near(
            near_pole.azimuth_north_east_deg,
            at_pole.azimuth_north_east_deg,
            1e-8,
        );
    }
}

#[test]
fn invalid_longitudes_and_epochs_fail_and_legacy_errors_are_preserved() {
    for longitude in [f64::NAN, f64::INFINITY, 360.01, -360.01] {
        assert_eq!(
            observer_sky_frame(2_451_545.0, 2_451_545.0, longitude),
            Err(HorizonError::InvalidSite)
        );
        assert_eq!(
            local_apparent_sidereal_deg(2_451_545.0, 2_451_545.0, longitude),
            Err(HorizonError::HouseAngles(HouseAnglesError::InvalidSite))
        );
    }
    assert!(matches!(
        observer_sky_frame(2_300_000.0, 2_300_000.0, 0.0),
        Err(HorizonError::Orientation(_))
    ));
    assert!(matches!(
        local_apparent_sidereal_deg(2_300_000.0, 2_300_000.0, 0.0),
        Err(HorizonError::HouseAngles(HouseAnglesError::Orientation(_)))
    ));
}

#[test]
fn experimental_historical_frame_matches_existing_path_and_works_at_exact_poles() {
    // Sampled historical model comparisons only: this is not a long-term
    // accuracy guarantee or an independent validation of its extrapolation.
    for (year, delta) in [
        (-12999, 8.247982728695737),
        (0, 0.12212644332679122),
        (2000, 0.0007403796199061666),
        (3999, 0.15087310111040808),
    ] {
        let ut1 = julday_f64(
            DecimalHourDateTime {
                year,
                month: 7,
                day: 1,
                decimal_hour: 12.0,
                scale: TimeScale::Ut1,
            },
            Calendar::ProlepticGregorian,
        )
        .unwrap();
        let tt = ut1 + delta;
        for lon in [-180.0, 0.0, 45.0, 180.0] {
            let frame = experimental_observer_sky_frame(ut1, tt, lon).unwrap();
            assert!((0.0..360.0).contains(&frame.armc_deg));
            assert!(frame.true_obliquity_deg.is_finite());
            for lat in [-89.999, -75.0, 0.0, 75.0, 89.999] {
                let houses = experimental_house_angles(ut1, tt, lat, lon).unwrap();
                angle_near(frame.armc_deg, houses.armc_deg, 1e-12);
                near(frame.true_obliquity_deg, houses.true_obliquity_deg, 1e-12);
            }
            for (lat, expected_alt, expected_az) in [(90.0, 23.5, 180.0), (-90.0, -23.5, 0.0)] {
                let pole =
                    equatorial_to_horizontal(frame.armc_deg, 23.5, frame.armc_deg, lat).unwrap();
                near(pole.true_altitude_deg, expected_alt, 1e-12);
                angle_near(pole.azimuth_north_east_deg, expected_az, 1e-12);
                assert!(experimental_house_angles(ut1, tt, lat, lon).is_err());
            }
            let rotated = experimental_observer_sky_frame(
                ut1,
                tt,
                lon + if lon < 180.0 { 45.0 } else { -45.0 },
            )
            .unwrap();
            let step = if lon < 180.0 { 45.0 } else { -45.0 };
            angle_near(rotated.armc_deg, frame.armc_deg + step, 1e-12);
        }
    }
    for lon in [f64::NAN, f64::INFINITY, 361.0, -361.0] {
        assert_eq!(
            experimental_observer_sky_frame(2_451_545.0, 2_451_545.0, lon),
            Err(HorizonError::InvalidSite)
        );
    }
    assert!(matches!(
        experimental_observer_sky_frame(f64::NAN, 2_451_545.0, 0.0),
        Err(HorizonError::Orientation(_))
    ));
}
