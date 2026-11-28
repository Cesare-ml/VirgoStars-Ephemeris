// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): introduce the versioned planetary interface.
//! Versioned planetary interface over the shared Rust calculation core.
//!
//! Input is JD UT1 and caller-supplied TT−UT1; no UTC or civil-time policy is
//! inferred. Results are geocentric apparent coordinates in the documented
//! mixed ecliptic/equinox of date. Compatibility rates are selected to match
//! Swiss on documented samples; they are **not** position derivatives.
//! Mars–Pluto are system barycenters. See `docs/PLANETARY_V1_CONTRACT.md`.

use std::error::Error;
use std::fmt;
use std::io::{Read, Seek};

use crate::de441::{Body, De441};
use crate::mvp_planets::{self, PlanetaryError as InternalError, PlanetaryTime};

/// Supported targets in canonical order. Selection may use any nonempty,
/// duplicate-free subset of these targets, in the caller's preferred order.
pub const PLANETS: [Body; 10] = mvp_planets::MVP_PLANETS;

/// A UT1 epoch and the caller's explicit TT−UT1 source and uncertainty.
/// Uncertainty is an assertion, not an angular error bound.
#[derive(Clone, Copy, Debug)]
pub struct Ut1Time<'a> {
    pub jd_ut1: f64,
    pub delta_t_seconds: f64,
    pub uncertainty_seconds: f64,
    pub source: &'a str,
}

/// Converted time scales and the supplied ΔT provenance.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Epoch {
    pub jd_ut1: f64,
    pub jd_tt: f64,
    pub jd_tdb: f64,
    pub delta_t_seconds: f64,
    pub uncertainty_seconds: f64,
    pub delta_t_source: String,
}

/// One apparent geocentric direction and the selected compatibility rates.
/// Angles are degrees, distance AU, and rates per TDB day.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Position {
    pub target: Body,
    pub ecliptic_longitude_deg: f64,
    pub ecliptic_latitude_deg: f64,
    pub distance_au: f64,
    pub right_ascension_deg: f64,
    pub declination_deg: f64,
    pub compatibility_longitude_deg_per_tdb_day: f64,
    pub compatibility_latitude_deg_per_tdb_day: f64,
    pub compatibility_distance_au_per_tdb_day: f64,
    pub radial_correction_applied: bool,
}

/// An all-or-error result in requested target order.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PlanetarySet {
    pub epoch: Epoch,
    pub positions: Vec<Position>,
}

/// Stable, coarse failure classification. The nested source is diagnostic;
/// callers should branch on this classification instead of its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    InvalidTargets,
    InvalidSource,
    OutOfRange,
    InvalidTime,
    Orientation,
    Calculation,
}

#[derive(Debug)]
pub struct PlanetaryError {
    kind: ErrorKind,
    target: Option<Body>,
    source: InternalError,
}

impl PlanetaryError {
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
    /// The target that failed, when the failure came from its calculation.
    pub fn target(&self) -> Option<Body> {
        self.target
    }
}

impl fmt::Display for PlanetaryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "planetary calculation failed: {}", self.source)
    }
}
impl Error for PlanetaryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

impl From<InternalError> for PlanetaryError {
    fn from(source: InternalError) -> Self {
        let (kind, target) = match &source {
            InternalError::InvalidTargets => (ErrorKind::InvalidTargets, None),
            InternalError::InvalidSource => (ErrorKind::InvalidSource, None),
            InternalError::OutOfRange => (ErrorKind::OutOfRange, None),
            InternalError::Time(_) => (ErrorKind::InvalidTime, None),
            InternalError::Orientation(_) => (ErrorKind::Orientation, None),
            InternalError::Calculation { body, .. } => (ErrorKind::Calculation, Some(*body)),
        };
        Self {
            kind,
            target,
            source,
        }
    }
}

/// Calculate a planetary set with a caller-opened classic DE441 reader.
/// UT1 must lie in proleptic Gregorian astronomical years −12999..=3999.
/// Available data and required neighboring samples may impose tighter limits.
/// No downloads, lower-precision fallback or partial result are performed.
pub fn calculate_ut1<R: Read + Seek>(
    ephemeris: &mut De441<R>,
    targets: &[Body],
    time: Ut1Time<'_>,
) -> Result<PlanetarySet, PlanetaryError> {
    let input = PlanetaryTime {
        jd_ut1: time.jd_ut1,
        delta_t_seconds: time.delta_t_seconds,
        uncertainty_seconds: time.uncertainty_seconds,
        source: time.source,
    };
    let result = mvp_planets::planets_ut1(ephemeris, targets, input)?;
    Ok(PlanetarySet {
        epoch: Epoch {
            jd_ut1: result.epoch.jd_ut1,
            jd_tt: result.epoch.jd_tt,
            jd_tdb: result.epoch.jd_tdb.0,
            delta_t_seconds: result.epoch.delta_t_seconds,
            uncertainty_seconds: result.epoch.uncertainty_seconds,
            delta_t_source: result.delta_t_source,
        },
        positions: result
            .positions
            .into_iter()
            .map(|position| Position {
                target: position.body,
                ecliptic_longitude_deg: position.rates.base.longitude_deg,
                ecliptic_latitude_deg: position.rates.base.latitude_deg,
                distance_au: position.rates.base.distance_au,
                right_ascension_deg: position.equatorial.right_ascension_deg,
                declination_deg: position.equatorial.declination_deg,
                compatibility_longitude_deg_per_tdb_day: position.rates.longitude_deg_per_tdb_day,
                compatibility_latitude_deg_per_tdb_day: position.rates.latitude_deg_per_tdb_day,
                compatibility_distance_au_per_tdb_day: position.rates.radial_au_per_tdb_day,
                radial_correction_applied: position.rates.radial_correction_applied,
            })
            .collect(),
    })
}
