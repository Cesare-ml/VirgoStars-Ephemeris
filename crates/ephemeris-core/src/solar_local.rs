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

//! Solar eclipses as seen from one place on the Earth, and the place of the greatest eclipse.
//!
//! Like the global module this one has no ephemeris: the caller supplies, for a UT Julian
//! date, the apparent geocentric Sun and Moon (km, true equator of date) and the TT of that
//! instant.
//!
//! # Definitions
//!
//! The observer is on the WGS84 ellipsoid; his position (rotated by the local apparent
//! sidereal time) is subtracted from the geocentric vectors, so everything below is
//! topocentric. With `r☉`, `r☾` the angular radii (`asin(R/distance)`) and `d` the angular
//! separation of the centres:
//!
//! * **magnitude** (`diameter_fraction`) = `(r☉ + r☾ − d)/(2 r☉)`: the part of the Sun's
//!   diameter that is covered, above 1 when the eclipse is total;
//! * **obscuration** = the part of the Sun's *disc area* covered (the area of the lens of two
//!   circles; `(r☾/r☉)²` when one disc contains the other);
//! * **core shadow** = the diameter in km of the umbra (negative) or antumbra (positive) at the
//!   point of the globe under the axis;
//! * azimuth (from the south toward the west) and altitude of the Sun's centre, with the
//!   refraction of the extended model at 10 °C and the standard pressure of the place's height.
//!
//! The circumstances are meaningful only while the Sun is above the horizon; the caller
//! decides what to do with `apparent_altitude_deg`.

use crate::eclipse::{EclipseError, SunMoon, MOON_RADIUS_KM, SUN_RADIUS_KM};
use crate::horizon::{
    equatorial_to_horizontal, estimated_pressure_hpa, extended_true_to_apparent,
    local_apparent_sidereal_deg, STANDARD_LAPSE_RATE,
};
use crate::solar_eclipse::{
    axis_entries, ground_point, min_over_globe, semi_minor_km, shadow, umbra_margin, EQUATORIAL_KM,
};
use crate::wgs84_ecef::wgs84_geodetic_to_ecef;

/// Sun and Moon at one instant, with the TT needed for the sidereal time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub bodies: SunMoon,
    pub tt_jd: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub latitude_deg: f64,
    pub longitude_deg_east: f64,
    pub height_m: f64,
}

/// What the place sees at the instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalKind {
    /// The discs do not overlap.
    None,
    Partial,
    /// The Moon is wholly inside the Sun's disc.
    Annular,
    /// The Moon covers the Sun's disc completely.
    Total,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarAttributes {
    pub kind: LocalKind,
    /// The shadow axis pierces the globe at this instant (anywhere, not only here).
    pub axis_pierces_globe: bool,
    pub diameter_fraction: f64,
    pub moon_sun_diameter_ratio: f64,
    pub obscuration: f64,
    pub core_shadow_km: f64,
    pub separation_deg: f64,
    pub azimuth_south_deg: f64,
    pub true_altitude_deg: f64,
    pub apparent_altitude_deg: f64,
    pub sun_angular_radius_deg: f64,
    pub moon_angular_radius_deg: f64,
}

type V3 = [f64; 3];
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Area of the Sun's disc covered by the Moon's, as a fraction of the Sun's disc.
fn obscuration(rs: f64, rm: f64, d: f64) -> f64 {
    if d >= rs + rm {
        return 0.0;
    }
    if d <= (rs - rm).abs() {
        return (rm / rs).powi(2);
    }
    let a = rs
        * rs
        * ((d * d + rs * rs - rm * rm) / (2.0 * d * rs))
            .clamp(-1.0, 1.0)
            .acos()
        + rm * rm
            * ((d * d + rm * rm - rs * rs) / (2.0 * d * rm))
                .clamp(-1.0, 1.0)
                .acos()
        - 0.5
            * ((-d + rs + rm) * (d + rs - rm) * (d - rs + rm) * (d + rs + rm))
                .max(0.0)
                .sqrt();
    a / (std::f64::consts::PI * rs * rs)
}

