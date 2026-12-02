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
// Modification (2026-12-02): add fixed geometric twilight altitude circles.

//! Observer-local geometric altitude circles at the three twilight thresholds.
//!
//! The US Naval Observatory defines civil, nautical, and astronomical twilight
//! limits by the **geometric** depression of the centre of the Sun, at 6, 12,
//! and 18 degrees below a horizontal plane respectively:
//! <https://aa.usno.navy.mil/faq/RST_defs>.
//!
//! These circles contain directions, not solar positions or event times. They
//! exist independently of date and latitude, including polar observers, even
//! when no solar crossing occurs. No ephemeris, time scale, atmospheric
//! refraction, horizon dip, terrain, or illumination model is involved.

/// A geometric direction in the local horizontal frame, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalDirection {
    /// Geometric altitude relative to the observer's horizontal plane.
    pub altitude_deg: f64,
    /// Azimuth eastward from north. Both 0 and 360 degrees denote north.
    pub azimuth_north_east_deg: f64,
}

/// Convention for the limiting geometric altitude of the Sun's centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwilightKind {
    Civil,
    Nautical,
    Astronomical,
}

impl TwilightKind {
    /// Stable, language-neutral identifier for this geometric limit.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Civil => "civil",
            Self::Nautical => "nautical",
            Self::Astronomical => "astronomical",
        }
    }
}

/// A sampled circle of fixed geometric altitude in local horizontal coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct TwilightCircle {
    pub kind: TwilightKind,
    /// Altitude of each sample in degrees, negative below the ideal horizon.
    pub altitude_deg: f64,
    /// Azimuth-ordered samples from north through east and back to north.
    pub points: Vec<HorizontalDirection>,
    /// Versioned description of the geometry, not an ephemeris provider ID.
    pub provenance: &'static str,
}

/// Construct the three fixed geometric twilight altitude circles.
///
/// Returns civil, nautical, then astronomical, with azimuth sampled at
/// exact two-degree intervals including both 0° and 360° for a closed line.
/// Altitudes and azimuths are geometric, not apparent. The local horizontal
/// frame is centered on the observer, with azimuth north through east; at an
/// exact geographic pole the caller must supply a consistent local north
/// convention when relating these directions to any other frame.
pub fn twilight_altitude_circles() -> [TwilightCircle; 3] {
    [
        (TwilightKind::Civil, -6.0),
        (TwilightKind::Nautical, -12.0),
        (TwilightKind::Astronomical, -18.0),
    ]
    .map(|(kind, altitude_deg)| TwilightCircle {
        kind,
        altitude_deg,
        points: (0..=180)
            .map(|i| HorizontalDirection {
                altitude_deg,
                azimuth_north_east_deg: f64::from(i * 2),
            })
            .collect(),
        provenance: "horizontal_geometric_v1",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circles_match_official_geometric_limits_and_have_closed_cardinals() {
        // USNO definitions are independent of any ephemeris calculation.
        let expected = [
            (TwilightKind::Civil, "civil", -6.0),
            (TwilightKind::Nautical, "nautical", -12.0),
            (TwilightKind::Astronomical, "astronomical", -18.0),
        ];
        for (circle, (kind, id, altitude)) in twilight_altitude_circles().iter().zip(expected) {
            assert_eq!(circle.kind, kind);
            assert_eq!(circle.kind.as_str(), id);
            assert_eq!(circle.altitude_deg, altitude);
            assert_eq!(circle.provenance, "horizontal_geometric_v1");
            assert_eq!(circle.points.len(), 181);
            for (i, p) in circle.points.iter().enumerate() {
                assert!(p.altitude_deg.is_finite() && p.azimuth_north_east_deg.is_finite());
                assert_eq!(p.altitude_deg, altitude);
                assert_eq!(p.azimuth_north_east_deg, i as f64 * 2.0);
            }
            for (i, azimuth) in [
                (0, 0.0),
                (45, 90.0),
                (90, 180.0),
                (135, 270.0),
                (180, 360.0),
            ] {
                assert_eq!(circle.points[i].azimuth_north_east_deg, azimuth);
            }
        }
    }

    #[test]
    fn circle_coordinates_match_independent_cartesian_reference() {
        // Expected vertical and horizontal components, independently tabulated
        // for the USNO altitude limits. This tests geometry, not solar events.
        let reference = [
            (-0.104_528_463_267_653_47_f64, 0.994_521_895_368_273_3_f64),
            (-0.207_911_690_817_759_31_f64, 0.978_147_600_733_805_7_f64),
            (-0.309_016_994_374_947_4_f64, 0.951_056_516_295_153_5_f64),
        ];
        for (circle, (expected_up, expected_horizontal)) in
            twilight_altitude_circles().iter().zip(reference)
        {
            let mut first: Option<(f64, f64, f64)> = None;
            for p in &circle.points {
                let azimuth = p.azimuth_north_east_deg.to_radians();
                let altitude = p.altitude_deg.to_radians();
                let east = altitude.cos() * azimuth.sin();
                let north = altitude.cos() * azimuth.cos();
                let up = altitude.sin();
                assert!((up - expected_up).abs() < 1e-14);
                assert!((east.hypot(north) - expected_horizontal).abs() < 1e-14);
                assert!((east.hypot(north).hypot(up) - 1.0).abs() < 1e-14);
                assert!(
                    (up.atan2(east.hypot(north)).to_degrees() - circle.altitude_deg).abs() < 1e-12
                );
                if let Some((e, n, u)) = first {
                    if p.azimuth_north_east_deg == 360.0 {
                        assert!((east - e).abs() < 1e-14);
                        assert!((north - n).abs() < 1e-14);
                        assert!((up - u).abs() < 1e-14);
                    }
                } else {
                    first = Some((east, north, up));
                }
            }
        }
    }
}
