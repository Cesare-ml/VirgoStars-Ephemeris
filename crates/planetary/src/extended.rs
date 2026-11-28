// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): expose explicitly modelled modern-epoch targets.
//! Modern-epoch extension of the planetary interface. These positions use the
//! true ecliptic/equator of date, not the planetary v1 mixed ecliptic. Lunar
//! points are mathematical points; Chiron and stars have different correction
//! pipelines. See `docs/PLANETARY_EXTENDED_V1.md` before combining results.

use std::{
    error::Error,
    fmt,
    io::{Read, Seek},
    path::Path,
};

use virgostars_ephemeris_core::{
    apparent_ecliptic_of_date::{
        geocentric_apparent_six_fields_many_with_options, small_body_apparent_six_fields,
        ApparentFrame, ApparentOptions,
    },
    de441::{Body, De441},
    explicit_delta_t::ut1_to_tdb_with_explicit_delta_t,
    fixed_star::{calculate_star_with_solar_deflection, StellarSolarDeflection},
    lunar_points::lunar_point_with_provider,
    spk_type21::SmallBodySpk,
};

use crate::{Ut1Time, PLANETS};
pub use virgostars_ephemeris_core::{
    de441::JulianDateTdb, fixed_star::FixedStarCatalogEntry, lunar_points::LunarPoint,
};

