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

//! A lunar eclipse as seen at one instant, from one place.
//!
//! The shadow magnitudes do not depend on the place (the Moon is in the Earth's shadow for
//! everybody at once); only the Moon's height and azimuth do. They use the topocentric
//! direction of the Moon and the refraction of the extended model at 10 °C and the standard
//! pressure of the place's height, as for [`crate::solar_local`].

use crate::eclipse::{shadow_state, EclipseError, MOON_RADIUS_KM};
use crate::horizon::{
    equatorial_to_horizontal, estimated_pressure_hpa, extended_true_to_apparent,
    local_apparent_sidereal_deg, STANDARD_LAPSE_RATE,
};
use crate::solar_local::{place_vector, Place, Sample};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LunarPhase {
    None,
    Penumbral,
    Partial,
    Total,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarAttributes {
    pub phase: LunarPhase,
    /// Fraction of the Moon's diameter inside the umbra (negative when outside it).
    pub umbral_magnitude: f64,
    pub penumbral_magnitude: f64,
    /// Angle between the Moon and the point opposite the Sun, degrees (geocentric).
    pub opposition_distance_deg: f64,
    pub azimuth_south_deg: f64,
    pub true_altitude_deg: f64,
    pub apparent_altitude_deg: f64,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The circumstances of a lunar eclipse at one instant, seen from `place`.
pub fn lunar_attributes<E>(
    sample: &Sample,
    ut_jd: f64,
    place: &Place,
) -> Result<LunarAttributes, EclipseError<E>> {
    if !place.latitude_deg.is_finite()
        || place.latitude_deg.abs() >= 90.0
        || !place.longitude_deg_east.is_finite()
        || !place.height_m.is_finite()
    {
        return Err(EclipseError::NonFinite);
    }
    let state = shadow_state(&sample.bodies);
    let umbral = (state.umbra_radius + MOON_RADIUS_KM - state.rho) / (2.0 * MOON_RADIUS_KM);
    let penumbral = (state.penumbra_radius + MOON_RADIUS_KM - state.rho) / (2.0 * MOON_RADIUS_KM);
    let phase = if umbral >= 1.0 {
        LunarPhase::Total
    } else if umbral > 0.0 {
        LunarPhase::Partial
    } else if penumbral > 0.0 {
        LunarPhase::Penumbral
    } else {
        LunarPhase::None
    };
    let (moon, sun) = (sample.bodies.moon_km, sample.bodies.sun_km);
    let opposition = (-dot(moon, sun) / (dot(moon, moon) * dot(sun, sun)).sqrt())
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();
    let armc = local_apparent_sidereal_deg(ut_jd, sample.tt_jd, place.longitude_deg_east)
        .map_err(|_| EclipseError::NonFinite)?;
    let o = place_vector(place, armc).map_err(|()| EclipseError::NonFinite)?;
    let v = [moon[0] - o[0], moon[1] - o[1], moon[2] - o[2]];
    let distance = dot(v, v).sqrt();
    let ra = v[1].atan2(v[0]).to_degrees().rem_euclid(360.0);
    let dec = (v[2] / distance).asin().to_degrees();
    let h = equatorial_to_horizontal(ra, dec, armc, place.latitude_deg)
        .map_err(|_| EclipseError::NonFinite)?;
    let refracted = extended_true_to_apparent(
        h.true_altitude_deg,
        place.height_m,
        estimated_pressure_hpa(place.height_m),
        10.0,
        STANDARD_LAPSE_RATE,
    );
    Ok(LunarAttributes {
        phase,
        umbral_magnitude: umbral,
        penumbral_magnitude: penumbral,
        opposition_distance_deg: opposition,
        azimuth_south_deg: (h.azimuth_north_east_deg + 180.0).rem_euclid(360.0),
        true_altitude_deg: h.true_altitude_deg,
        apparent_altitude_deg: refracted.apparent_altitude_deg,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eclipse::SunMoon;
    use std::convert::Infallible;

    const T0: f64 = 2_451_545.0;

    fn sample(offset_km: f64) -> Sample {
        Sample {
            bodies: SunMoon {
                sun_km: [149_597_870.7, 0.0, 0.0],
                moon_km: [-384_400.0, 0.0, offset_km],
            },
            tt_jd: T0,
        }
    }

    const PLACE: Place = Place {
        latitude_deg: 41.9,
        longitude_deg_east: 12.5,
        height_m: 0.0,
    };

    #[test]
    fn the_phase_follows_the_distance_from_the_axis() {
        for (offset, phase) in [
            (0.0, LunarPhase::Total),
            (4_500.0, LunarPhase::Partial),
            (7_500.0, LunarPhase::Penumbral),
            (20_000.0, LunarPhase::None),
        ] {
            let a = lunar_attributes::<Infallible>(&sample(offset), T0, &PLACE).unwrap();
            assert_eq!(a.phase, phase, "offset {offset}");
            assert!(a.penumbral_magnitude > a.umbral_magnitude);
            let angle = (offset / 384_400.0_f64).atan().to_degrees();
            assert!((a.opposition_distance_deg - angle).abs() < 1e-9);
        }
    }

    #[test]
    fn magnitudes_do_not_depend_on_the_place_but_the_height_does() {
        let here = lunar_attributes::<Infallible>(&sample(2_000.0), T0, &PLACE).unwrap();
        let south = Place {
            latitude_deg: -33.9,
            ..PLACE
        };
        let there = lunar_attributes::<Infallible>(&sample(2_000.0), T0, &south).unwrap();
        assert_eq!(here.umbral_magnitude, there.umbral_magnitude);
        assert_ne!(here.true_altitude_deg, there.true_altitude_deg);
    }
}
