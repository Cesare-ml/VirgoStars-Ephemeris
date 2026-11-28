// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): expose only the versioned planetary API.
//! Planetary-only Rust interface over the shared VirgoStars ephemeris core.
//!
//! The caller supplies a classic DE441 file and an explicit UT1/ΔT policy.
//! See `docs/PLANETARY_V1_CONTRACT.md` in the source repository for the
//! scientific contract, sampled limits and separately licensed data.
//!
//! ```no_run
//! use virgostars_planetary::{calculate_ut1, De441, Ut1Time, PLANETS};
//! let mut eph = De441::open("de441.eph")?;
//! let result = calculate_ut1(&mut eph, &PLANETS, Ut1Time {
//!     jd_ut1: 2_451_545.0,
//!     delta_t_seconds: 64.0,
//!     uncertainty_seconds: 2.0,
//!     source: "example estimate",
//! })?;
//! assert_eq!(result.positions.len(), 10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub use virgostars_ephemeris_core::de441::{Body, De441, De441Error};
pub use virgostars_ephemeris_core::planetary_v1::{
    calculate_ut1, Epoch, ErrorKind, PlanetaryError, PlanetarySet, Position, Ut1Time, PLANETS,
};

/// Modern-epoch lunar points, Chiron and caller-supplied stellar astrometry.
pub mod extended;

/// Offline stellar identity index for explicitly supplied records.
pub mod star_catalog;
