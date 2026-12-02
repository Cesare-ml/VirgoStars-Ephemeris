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
// Modification (2026-12-02): add fixed-declination perpetual-visibility boundaries.

//! Geometric boundaries of the circumpolar regions for a fixed observer latitude.
//!
//! The boundaries are constant-declination circles tangent to the ideal
//! horizontal plane. They describe a fixed-declination direction through one
//! rotation, not real rise/set events or actual object visibility. They use no
//! time, ephemeris, refraction, terrain, parallax, horizon dip or proper motion.
//! At exact geographic poles both boundaries coincide with the horizon; the
//! local azimuth origin then depends on the caller's conventional meridian.
//!
//! The limiting declinations follow from the independent USNO formula
//! `sin(h) = sin(phi) sin(delta) + cos(phi) cos(delta) cos(H)`:
//! <https://aa.usno.navy.mil/faq/alt_az>. At equality the limiting direction
//! touches the horizon and is not strictly always above/below it.

use crate::horizon::equatorial_to_horizontal;
use crate::twilight::HorizontalDirection;

pub const PROVENANCE: &str = "fixed_declination_perpetual_visibility_v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerpetualVisibilityKind {
    Appearance,
    Occultation,
}
impl PerpetualVisibilityKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Appearance => "perpetual_appearance",
            Self::Occultation => "perpetual_occultation",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerpetualGeometry {
    Circle,
    Point,
    CoincidentHorizon,
}
impl PerpetualGeometry {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Point => "point",
            Self::CoincidentHorizon => "coincident_horizon",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PerpetualVisibilityCircle {
    pub kind: PerpetualVisibilityKind,
    pub geometry: PerpetualGeometry,
    /// Boundary declination in the observer's equatorial frame, in degrees.
    pub declination_deg: f64,
    /// Local geometric directions, azimuth measured north through east.
    pub points: Vec<HorizontalDirection>,
    pub provenance: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerpetualVisibilityError {
    InvalidLatitude,
}
impl std::fmt::Display for PerpetualVisibilityError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "invalid observer latitude")
    }
}
impl std::error::Error for PerpetualVisibilityError {}