/// Position of a place in the true equator of date, km.
pub(crate) fn place_vector(place: &Place, armc_deg: f64) -> Result<V3, ()> {
    let ecef = wgs84_geodetic_to_ecef(0.0, place.latitude_deg.to_radians(), place.height_m)
        .map_err(|_| ())?;
    let (s, c) = armc_deg.to_radians().sin_cos();
    Ok([
        ecef.x_m / 1000.0 * c,
        ecef.x_m / 1000.0 * s,
        ecef.z_m / 1000.0,
    ])
}

/// The topocentric circumstances of the eclipse at `place` for one instant.
pub fn solar_attributes<E>(
    sample: &Sample,
    ut_jd: f64,
    place: &Place,
) -> Result<SolarAttributes, EclipseError<E>> {
    if !place.latitude_deg.is_finite()
        || place.latitude_deg.abs() >= 90.0
        || !place.longitude_deg_east.is_finite()
        || !place.height_m.is_finite()
    {
        return Err(EclipseError::NonFinite);
    }
    let armc = local_apparent_sidereal_deg(ut_jd, sample.tt_jd, place.longitude_deg_east)
        .map_err(|_| EclipseError::NonFinite)?;
    let o = place_vector(place, armc).map_err(|()| EclipseError::NonFinite)?;
    let s = sub(sample.bodies.sun_km, o);
    let m = sub(sample.bodies.moon_km, o);
    let (ds, dm) = (norm(s), norm(m));
    let rs = (SUN_RADIUS_KM / ds).asin();
    let rm = (MOON_RADIUS_KM / dm).asin();
    let d = (dot(s, m) / (ds * dm)).clamp(-1.0, 1.0).acos();
    let diameter_fraction = (rs + rm - d) / (2.0 * rs);
    let sh = shadow(&sample.bodies);
    let z_ground = dot(ground_point(&sh), sh.u);
    let tan_f2 = sh.tan_f2;
    let radius = (z_ground - sh.z_umbra_apex) * tan_f2;
    // negative diameter: umbra (the apex is beyond the ground); positive: antumbra
    let core_shadow_km = if radius >= 0.0 {
        -2.0 * radius
    } else {
        2.0 * -radius
    };
    let ra = s[1].atan2(s[0]).to_degrees().rem_euclid(360.0);
    let dec = (s[2] / ds).asin().to_degrees();
    let h = equatorial_to_horizontal(ra, dec, armc, place.latitude_deg)
        .map_err(|_| EclipseError::NonFinite)?;
    let refracted = extended_true_to_apparent(
        h.true_altitude_deg,
        place.height_m,
        estimated_pressure_hpa(place.height_m),
        10.0,
        STANDARD_LAPSE_RATE,
    );
    let kind = if d >= rs + rm {
        LocalKind::None
    } else if rm >= rs && d <= rm - rs {
        LocalKind::Total
    } else if rm < rs && d <= rs - rm {
        LocalKind::Annular
    } else {
        LocalKind::Partial
    };
    Ok(SolarAttributes {
        kind,
        axis_pierces_globe: axis_entries(&sh).is_some(),
        diameter_fraction,
        moon_sun_diameter_ratio: rm / rs,
        obscuration: obscuration(rs, rm, d),
        core_shadow_km,
        separation_deg: d.to_degrees(),
        azimuth_south_deg: (h.azimuth_north_east_deg + 180.0).rem_euclid(360.0),
        true_altitude_deg: h.true_altitude_deg,
        apparent_altitude_deg: refracted.apparent_altitude_deg,
        sun_angular_radius_deg: rs.to_degrees(),
        moon_angular_radius_deg: rm.to_degrees(),
    })
}

/// Where the shadow axis meets (or comes nearest to) the globe at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundPoint {
    pub longitude_deg_east: f64,
    pub latitude_deg: f64,
    /// The axis actually pierces the globe here.
    pub central: bool,
    /// The umbra or antumbra touches the globe (always true when central).
    pub umbra_touches_globe: bool,
    /// When it touches: the umbra (total) rather than the antumbra (annular) reaches the surface.
    pub umbra_is_total: bool,
}

