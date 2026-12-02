// The contents of this file are subject to the Common Public Attribution License Version 1.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at https://opensource.org/license/CPAL-1.0. The License is based on the Mozilla Public License Version 1.1 but Sections 14 and 15 have been added to cover use of software over a computer network and provide for limited attribution for the Original Developer. In addition, Exhibit A has been modified to be consistent with Exhibit B.
//
// Software distributed under the License is distributed on an "AS IS" basis, WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for the specific language governing rights and limitations under the License.
//
// The Original Code is the original VirgoStars-Ephemeris source code released under CPAL-1.0 by the Initial Developer, excluding third-party programs, data, and other materials licensed separately.
//
// The Original Developer is the Initial Developer.
//
// The Initial Developer of the Original Code is Cesare-ml (VirgoStars project). All portions of the code written by Cesare-ml are Copyright (c) 2026 Cesare-ml. All Rights Reserved.
//
// Contributors retain applicable rights in their own contributions under the terms of this License.
//
// [NOTE: The text of this Exhibit A may differ slightly from the text of the notices in the Source Code files of the Original Code. You should use the text of this Exhibit A rather than the text found in the Original Code Source Code for Your Modifications.]
// Modification (2026-12-02): add the approximate fixed-declination solar diurnal arc.

//! An approximate *geometric construction*, not an ephemeris or event solver.
//!
//! From the supplied Sun direction at the instant and observer's latitude we
//! derive its topocentric declination in the local horizontal frame, freeze it,
//! and draw the part of its daily small circle at or above the ideal geometric
//! horizontal plane. The direction must use the same local frame and observer
//! as the display. No refraction, terrain, horizon dip, apparent solar radius,
//! variation of declination or parallax, UT1, time or event calculation is made.
//! Consequently the curve is not a prediction of true rise/set, or of actual
//! illumination or visibility. At a geographic pole the local north convention
//! must be consistent between the caller's direction and the renderer.
//!
//! The altitude formula is documented independently by the US Naval Observatory:
//! <https://aa.usno.navy.mil/faq/alt_az>. Sampling uses increments no larger
//! than 2 degrees of hour angle, with an exact sampled current direction when
//! the given Sun is above the horizon. A bounded 1e-12 tolerance on sin(altitude)
//! treats numerical contact with the horizon as a grazing state.

use crate::horizon::{equatorial_to_horizontal, horizontal_to_equatorial};
use crate::twilight::HorizontalDirection;

const EPS: f64 = 1e-12;
const MAX_HOUR_STEP_DEG: f64 = 2.0;
pub const PROVENANCE: &str = "fixed_topocentric_declination_horizontal_v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolarDiurnalStatus {
    CrossesHorizon,
    AlwaysAbove,
    AlwaysBelow,
    GrazingHorizon,
}
impl SolarDiurnalStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CrossesHorizon => "crosses_horizon",
            Self::AlwaysAbove => "always_above",
            Self::AlwaysBelow => "always_below",
            Self::GrazingHorizon => "grazing_horizon",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolarGrazingKind {
    /// The maximum altitude only touches the horizon: no positive-altitude arc.
    Upper,
    /// The minimum altitude touches the horizon: otherwise the full circle is above.
    Lower,
    /// The entire circle lies on the horizon, e.g. a pole at equinox.
    Coincident,
}
impl SolarGrazingKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Upper => "upper",
            Self::Lower => "lower",
            Self::Coincident => "coincident",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SolarDiurnalArc {
    pub status: SolarDiurnalStatus,
    pub grazing_kind: Option<SolarGrazingKind>,
    /// Topocentric declination inferred from the current direction and then frozen.
    pub declination_deg: f64,
    /// Observer-local horizontal directions, with azimuth measured north through east.
    pub points: Vec<HorizontalDirection>,
    pub provenance: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolarDiurnalArcError {
    InvalidInput,
}
impl std::fmt::Display for SolarDiurnalArcError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "invalid solar diurnal input")
    }
}
impl std::error::Error for SolarDiurnalArcError {}