/// Boundary circles of the strictly always-above and always-below regions.
///
/// Latitude is north-positive in [-90,90] degrees. Circle results contain 181
/// samples from 0 to 360 degrees in 2-degree steps and have coincident end
/// directions. At latitude zero the regions have zero area: the two boundaries
/// degenerate to points, represented once each, with appearance assigned by
/// convention to the north celestial pole. At either exact geographic pole the
/// boundaries coincide with the geometric horizon; both are returned and marked
/// `CoincidentHorizon` so a consumer can explain and deduplicate them visually.
/// Angles at zenith/nadir are convention-dependent; compare vectors there.
pub fn perpetual_visibility_circles(
    latitude_deg: f64,
) -> Result<[PerpetualVisibilityCircle; 2], PerpetualVisibilityError> {
    if !latitude_deg.is_finite() || latitude_deg.abs() > 90.0 {
        return Err(PerpetualVisibilityError::InvalidLatitude);
    }
    let sign = if latitude_deg < 0.0 { -1.0 } else { 1.0 };
    let boundary = sign * (90.0 - latitude_deg.abs());
    let geometry = if latitude_deg == 0.0 {
        PerpetualGeometry::Point
    } else if latitude_deg.abs() == 90.0 {
        PerpetualGeometry::CoincidentHorizon
    } else {
        PerpetualGeometry::Circle
    };
    Ok([
        (PerpetualVisibilityKind::Appearance, boundary),
        (PerpetualVisibilityKind::Occultation, -boundary),
    ]
    .map(|(kind, declination_deg)| {
        let points = match geometry {
            PerpetualGeometry::Point => vec![HorizontalDirection {
                altitude_deg: 0.0,
                azimuth_north_east_deg: if declination_deg > 0.0 { 0.0 } else { 180.0 },
            }],
            PerpetualGeometry::CoincidentHorizon => (0..=180)
                .map(|i| HorizontalDirection {
                    altitude_deg: 0.0,
                    azimuth_north_east_deg: f64::from(i * 2),
                })
                .collect(),
            PerpetualGeometry::Circle => (0..=180)
                .map(|i| {
                    // Set RA=0 and advance local hour angle; no time is implied.
                    let horizontal = equatorial_to_horizontal(
                        0.0,
                        declination_deg,
                        f64::from(i * 2),
                        latitude_deg,
                    )
                    .expect("finite validated latitude and boundary");
                    let altitude = horizontal.true_altitude_deg;
                    HorizontalDirection {
                        altitude_deg: if altitude.abs() < 1e-12 {
                            0.0
                        } else {
                            altitude
                        },
                        azimuth_north_east_deg: horizontal.azimuth_north_east_deg,
                    }
                })
                .collect(),
        };
        PerpetualVisibilityCircle {
            kind,
            geometry,
            declination_deg,
            points,
            provenance: PROVENANCE,
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol, "{a} differs from {b}");
    }
    fn vector(point: HorizontalDirection) -> [f64; 3] {
        let az = point.azimuth_north_east_deg.to_radians();
        let alt = point.altitude_deg.to_radians();
        [alt.cos() * az.cos(), alt.cos() * az.sin(), alt.sin()]
    }

    #[test]
    fn midlatitude_boundaries_touch_horizon_and_separate_caps() {
        // USNO altitude equation gives φ=45°, δ=+45° -> altitude range
        // [0°,90°], and δ=−45° -> [−90°,0°]; swapped in the south.
        for lat in [45.0_f64, -45.0] {
            let [above, below] = perpetual_visibility_circles(lat).unwrap();
            assert_eq!(above.kind.as_str(), "perpetual_appearance");
            assert_eq!(below.kind.as_str(), "perpetual_occultation");
            assert_eq!(above.geometry, PerpetualGeometry::Circle);
            assert_eq!(below.geometry, PerpetualGeometry::Circle);
            near(above.declination_deg, lat, 1e-12);
            near(below.declination_deg, -lat, 1e-12);
            for (circle, min, max) in [(&above, 0.0, 90.0), (&below, -90.0, 0.0)] {
                assert_eq!(circle.points.len(), 181);
                let first = vector(circle.points[0]);
                let last = vector(circle.points[180]);
                for (a, b) in first.into_iter().zip(last) {
                    near(a, b, 1e-12);
                }
                let lo = circle
                    .points
                    .iter()
                    .map(|p| p.altitude_deg)
                    .fold(f64::INFINITY, f64::min);
                let hi = circle
                    .points
                    .iter()
                    .map(|p| p.altitude_deg)
                    .fold(f64::NEG_INFINITY, f64::max);
                near(lo, min, 1e-8);
                near(hi, max, 1e-8);
                assert_eq!(circle.provenance, PROVENANCE);
            }
        }
    }

    #[test]
    fn samples_match_independent_cartesian_vectors_and_hemispheres() {
        // Compute north/east/up directly from the independent spherical formula;
        // avoid comparing azimuth when a direction is at zenith or nadir.
        for lat in [
            -89.999_999_f64,
            -75.0,
            -23.5,
            -0.000_001,
            0.000_001,
            23.5,
            75.0,
            89.999_999,
        ] {
            let phi = lat.to_radians();
            for circle in perpetual_visibility_circles(lat).unwrap() {
                let dec = circle.declination_deg.to_radians();
                for (i, p) in circle.points.iter().enumerate() {
                    let h = (i as f64 * 2.0).to_radians();
                    let expected = [
                        dec.sin() * phi.cos() - dec.cos() * phi.sin() * h.cos(),
                        -dec.cos() * h.sin(),
                        phi.sin() * dec.sin() + phi.cos() * dec.cos() * h.cos(),
                    ];
                    for (actual, target) in vector(*p).into_iter().zip(expected) {
                        near(actual, target, 1e-8);
                    }
                    match circle.kind {
                        PerpetualVisibilityKind::Appearance => assert!(p.altitude_deg >= -1e-10),
                        PerpetualVisibilityKind::Occultation => assert!(p.altitude_deg <= 1e-10),
                    }
                }
            }
        }
    }

    #[test]
    fn opposite_latitudes_mirror_vectors_and_beyond_limit_are_strict() {
        for lat in [1.0_f64, 23.5, 45.0, 75.0, 89.0] {
            let north = perpetual_visibility_circles(lat).unwrap();
            let south = perpetual_visibility_circles(-lat).unwrap();
            for (a, b) in north.iter().zip(south.iter()) {
                for (p, q) in a.points.iter().zip(b.points.iter()) {
                    let [n, e, u] = vector(*p);
                    let [sn, se, su] = vector(*q);
                    near(n, -sn, 1e-10);
                    near(e, se, 1e-10);
                    near(u, su, 1e-10);
                }
            }
            // Inside the cap, minimum sin(altitude) is positive; in the
            // opposite cap the maximum is negative. Equality is tangency.
            let phi = lat.to_radians();
            let inside = (north[0].declination_deg + 0.5).to_radians();
            assert!(phi.sin() * inside.sin() - phi.cos() * inside.cos() > 0.0);
            let outside = (-north[0].declination_deg - 0.5).to_radians();
            assert!(phi.sin() * outside.sin() + phi.cos() * outside.cos() < 0.0);
        }
    }

    #[test]
    fn equator_is_two_points_and_exact_poles_coincide_on_horizon() {
        let [north, south] = perpetual_visibility_circles(0.0).unwrap();
        assert_eq!(north.geometry, PerpetualGeometry::Point);
        assert_eq!(south.geometry, PerpetualGeometry::Point);
        assert_eq!(north.declination_deg, 90.0);
        assert_eq!(south.declination_deg, -90.0);
        assert_eq!(north.points.len(), 1);
        assert_eq!(south.points.len(), 1);
        near(north.points[0].azimuth_north_east_deg, 0.0, 0.0);
        near(south.points[0].azimuth_north_east_deg, 180.0, 0.0);
        for lat in [-90.0, 90.0] {
            let [a, b] = perpetual_visibility_circles(lat).unwrap();
            assert_eq!(a.geometry, PerpetualGeometry::CoincidentHorizon);
            assert_eq!(a.geometry.as_str(), "coincident_horizon");
            assert_eq!(a.geometry, b.geometry);
            assert_eq!(a.declination_deg, 0.0);
            assert_eq!(b.declination_deg, 0.0);
            assert_eq!(a.points, b.points);
            assert_eq!(a.points.len(), 181);
            assert!(a.points.iter().all(|p| p.altitude_deg == 0.0));
            near(a.points[180].azimuth_north_east_deg, 360.0, 0.0);
        }
    }

    #[test]
    fn invalid_latitudes_are_rejected() {
        for lat in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            90.000_001,
            -90.000_001,
        ] {
            assert_eq!(
                perpetual_visibility_circles(lat),
                Err(PerpetualVisibilityError::InvalidLatitude)
            );
        }
    }
}