pub fn shadow_ground_point<E>(sample: &Sample, ut_jd: f64) -> Result<GroundPoint, EclipseError<E>> {
    let sh = shadow(&sample.bodies);
    let p = ground_point(&sh);
    let gast = local_apparent_sidereal_deg(ut_jd, sample.tt_jd, 0.0)
        .map_err(|_| EclipseError::NonFinite)?;
    let lon = (p[1].atan2(p[0]).to_degrees() - gast + 540.0).rem_euclid(360.0) - 180.0;
    let (a, b) = (EQUATORIAL_KM, semi_minor_km());
    let lat = (p[2] * a * a)
        .atan2((p[0] * p[0] + p[1] * p[1]).sqrt() * b * b)
        .to_degrees();
    Ok(GroundPoint {
        longitude_deg_east: lon,
        latitude_deg: lat,
        central: axis_entries(&sh).is_some(),
        umbra_touches_globe: umbra_margin(&sh) < 0.0,
        umbra_is_total: {
            let near = min_over_globe(&sh, -sh.tan_f2) + sh.z_umbra_apex * sh.tan_f2;
            let far = min_over_globe(&sh, sh.tan_f2) - sh.z_umbra_apex * sh.tan_f2;
            near <= far
        },
    })
}

// ---------------------------------------------------------------- local contacts

use crate::eclipse::{bisect, minimize};
use crate::solar_eclipse::next_solar_eclipse;

/// The eclipse of one place: contacts, maximum and the circumstances at the maximum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalSolarEclipse {
    /// Instant of the smallest separation of the centres.
    pub maximum_ut: f64,
    /// First contact (the Moon's limb touches the Sun's), always present.
    pub first_contact_ut: f64,
    /// Second and third contact (the start and end of totality or annularity), if any.
    pub second_contact_ut: Option<f64>,
    pub third_contact_ut: Option<f64>,
    pub fourth_contact_ut: f64,
    pub at_maximum: SolarAttributes,
    /// Apparent altitude of the Sun's centre at each contact, in the order first, second, third, fourth.
    pub contact_altitudes_deg: [Option<f64>; 4],
    /// When the Sun is below the horizon at the maximum but above it at the first or the last
    /// contact: the instant it crosses the horizon during the eclipse, and whether it is rising.
    pub horizon_crossing: Option<(f64, bool)>,
}

fn separation_margins<E, F>(
    positions: &mut F,
    place: &Place,
    t: f64,
) -> Result<(f64, f64, f64), EclipseError<E>>
where
    F: FnMut(f64) -> Result<Sample, E>,
{
    let sample = positions(t).map_err(EclipseError::Position)?;
    let a = solar_attributes::<E>(&sample, t, place)?;
    let (rs, rm, d) = (
        a.sun_angular_radius_deg,
        a.moon_angular_radius_deg,
        a.separation_deg,
    );
    Ok((d, d - (rs + rm), d - (rs - rm).abs()))
}

