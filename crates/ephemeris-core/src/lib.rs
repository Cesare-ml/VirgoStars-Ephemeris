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
// Modification (2026-11-18): expose opt-in analytic apparent diagnostic module.
// Modification (2026-11-18): expose opt-in historical Delta T scenarios.
// Modification (2026-11-18): expose opt-in UT1 rate candidates.
// Modification (2026-11-18): expose explicit historical local-clock conversion.
// Modification (2026-12-02): expose geometric twilight altitude circles.
// Modification (2026-12-02): expose the approximate fixed-declination solar diurnal arc.
// Modification (2026-12-02): expose geometric perpetual-visibility boundaries.

//! VirgoStars Ephemeris: independent astronomical numerical foundations.
//!
//! Experimental pre-release crate: the classic DE441 reader is not independently validated.
//! Experimental SPK indexing, type-2/3 J2000 evaluation, and ordered
//! multi-kernel center-chain composition are available. Non-J2000 frames,
//! independent JPL validation and stable production-grade astronomy are
//! not provided at this stage.
//! A standalone observer-velocity annual-aberration direction stage and its
//! fixed-axis six-field export are experimental and must not be mislabeled a
//! complete apparent position.
//!
//! The core is intentionally free of external runtime dependencies so the
//! mathematical primitives can be audited independently.

#![forbid(unsafe_code)]

pub mod aberrated_spherical;
pub mod aberration;
pub mod aberration_state;
pub mod apparent_ecliptic_of_date;
pub mod calendar;
pub mod calendar_decimal_hours;
pub mod chebyshev;
pub mod civil_aberrated;
pub mod civil_apparent;
pub mod coordinates;
pub mod de441;
pub mod de441_epoch_bridge;
pub mod de441_pack_manager;
pub mod delta_t;
pub mod delta_t_table;
pub mod earth_orientation;
pub mod earth_rotation;
pub mod eclipse;
pub mod error;
pub mod first_sky;
pub mod fixed_star;
pub mod gmst_iau2006;
pub mod hipparcos;
pub mod horizon;
pub mod house_angles;
pub mod light_deflection;
pub mod light_time;
pub mod local_sidereal;
pub mod lunar_points;
pub mod perpetual_visibility;
pub mod rise_transit;
pub mod six_field_units;
pub mod solar_eclipse;
pub mod spk_batch;
pub mod spk_direct_state;
pub mod spk_effective_index;
pub mod spk_index;
pub mod spk_kernel_set;
pub mod spk_pair_diagnostics;
pub mod spk_relative_state;
pub mod solar_diurnal;
pub mod spk_type21;
pub mod state;
pub mod time;
pub mod twilight;
pub mod wgs84_ecef;

pub use chebyshev::{evaluate_chebyshev, ChebyshevSample};
pub use error::{EphemerisError, Result};
pub use state::{ChebyshevPositionRecord, StateVectorKm, Vector3};
pub use time::{JulianDayTdb, TdbSecondsPastJ2000, J2000_JD_TDB, SECONDS_PER_DAY};
pub mod delta_t_long_range;
pub mod experimental_analytic_apparent;
pub mod explicit_delta_t;
pub mod historical_civil_time;
pub mod historical_delta_t_scenarios;
pub mod historical_orientation;
pub mod historical_rate_candidate;
pub mod long_term_precession;
pub mod mvp_lunar;
pub mod mvp_planets;
pub mod mvp_site;
pub mod mvp_snapshot;