/// Approximate visible part of a frozen-declination solar diurnal circle.
///
/// Latitude and geometric altitude are in degrees in [-90,90]; azimuth is
/// north-through-east in [0,360]. A full circle has at most 182 samples,
/// including a current direction if it is in the positive-altitude portion.
/// Zenith/nadir use an arbitrary finite azimuth (the direction is unchanged).
pub fn solar_diurnal_arc(
    latitude_deg: f64,
    sun_altitude_deg: f64,
    sun_azimuth_north_east_deg: f64,
) -> Result<SolarDiurnalArc, SolarDiurnalArcError> {
    if ![latitude_deg, sun_altitude_deg, sun_azimuth_north_east_deg]
        .iter()
        .all(|v| v.is_finite())
        || latitude_deg.abs() > 90.0
        || sun_altitude_deg.abs() > 90.0
        || !(0.0..=360.0).contains(&sun_azimuth_north_east_deg)
    {
        return Err(SolarDiurnalArcError::InvalidInput);
    }
    // ARMC=0 is only a coordinate convention to recover declination and hour
    // angle from the input direction. It does not represent a time or longitude.
    let (ra, declination_deg) = horizontal_to_equatorial(
        sun_azimuth_north_east_deg,
        sun_altitude_deg,
        0.0,
        latitude_deg,
    )
    .map_err(|_| SolarDiurnalArcError::InvalidInput)?;
    let current_hour_deg = (-ra + 180.0).rem_euclid(360.0) - 180.0;
    let (lat, dec) = (latitude_deg.to_radians(), declination_deg.to_radians());
    let base = lat.sin() * dec.sin();
    let amplitude = lat.cos().max(0.0) * dec.cos().max(0.0);
    let upper = base + amplitude;
    let lower = base - amplitude;
    let (status, grazing_kind, limit_deg) = if upper < -EPS {
        (SolarDiurnalStatus::AlwaysBelow, None, None)
    } else if lower > EPS {
        (SolarDiurnalStatus::AlwaysAbove, None, Some(180.0))
    } else if amplitude <= EPS && upper.abs() <= EPS && lower.abs() <= EPS {
        (
            SolarDiurnalStatus::GrazingHorizon,
            Some(SolarGrazingKind::Coincident),
            None,
        )
    } else if upper.abs() <= EPS {
        (
            SolarDiurnalStatus::GrazingHorizon,
            Some(SolarGrazingKind::Upper),
            None,
        )
    } else if lower.abs() <= EPS {
        (
            SolarDiurnalStatus::GrazingHorizon,
            Some(SolarGrazingKind::Lower),
            Some(180.0),
        )
    } else {
        let half = (-base / amplitude).clamp(-1.0, 1.0).acos().to_degrees();
        (SolarDiurnalStatus::CrossesHorizon, None, Some(half))
    };

    let mut points = Vec::new();
    if let Some(limit) = limit_deg {
        let count = (2.0 * limit / MAX_HOUR_STEP_DEG).ceil().max(1.0) as usize;
        let mut hours: Vec<f64> = (0..=count)
            .map(|i| -limit + 2.0 * limit * i as f64 / count as f64)
            .collect();
        if sun_altitude_deg >= 0.0
            && current_hour_deg >= -limit - 1e-10
            && current_hour_deg <= limit + 1e-10
        {
            // Avoid adding an essentially duplicate sample at a boundary/grid point.
            if !hours.iter().any(|h| (h - current_hour_deg).abs() < 1e-10) {
                hours.push(current_hour_deg.clamp(-limit, limit));
                hours.sort_by(f64::total_cmp);
            }
        }
        points.reserve(hours.len());
        for hour in hours {
            let horizontal = equatorial_to_horizontal(0.0, declination_deg, hour, latitude_deg)
                .map_err(|_| SolarDiurnalArcError::InvalidInput)?;
            // Roundoff at a computed horizon crossing can be slightly negative.
            let altitude = horizontal.true_altitude_deg.max(0.0);
            let azimuth = if (90.0 - altitude).abs() < 1e-10 {
                0.0
            } else {
                horizontal.azimuth_north_east_deg
            };
            points.push(HorizontalDirection {
                altitude_deg: altitude,
                azimuth_north_east_deg: azimuth,
            });
        }
    }
    Ok(SolarDiurnalArc {
        status,
        grazing_kind,
        declination_deg,
        points,
        provenance: PROVENANCE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tolerance: f64) {
        assert!((a - b).abs() <= tolerance, "{a} differs from {b}");
    }
    fn vec(point: HorizontalDirection) -> [f64; 3] {
        let a = point.altitude_deg.to_radians();
        let z = point.azimuth_north_east_deg.to_radians();
        [a.cos() * z.sin(), a.sin(), -a.cos() * z.cos()]
    }
    fn separation(a: HorizontalDirection, b: HorizontalDirection) -> f64 {
        let x = vec(a);
        let y = vec(b);
        ((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2) + (x[2] - y[2]).powi(2)).sqrt()
    }
    fn check_points(arc: &SolarDiurnalArc) {
        assert!(arc.points.len() <= 182);
        for point in &arc.points {
            assert!(point.altitude_deg.is_finite() && (0.0..=90.0).contains(&point.altitude_deg));
            assert!(
                point.azimuth_north_east_deg.is_finite()
                    && (0.0..360.0).contains(&point.azimuth_north_east_deg)
            );
        }
        // Two degree hour-angle spacing implies a unit-sphere chord <= 2 sin(1°).
        for pair in arc.points.windows(2) {
            assert!(separation(pair[0], pair[1]) <= 2.0 * 1.0_f64.to_radians().sin() + 1e-10);
        }
    }

    #[test]
    fn equinox_crossings_and_zenith_are_continuous_in_vectors() {
        // USNO formula: equator, equinox, upper culmination at zenith.
        let arc = solar_diurnal_arc(0.0, 90.0, 0.0).unwrap();
        assert_eq!(arc.status, SolarDiurnalStatus::CrossesHorizon);
        assert_eq!(arc.grazing_kind, None);
        near(arc.declination_deg, 0.0, 1e-12);
        near(arc.points.first().unwrap().altitude_deg, 0.0, 1e-12);
        near(
            arc.points.first().unwrap().azimuth_north_east_deg,
            90.0,
            1e-12,
        );
        near(arc.points.last().unwrap().altitude_deg, 0.0, 1e-12);
        near(
            arc.points.last().unwrap().azimuth_north_east_deg,
            270.0,
            1e-12,
        );
        assert!(arc
            .points
            .iter()
            .any(|point| point.altitude_deg > 89.999999));
        check_points(&arc);
    }

    #[test]
    fn midlatitude_marker_is_on_arc_and_crossings_on_ideal_horizon() {
        // Synthetic fixed direction, deliberately between 2° hour-angle samples.
        let sun = HorizontalDirection {
            altitude_deg: 23.45,
            azimuth_north_east_deg: 117.2,
        };
        let arc = solar_diurnal_arc(41.893, sun.altitude_deg, sun.azimuth_north_east_deg).unwrap();
        assert_eq!(arc.status, SolarDiurnalStatus::CrossesHorizon);
        assert_eq!(arc.provenance, PROVENANCE);
        assert!(arc.points.iter().any(|p| separation(*p, sun) < 1e-12));
        near(arc.points.first().unwrap().altitude_deg, 0.0, 1e-10);
        near(arc.points.last().unwrap().altitude_deg, 0.0, 1e-10);
        check_points(&arc);
    }

    #[test]
    fn polar_day_and_night_have_explicit_states_in_both_hemispheres() {
        // Independent USNO formula fixtures: lat ±75°, declination ±23.5°.
        // Upper culmination is 38.5°; lower culmination is 8.5°.
        for (lat, az) in [(75.0, 180.0), (-75.0, 0.0)] {
            let arc = solar_diurnal_arc(lat, 38.5, az).unwrap();
            assert_eq!(arc.status, SolarDiurnalStatus::AlwaysAbove);
            assert!(separation(*arc.points.first().unwrap(), *arc.points.last().unwrap()) < 1e-12);
            near(
                arc.points
                    .iter()
                    .map(|p| p.altitude_deg)
                    .fold(f64::INFINITY, f64::min),
                8.5,
                1e-10,
            );
            near(
                arc.points
                    .iter()
                    .map(|p| p.altitude_deg)
                    .fold(f64::NEG_INFINITY, f64::max),
                38.5,
                1e-10,
            );
            check_points(&arc);
        }
        for (lat, az) in [(75.0, 180.0), (-75.0, 0.0)] {
            let arc = solar_diurnal_arc(lat, -8.5, az).unwrap();
            assert_eq!(arc.status, SolarDiurnalStatus::AlwaysBelow);
            assert!(arc.points.is_empty());
        }
        for lat in [-90.0, 90.0] {
            let summer = solar_diurnal_arc(lat, 23.5, 90.0).unwrap();
            assert_eq!(summer.status, SolarDiurnalStatus::AlwaysAbove);
            for p in &summer.points {
                near(p.altitude_deg, 23.5, 1e-10);
            }
            check_points(&summer);
            let winter = solar_diurnal_arc(lat, -23.5, 90.0).unwrap();
            assert_eq!(winter.status, SolarDiurnalStatus::AlwaysBelow);
            assert!(winter.points.is_empty());
        }
    }

    #[test]
    fn three_distinct_horizon_grazing_cases_are_not_predicted_events() {
        let upper = solar_diurnal_arc(70.0, 0.0, 180.0).unwrap();
        assert_eq!(upper.status, SolarDiurnalStatus::GrazingHorizon);
        assert_eq!(upper.grazing_kind, Some(SolarGrazingKind::Upper));
        assert!(upper.points.is_empty());
        let lower = solar_diurnal_arc(70.0, 0.0, 0.0).unwrap();
        assert_eq!(lower.status, SolarDiurnalStatus::GrazingHorizon);
        assert_eq!(lower.grazing_kind, Some(SolarGrazingKind::Lower));
        near(lower.points.first().unwrap().altitude_deg, 0.0, 1e-10);
        assert!(
            separation(
                *lower.points.first().unwrap(),
                *lower.points.last().unwrap()
            ) < 1e-12
        );
        check_points(&lower);
        for lat in [-90.0, 90.0] {
            let coincident = solar_diurnal_arc(lat, 0.0, 90.0).unwrap();
            assert_eq!(coincident.status, SolarDiurnalStatus::GrazingHorizon);
            assert_eq!(coincident.grazing_kind, Some(SolarGrazingKind::Coincident));
            assert!(coincident.points.is_empty());
        }
    }

    #[test]
    fn validates_inputs_and_handles_vertical_directions_without_nan() {
        for (lat, alt, az) in [
            (91.0, 0.0, 0.0),
            (0.0, -91.0, 0.0),
            (0.0, 0.0, 361.0),
            (f64::NAN, 0.0, 0.0),
            (0.0, f64::INFINITY, 0.0),
        ] {
            assert_eq!(
                solar_diurnal_arc(lat, alt, az),
                Err(SolarDiurnalArcError::InvalidInput)
            );
        }
        for lat in [-90.0, -45.0, 0.0, 45.0, 90.0] {
            for alt in [-90.0, 90.0] {
                let arc = solar_diurnal_arc(lat, alt, 123.0).unwrap();
                assert!(arc.declination_deg.is_finite());
                check_points(&arc);
            }
        }
    }
}