/// The local circumstances of one global eclipse, if the place sees any part of it.
pub fn local_circumstances<E, F>(
    positions: &mut F,
    place: &Place,
    partial_begin_ut: f64,
    partial_end_ut: f64,
) -> Result<Option<LocalSolarEclipse>, EclipseError<E>>
where
    F: FnMut(f64) -> Result<Sample, E>,
{
    let (lo, hi) = (partial_begin_ut - 0.01, partial_end_ut + 0.01);
    const STEPS: usize = 96;
    let step = (hi - lo) / STEPS as f64;
    let mut best = (lo, f64::INFINITY);
    for i in 0..=STEPS {
        let t = lo + step * i as f64;
        let d = separation_margins(positions, place, t)?.0;
        if d < best.1 {
            best = (t, d);
        }
    }
    let (a, b) = ((best.0 - step).max(lo), (best.0 + step).min(hi));
    let mut sep = |t: f64| separation_margins(positions, place, t).map(|m| m.0);
    let (t_max, _) = minimize(&mut sep, a, b)?;
    let (_, f1, f2) = separation_margins(positions, place, t_max)?;
    if f1 >= 0.0 {
        return Ok(None);
    }
    let mut outer = |t: f64| separation_margins(positions, place, t).map(|m| m.1);
    let first = if outer(lo)? > 0.0 {
        bisect(&mut outer, lo, t_max)?
    } else {
        lo
    };
    let fourth = if outer(hi)? > 0.0 {
        bisect(&mut outer, hi, t_max)?
    } else {
        hi
    };
    let (mut second, mut third) = (None, None);
    if f2 < 0.0 {
        let mut inner = |t: f64| separation_margins(positions, place, t).map(|m| m.2);
        second = Some(bisect(&mut inner, first, t_max)?);
        third = Some(bisect(&mut inner, fourth, t_max)?);
    }
    let sample = positions(t_max).map_err(EclipseError::Position)?;
    let at_maximum = solar_attributes::<E>(&sample, t_max, place)?;
    let mut altitude = |t: f64| -> Result<f64, EclipseError<E>> {
        let s = positions(t).map_err(EclipseError::Position)?;
        Ok(solar_attributes::<E>(&s, t, place)?.apparent_altitude_deg)
    };
    let contact_altitudes_deg = [
        Some(altitude(first)?),
        match second {
            Some(t) => Some(altitude(t)?),
            None => None,
        },
        match third {
            Some(t) => Some(altitude(t)?),
            None => None,
        },
        Some(altitude(fourth)?),
    ];
    let mut horizon_crossing = None;
    if at_maximum.apparent_altitude_deg <= 0.0 {
        let visible_first = contact_altitudes_deg[0].is_some_and(|a| a > 0.0);
        let visible_last = contact_altitudes_deg[3].is_some_and(|a| a > 0.0);
        if visible_first || visible_last {
            let mut alt = altitude;
            let outside = if visible_first { first } else { fourth };
            let t = bisect(&mut alt, outside, t_max)?;
            horizon_crossing = Some((t, !visible_first));
        }
    }
    Ok(Some(LocalSolarEclipse {
        maximum_ut: t_max,
        first_contact_ut: first,
        second_contact_ut: second,
        third_contact_ut: third,
        fourth_contact_ut: fourth,
        at_maximum,
        contact_altitudes_deg,
        horizon_crossing,
    }))
}