pub const LUNAR_POINTS: [LunarPoint; 4] = [
    LunarPoint::MeanNode,
    LunarPoint::TrueNode,
    LunarPoint::MeanApogee,
    LunarPoint::OsculatingApogee,
];
const CHIRON_NAIF_ID: i32 = 20_002_060;
const MAX_SPK_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Epoch {
    pub jd_ut1: f64,
    pub jd_tt: f64,
    pub jd_tdb: f64,
    pub delta_t_seconds: f64,
    pub uncertainty_seconds: f64,
    pub delta_t_source: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Coordinates {
    pub longitude_deg: f64,
    pub latitude_deg: f64,
    pub distance_au: f64,
    pub longitude_rate_deg_per_tdb_day: f64,
    pub latitude_rate_deg_per_tdb_day: f64,
    pub distance_rate_au_per_tdb_day: f64,
}

#[derive(Clone, Debug)]
pub struct LunarPosition {
    pub target: LunarPoint,
    pub ecliptic: Coordinates,
    pub equatorial: Coordinates,
}
#[derive(Clone, Debug)]
pub struct LunarSet {
    pub epoch: Epoch,
    pub positions: Vec<LunarPosition>,
}
#[derive(Clone, Debug)]
pub struct ModernPlanetPosition {
    pub target: Body,
    pub ecliptic: Coordinates,
    pub equatorial: Coordinates,
}
#[derive(Clone, Debug)]
pub struct ModernPlanetSet {
    pub epoch: Epoch,
    pub positions: Vec<ModernPlanetPosition>,
}
#[derive(Clone, Debug)]
pub struct ChironPosition {
    pub epoch: Epoch,
    pub ecliptic: Coordinates,
    pub equatorial: Coordinates,
}
#[derive(Clone, Debug)]
pub struct StarPosition {
    pub epoch: Epoch,
    pub ecliptic: Coordinates,
    pub solar_deflection: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    InvalidTime,
    InvalidSource,
    InvalidTargets,
    OutOfRange,
    SpkFile,
    Calculation,
}
#[derive(Debug)]
pub struct ExtendedError {
    kind: ErrorKind,
    message: String,
}
impl ExtendedError {
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
    fn new(kind: ErrorKind, message: impl fmt::Display) -> Self {
        Self {
            kind,
            message: message.to_string(),
        }
    }
}
impl fmt::Display for ExtendedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl Error for ExtendedError {}

fn epoch(time: Ut1Time<'_>) -> Result<Epoch, ExtendedError> {
    if time.source.trim().is_empty() || time.source.len() > 200 {
        return Err(ExtendedError::new(
            ErrorKind::InvalidSource,
            "a Delta T source label (1..200 bytes) is required",
        ));
    }
    let e = ut1_to_tdb_with_explicit_delta_t(
        time.jd_ut1,
        time.delta_t_seconds,
        time.uncertainty_seconds,
    )
    .map_err(|e| ExtendedError::new(ErrorKind::InvalidTime, e))?;
    // Allow the ±0.01 day samples used in the modern orientation and rates.
    if !(2_415_020.02..=2_488_069.98).contains(&e.jd_tt) {
        return Err(ExtendedError::new(
            ErrorKind::OutOfRange,
            "modern-epoch TT range exceeded",
        ));
    }
    Ok(Epoch {
        jd_ut1: e.jd_ut1,
        jd_tt: e.jd_tt,
        jd_tdb: e.jd_tdb.0,
        delta_t_seconds: e.delta_t_seconds,
        uncertainty_seconds: e.uncertainty_seconds,
        delta_t_source: time.source.trim().to_owned(),
    })
}

/// Planetary directions in the same true modern frames as the extended objects.
pub fn modern_planets_ut1<R: Read + Seek>(
    eph: &mut De441<R>,
    targets: &[Body],
    time: Ut1Time<'_>,
) -> Result<ModernPlanetSet, ExtendedError> {
    if targets.is_empty()
        || targets.len() > PLANETS.len()
        || targets
            .iter()
            .enumerate()
            .any(|(i, p)| !PLANETS.contains(p) || targets[..i].contains(p))
    {
        return Err(ExtendedError::new(
            ErrorKind::InvalidTargets,
            "select distinct supported planets",
        ));
    }
    let epoch = epoch(time)?;
    let mut calculate = |frame| {
        geocentric_apparent_six_fields_many_with_options(
            eph,
            targets,
            JulianDateTdb(epoch.jd_tdb),
            ApparentOptions {
                frame,
                ..ApparentOptions::default()
            },
        )
        .map_err(|e| ExtendedError::new(ErrorKind::Calculation, e))
    };
    let ecliptic = calculate(ApparentFrame::TrueEclipticOfDate)?;
    let equatorial = calculate(ApparentFrame::TrueEquatorOfDate)?;
    let positions = targets
        .iter()
        .copied()
        .zip(ecliptic)
        .zip(equatorial)
        .map(|((target, e), q)| {
            let convert =
                |p: virgostars_ephemeris_core::six_field_units::FixedSixFieldsDegreesAu| {
                    Coordinates {
                        longitude_deg: p.longitude_deg,
                        latitude_deg: p.latitude_deg,
                        distance_au: p.distance_au,
                        longitude_rate_deg_per_tdb_day: p.longitude_speed_deg_per_tdb_day,
                        latitude_rate_deg_per_tdb_day: p.latitude_speed_deg_per_tdb_day,
                        distance_rate_au_per_tdb_day: p.distance_speed_au_per_tdb_day,
                    }
                };
            ModernPlanetPosition {
                target,
                ecliptic: convert(e.fields),
                equatorial: convert(q.fields),
            }
        })
        .collect();
    Ok(ModernPlanetSet { epoch, positions })
}

/// Calculate a nonempty duplicate-free ordered selection of lunar points.
pub fn lunar_points_ut1<R: Read + Seek>(
    eph: &mut De441<R>,
    targets: &[LunarPoint],
    time: Ut1Time<'_>,
) -> Result<LunarSet, ExtendedError> {
    if targets.is_empty()
        || targets.len() > LUNAR_POINTS.len()
        || targets
            .iter()
            .enumerate()
            .any(|(i, p)| targets[..i].contains(p))
    {
        return Err(ExtendedError::new(
            ErrorKind::InvalidTargets,
            "select one to four distinct lunar points",
        ));
    }
    let epoch = epoch(time)?;
    let mut positions = Vec::with_capacity(targets.len());
    for &target in targets {
        let mut calculate = |frame| {
            lunar_point_with_provider(eph, target, frame, epoch.jd_tdb)
                .map(|p| Coordinates {
                    longitude_deg: p.longitude_deg,
                    latitude_deg: p.latitude_deg,
                    distance_au: p.distance_au,
                    longitude_rate_deg_per_tdb_day: p.longitude_rate_deg_per_day,
                    latitude_rate_deg_per_tdb_day: p.latitude_rate_deg_per_day,
                    distance_rate_au_per_tdb_day: p.distance_rate_au_per_day,
                })
                .map_err(|e| ExtendedError::new(ErrorKind::Calculation, e))
        };
        let ecliptic = calculate(ApparentFrame::TrueEclipticOfDate)?;
        let equatorial = calculate(ApparentFrame::TrueEquatorOfDate)?;
        positions.push(LunarPosition {
            target,
            ecliptic,
            equatorial,
        });
    }
    Ok(LunarSet { epoch, positions })
}

/// A caller-provided JPL type-21, Sun-centered SPK for Chiron (2060).
pub struct ChironKernel(SmallBodySpk);
impl ChironKernel {
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, ExtendedError> {
        let spk = SmallBodySpk::from_bytes(bytes)
            .map_err(|e| ExtendedError::new(ErrorKind::SpkFile, e))?;
        if spk.target_id() != CHIRON_NAIF_ID || spk.center_id() != 10 {
            return Err(ExtendedError::new(
                ErrorKind::SpkFile,
                "expected Chiron (20002060) relative to the Sun (10)",
            ));
        }
        Ok(Self(spk))
    }
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ExtendedError> {
        let mut file =
            std::fs::File::open(path).map_err(|e| ExtendedError::new(ErrorKind::SpkFile, e))?;
        let mut header = [0u8; 8];
        file.read_exact(&mut header)
            .map_err(|e| ExtendedError::new(ErrorKind::SpkFile, e))?;
        if &header != b"DAF/SPK " {
            return Err(ExtendedError::new(ErrorKind::SpkFile, "not a DAF/SPK file"));
        }
        let mut bytes = header.to_vec();
        file.take(MAX_SPK_BYTES - 7)
            .read_to_end(&mut bytes)
            .map_err(|e| ExtendedError::new(ErrorKind::SpkFile, e))?;
        if bytes.len() as u64 > MAX_SPK_BYTES {
            return Err(ExtendedError::new(
                ErrorKind::SpkFile,
                "SPK exceeds 256 MiB",
            ));
        }
        Self::from_bytes(bytes)
    }
    pub fn coverage_jd_tdb(&self) -> (f64, f64) {
        self.0.coverage_jd_tdb()
    }
}

/// Geocentric Chiron, with one-way light-time, solar deflection and aberration.
pub fn chiron_ut1<R: Read + Seek>(
    eph: &mut De441<R>,
    chiron: &ChironKernel,
    time: Ut1Time<'_>,
) -> Result<ChironPosition, ExtendedError> {
    let epoch = epoch(time)?;
    let mut calculate = |frame| {
        let p = small_body_apparent_six_fields(
            eph,
            &chiron.0,
            JulianDateTdb(epoch.jd_tdb),
            ApparentOptions {
                frame,
                ..ApparentOptions::default()
            },
        )
        .map_err(|e| ExtendedError::new(ErrorKind::Calculation, e))?
        .fields;
        Ok(Coordinates {
            longitude_deg: p.longitude_deg,
            latitude_deg: p.latitude_deg,
            distance_au: p.distance_au,
            longitude_rate_deg_per_tdb_day: p.longitude_speed_deg_per_tdb_day,
            latitude_rate_deg_per_tdb_day: p.latitude_speed_deg_per_tdb_day,
            distance_rate_au_per_tdb_day: p.distance_speed_au_per_tdb_day,
        })
    };
    let ecliptic = calculate(ApparentFrame::TrueEclipticOfDate)?;
    let equatorial = calculate(ApparentFrame::TrueEquatorOfDate)?;
    Ok(ChironPosition {
        epoch,
        ecliptic,
        equatorial,
    })
}

/// Geocentric star from caller-supplied ICRS astrometry; no catalog is bundled.
pub fn star_ut1<R: Read + Seek>(
    eph: &mut De441<R>,
    entry: FixedStarCatalogEntry,
    solar_deflection: bool,
    time: Ut1Time<'_>,
) -> Result<StarPosition, ExtendedError> {
    let epoch = epoch(time)?;
    let model = if solar_deflection {
        StellarSolarDeflection::PointMass
    } else {
        StellarSolarDeflection::Omit
    };
    let p = calculate_star_with_solar_deflection(
        eph,
        entry,
        epoch.jd_tt,
        JulianDateTdb(epoch.jd_tdb),
        model,
    )
    .map_err(|e| ExtendedError::new(ErrorKind::Calculation, e))?;
    let ecliptic = Coordinates {
        longitude_deg: p.longitude_deg,
        latitude_deg: p.latitude_deg,
        distance_au: p.distance_au,
        longitude_rate_deg_per_tdb_day: p.longitude_speed_deg_per_tdb_day,
        latitude_rate_deg_per_tdb_day: p.latitude_speed_deg_per_tdb_day,
        distance_rate_au_per_tdb_day: p.distance_speed_au_per_tdb_day,
    };
    Ok(StarPosition {
        epoch,
        ecliptic,
        solar_deflection,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn time(jd_ut1: f64) -> Ut1Time<'static> {
        Ut1Time {
            jd_ut1,
            delta_t_seconds: 64.0,
            uncertainty_seconds: 2.0,
            source: "test",
        }
    }
    #[test]
    fn modern_epoch_guard_and_explicit_time_are_checked() {
        let e = epoch(time(2_451_545.0)).unwrap();
        assert_eq!(e.jd_ut1, 2_451_545.0);
        assert_eq!(e.delta_t_source, "test");
        for jd in [2_415_020.0, 2_488_070.0] {
            assert_eq!(epoch(time(jd)).unwrap_err().kind(), ErrorKind::OutOfRange);
        }
        assert_eq!(
            epoch(time(f64::NAN)).unwrap_err().kind(),
            ErrorKind::InvalidTime
        );
        let bad = Ut1Time {
            source: "  ",
            ..time(2_451_545.0)
        };
        assert_eq!(epoch(bad).unwrap_err().kind(), ErrorKind::InvalidSource);
    }
    #[test]
    fn refuses_invalid_chiron_data_before_calculating() {
        assert_eq!(
            ChironKernel::from_bytes(vec![0; 4096])
                .err()
                .unwrap()
                .kind(),
            ErrorKind::SpkFile
        );
    }

    #[test]
    #[ignore = "requires the documented JPL#171 type-21 Chiron SPK in CHIRON_SPK_PATH"]
    fn chiron_spk_matches_horizons_icrf_heliocentric_vector() {
        // JPL Horizons, queried 2026-11-28: 2060; solution JPL#171; Sun center,
        // geometric ICRF; JD 2451545.0 TDB, KM-S. See PLANETARY_EXTENDED_V1.md.
        let path = std::env::var_os("CHIRON_SPK_PATH").expect("CHIRON_SPK_PATH required");
        let kernel = ChironKernel::open(path).unwrap();
        let (position, velocity_day) = kernel.0.state_at(JulianDateTdb(2_451_545.0)).unwrap();
        let reference_position = [
            -5.280_202_440_571_707e8,
            -1.297_821_534_197_968e9,
            -4.392_050_917_157_409e8,
        ];
        let reference_velocity = [
            8.607_465_369_084_641,
            -6.278_987_787_980_273,
            -1.429_830_165_842_761,
        ];
        for axis in 0..3 {
            assert!((position[axis] - reference_position[axis]).abs() < 0.01);
            assert!((velocity_day[axis] / 86_400.0 - reference_velocity[axis]).abs() < 1e-8);
        }
    }
}