/// The next (or previous) solar eclipse of which the place sees at least a partial phase
/// with the Sun's lower limb above the horizon at the maximum or at a contact.
pub fn next_local_solar_eclipse<E, F>(
    mut positions: F,
    place: &Place,
    start_ut_jd: f64,
    backward: bool,
) -> Result<LocalSolarEclipse, EclipseError<E>>
where
    F: FnMut(f64) -> Result<Sample, E>,
{
    let mut cursor = start_ut_jd;
    for _ in 0..40 {
        let global =
            next_solar_eclipse(|t| positions(t).map(|s| s.bodies), cursor, 400.0, backward)?;
        if let Some(local) = local_circumstances(
            &mut positions,
            place,
            global.partial_begin_ut,
            global.partial_end_ut,
        )? {
            // "Seen" means that the Sun's whole disc is above the horizon (lower limb up) at
            // the maximum or at a contact, as the reference decides it; otherwise skip it.
            let radius = local.at_maximum.sun_angular_radius_deg;
            let up = local.at_maximum.apparent_altitude_deg > radius
                || local
                    .contact_altitudes_deg
                    .iter()
                    .flatten()
                    .any(|&a| a > radius);
            if up {
                return Ok(local);
            }
        }
        cursor = global.maximum_ut + if backward { -20.0 } else { 20.0 };
    }
    Err(EclipseError::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    const AU_KM: f64 = 149_597_870.7;
    const T0: f64 = 2_451_545.0;
    /// Moon distance, and its speed across the Sun-Earth line, km/day.
    const MOON_KM: f64 = 360_000.0;
    const KM_PER_DAY: f64 = 86_400.0;

    /// The Sun on the equator at right ascension 0, the Moon in front of it moving
    /// eastward and passing `impact` km north of the line at `T0`.
    fn synthetic(impact: f64) -> impl FnMut(f64) -> Result<Sample, Infallible> {
        move |t| {
            Ok(Sample {
                bodies: SunMoon {
                    sun_km: [AU_KM, 0.0, 0.0],
                    moon_km: [MOON_KM, (t - T0) * KM_PER_DAY, impact],
                },
                tt_jd: t,
            })
        }
    }

    /// The place on the equator under the Sun at `T0`.
    fn subsolar() -> Place {
        let gast = local_apparent_sidereal_deg(T0, T0, 0.0).unwrap();
        Place {
            latitude_deg: 0.0,
            longitude_deg_east: (-gast + 540.0).rem_euclid(360.0) - 180.0,
            height_m: 0.0,
        }
    }

    #[test]
    fn under_a_central_total_eclipse_the_contacts_nest() {
        let e = next_local_solar_eclipse(synthetic(0.0), &subsolar(), T0 - 2.0, false).unwrap();
        let a = e.at_maximum;
        assert_eq!(a.kind, LocalKind::Total);
        assert!(a.diameter_fraction > 1.0 && a.obscuration > 1.0);
        assert!(a.core_shadow_km < 0.0, "umbra: negative diameter");
        assert!(a.apparent_altitude_deg > 80.0);
        let (c2, c3) = (e.second_contact_ut.unwrap(), e.third_contact_ut.unwrap());
        assert!(e.first_contact_ut < c2 && c2 < e.maximum_ut);
        assert!(e.maximum_ut < c3 && c3 < e.fourth_contact_ut);
        assert!(e.horizon_crossing.is_none());
    }

    #[test]
    fn a_pass_to_one_side_is_partial_and_far_away_places_see_nothing() {
        let e = next_local_solar_eclipse(synthetic(2_000.0), &subsolar(), T0 - 2.0, false).unwrap();
        assert_eq!(e.at_maximum.kind, LocalKind::Partial);
        assert!(e.second_contact_ut.is_none() && e.third_contact_ut.is_none());
        let f = e.at_maximum.diameter_fraction;
        assert!(f > 0.0 && f < 1.0 && e.at_maximum.obscuration < f + 0.2);
        // The antipode of the subsolar place never has the Sun up.
        let night = Place {
            longitude_deg_east: (subsolar().longitude_deg_east + 360.0).rem_euclid(360.0) - 180.0,
            ..subsolar()
        };
        assert_eq!(
            next_local_solar_eclipse(synthetic(0.0), &night, T0 - 2.0, false),
            Err(EclipseError::NotFound)
        );
    }

    #[test]
    fn the_ground_point_of_a_central_axis_is_under_the_sun() {
        let mut source = synthetic(0.0);
        let sample = source(T0).unwrap();
        let g = shadow_ground_point::<Infallible>(&sample, T0).unwrap();
        assert!(g.central && g.umbra_touches_globe && g.umbra_is_total);
        assert!(g.latitude_deg.abs() < 1e-6);
        assert!((g.longitude_deg_east - subsolar().longitude_deg_east).abs() < 1e-6);
    }

    #[test]
    fn obscuration_is_the_lens_of_two_discs() {
        assert_eq!(obscuration(1.0, 1.0, 2.5), 0.0);
        assert!((obscuration(1.0, 1.0, 0.0) - 1.0).abs() < 1e-12);
        assert!((obscuration(1.0, 0.5, 0.1) - 0.25).abs() < 1e-12);
        // Two equal discs one radius apart overlap by 2/3 - sqrt(3)/(2 pi) of a disc.
        let want = 2.0 / 3.0 - 3.0_f64.sqrt() / (2.0 * std::f64::consts::PI);
        assert!((obscuration(1.0, 1.0, 1.0) - want).abs() < 1e-12);
    }

    #[test]
    fn invalid_places_are_refused() {
        let mut source = synthetic(0.0);
        let sample = source(T0).unwrap();
        let bad = Place {
            latitude_deg: 90.0,
            ..subsolar()
        };
        assert_eq!(
            solar_attributes::<Infallible>(&sample, T0, &bad),
            Err(EclipseError::NonFinite)
        );
    }
}
