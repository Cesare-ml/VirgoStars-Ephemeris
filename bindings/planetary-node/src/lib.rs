// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): bind the planetary Rust v1 contract to Node-API.
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::fs::File;
use virgostars_planetary::extended::{
    self, ChironKernel, FixedStarCatalogEntry, JulianDateTdb, LunarPoint,
};
use virgostars_planetary::star_catalog::{
    StarAstrometry as CoreStarAstrometry, StarCatalog, StarRecord as CoreStarRecord,
};
use virgostars_planetary::{calculate_ut1, Body, De441, ErrorKind, Ut1Time};

#[napi(object)]
pub struct CatalogAstrometry {
    pub epoch_tdb: f64,
    pub right_ascension_deg: f64,
    pub declination_deg: f64,
    pub proper_motion_ra_cos_dec_mas_per_year: f64,
    pub proper_motion_dec_mas_per_year: f64,
    pub parallax_mas: f64,
    pub radial_velocity_km_per_second: Option<f64>,
}
#[napi(object)]
pub struct CatalogRecord {
    pub name: String,
    pub identifier: String,
    pub aliases: Vec<String>,
    pub provenance: String,
    pub astrometry: Option<CatalogAstrometry>,
}
impl From<CatalogRecord> for CoreStarRecord {
    fn from(r: CatalogRecord) -> Self {
        Self {
            name: r.name,
            identifier: r.identifier,
            aliases: r.aliases,
            provenance: r.provenance,
            astrometry: r.astrometry.map(|a| CoreStarAstrometry {
                epoch_tdb: a.epoch_tdb,
                right_ascension_deg: a.right_ascension_deg,
                declination_deg: a.declination_deg,
                proper_motion_ra_cos_dec_mas_per_year: a.proper_motion_ra_cos_dec_mas_per_year,
                proper_motion_dec_mas_per_year: a.proper_motion_dec_mas_per_year,
                parallax_mas: a.parallax_mas,
                radial_velocity_km_per_second: a.radial_velocity_km_per_second,
            }),
        }
    }
}
impl From<&CoreStarRecord> for CatalogRecord {
    fn from(r: &CoreStarRecord) -> Self {
        Self {
            name: r.name.clone(),
            identifier: r.identifier.clone(),
            aliases: r.aliases.clone(),
            provenance: r.provenance.clone(),
            astrometry: r.astrometry.as_ref().map(|a| CatalogAstrometry {
                epoch_tdb: a.epoch_tdb,
                right_ascension_deg: a.right_ascension_deg,
                declination_deg: a.declination_deg,
                proper_motion_ra_cos_dec_mas_per_year: a.proper_motion_ra_cos_dec_mas_per_year,
                proper_motion_dec_mas_per_year: a.proper_motion_dec_mas_per_year,
                parallax_mas: a.parallax_mas,
                radial_velocity_km_per_second: a.radial_velocity_km_per_second,
            }),
        }
    }
}
#[napi]
pub struct NativeStarCatalog {
    inner: StarCatalog,
}
#[napi]
impl NativeStarCatalog {
    #[napi(constructor)]
    pub fn new(records: Vec<CatalogRecord>) -> Result<Self> {
        let inner = StarCatalog::new(records.into_iter().map(Into::into).collect())
            .map_err(|e| Error::new(Status::InvalidArg, e.to_string()))?;
        Ok(Self { inner })
    }
    #[napi]
    pub fn candidates(&self, name: String) -> Vec<CatalogRecord> {
        self.inner
            .lookup_candidates(&name)
            .into_iter()
            .map(Into::into)
            .collect()
    }
    #[napi(getter)]
    pub fn length(&self) -> u32 {
        self.inner.len() as u32
    }
}

fn body(name: &str) -> Option<Body> {
    Some(match name {
        "Sun" => Body::Sun,
        "Moon" => Body::Moon,
        "Mercury" => Body::Mercury,
        "Venus" => Body::Venus,
        "MarsBarycenter" => Body::MarsBarycenter,
        "JupiterBarycenter" => Body::JupiterBarycenter,
        "SaturnBarycenter" => Body::SaturnBarycenter,
        "UranusBarycenter" => Body::UranusBarycenter,
        "NeptuneBarycenter" => Body::NeptuneBarycenter,
        "PlutoBarycenter" => Body::PlutoBarycenter,
        _ => return None,
    })
}
fn body_name(body: Body) -> Option<&'static str> {
    match body {
        Body::Sun => Some("Sun"),
        Body::Moon => Some("Moon"),
        Body::Mercury => Some("Mercury"),
        Body::Venus => Some("Venus"),
        Body::MarsBarycenter => Some("MarsBarycenter"),
        Body::JupiterBarycenter => Some("JupiterBarycenter"),
        Body::SaturnBarycenter => Some("SaturnBarycenter"),
        Body::UranusBarycenter => Some("UranusBarycenter"),
        Body::NeptuneBarycenter => Some("NeptuneBarycenter"),
        Body::PlutoBarycenter => Some("PlutoBarycenter"),
        _ => None,
    }
}

#[napi(object)]
pub struct TimeInput {
    pub jd_ut1: f64,
    pub delta_t_seconds: f64,
    pub uncertainty_seconds: f64,
    pub source: String,
}
#[napi(object)]
pub struct Epoch {
    pub jd_ut1: f64,
    pub jd_tt: f64,
    pub jd_tdb: f64,
    pub delta_t_seconds: f64,
    pub uncertainty_seconds: f64,
    pub delta_t_source: String,
}
#[napi(object)]
pub struct Position {
    pub target: String,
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
#[napi(object)]
pub struct PlanetarySet {
    pub epoch: Epoch,
    pub positions: Vec<Position>,
}
#[napi(object)]
pub struct Failure {
    pub code: String,
    pub message: String,
    pub target: Option<String>,
}
#[napi(object)]
pub struct Outcome {
    pub result: Option<PlanetarySet>,
    pub error: Option<Failure>,
}

#[napi(object)]
pub struct Coordinates {
    pub longitude_deg: f64,
    pub latitude_deg: f64,
    pub distance_au: f64,
    pub longitude_rate_deg_per_tdb_day: f64,
    pub latitude_rate_deg_per_tdb_day: f64,
    pub distance_rate_au_per_tdb_day: f64,
}
impl From<extended::Coordinates> for Coordinates {
    fn from(p: extended::Coordinates) -> Self {
        Self {
            longitude_deg: p.longitude_deg,
            latitude_deg: p.latitude_deg,
            distance_au: p.distance_au,
            longitude_rate_deg_per_tdb_day: p.longitude_rate_deg_per_tdb_day,
            latitude_rate_deg_per_tdb_day: p.latitude_rate_deg_per_tdb_day,
            distance_rate_au_per_tdb_day: p.distance_rate_au_per_tdb_day,
        }
    }
}
impl From<extended::Epoch> for Epoch {
    fn from(e: extended::Epoch) -> Self {
        Self {
            jd_ut1: e.jd_ut1,
            jd_tt: e.jd_tt,
            jd_tdb: e.jd_tdb,
            delta_t_seconds: e.delta_t_seconds,
            uncertainty_seconds: e.uncertainty_seconds,
            delta_t_source: e.delta_t_source,
        }
    }
}
#[napi(object)]
pub struct LunarPosition {
    pub target: String,
    pub ecliptic: Coordinates,
    pub equatorial: Coordinates,
}
#[napi(object)]
pub struct LunarSet {
    pub epoch: Epoch,
    pub positions: Vec<LunarPosition>,
}
#[napi(object)]
pub struct ChironPosition {
    pub epoch: Epoch,
    pub ecliptic: Coordinates,
    pub equatorial: Coordinates,
}
#[napi(object)]
pub struct StarPosition {
    pub epoch: Epoch,
    pub ecliptic: Coordinates,
    pub solar_deflection: bool,
}
#[napi(object)]
pub struct ExtendedOutcome {
    pub lunar: Option<LunarSet>,
    pub chiron: Option<ChironPosition>,
    pub star: Option<StarPosition>,
    pub error: Option<Failure>,
}
#[napi(object)]
pub struct StarInput {
    pub epoch_tdb: f64,
    pub right_ascension_deg: f64,
    pub declination_deg: f64,
    pub proper_motion_ra_cos_dec_mas_per_year: f64,
    pub proper_motion_dec_mas_per_year: f64,
    pub parallax_mas: f64,
    pub radial_velocity_km_per_second: f64,
}
fn failure(code: &str, message: impl std::fmt::Display) -> Failure {
    Failure {
        code: code.into(),
        message: message.to_string(),
        target: None,
    }
}
fn extended_failure(error: extended::ExtendedError) -> Failure {
    let code = match error.kind() {
        extended::ErrorKind::InvalidTime => "INVALID_TIME",
        extended::ErrorKind::InvalidSource => "INVALID_SOURCE",
        extended::ErrorKind::InvalidTargets => "INVALID_TARGETS",
        extended::ErrorKind::OutOfRange => "OUT_OF_RANGE",
        extended::ErrorKind::SpkFile => "SPK_FILE",
        extended::ErrorKind::Calculation => "CALCULATION",
        _ => "UNKNOWN",
    };
    failure(code, error)
}
fn extended_error(error: Failure) -> ExtendedOutcome {
    ExtendedOutcome {
        lunar: None,
        chiron: None,
        star: None,
        error: Some(error),
    }
}
fn input_time(time: &TimeInput) -> Ut1Time<'_> {
    Ut1Time {
        jd_ut1: time.jd_ut1,
        delta_t_seconds: time.delta_t_seconds,
        uncertainty_seconds: time.uncertainty_seconds,
        source: &time.source,
    }
}
fn lunar_name(point: LunarPoint) -> &'static str {
    match point {
        LunarPoint::MeanNode => "MeanNode",
        LunarPoint::TrueNode => "TrueNode",
        LunarPoint::MeanApogee => "MeanApogee",
        LunarPoint::OsculatingApogee => "OsculatingApogee",
    }
}
fn lunar_point(name: &str) -> Option<LunarPoint> {
    match name {
        "MeanNode" => Some(LunarPoint::MeanNode),
        "TrueNode" => Some(LunarPoint::TrueNode),
        "MeanApogee" => Some(LunarPoint::MeanApogee),
        "OsculatingApogee" => Some(LunarPoint::OsculatingApogee),
        _ => None,
    }
}

#[napi]
pub struct NativePlanetary {
    eph: Option<De441<File>>,
    chiron: Option<ChironKernel>,
}
#[napi]
impl NativePlanetary {
    #[napi(constructor)]
    pub fn new(path: String) -> Result<Self> {
        let eph = De441::open(path)
            .map_err(|e| Error::new(Status::GenericFailure, format!("EPHEMERIS_FILE: {e}")))?;
        Ok(Self {
            eph: Some(eph),
            chiron: None,
        })
    }
    #[napi]
    pub fn close(&mut self) {
        self.eph.take();
        self.chiron.take();
    }
    #[napi]
    pub fn load_chiron(&mut self, path: String) -> Option<Failure> {
        if self.eph.is_none() {
            return Some(failure("ENGINE_CLOSED", "Engine is closed"));
        }
        match ChironKernel::open(path) {
            Ok(spk) => {
                self.chiron = Some(spk);
                None
            }
            Err(e) => Some(extended_failure(e)),
        }
    }
    #[napi]
    pub fn lunar_points(&mut self, targets: Vec<String>, time: TimeInput) -> ExtendedOutcome {
        let Some(eph) = self.eph.as_mut() else {
            return extended_error(failure("ENGINE_CLOSED", "Engine is closed"));
        };
        let Some(targets) = targets
            .iter()
            .map(|s| lunar_point(s))
            .collect::<Option<Vec<_>>>()
        else {
            return extended_error(failure("INVALID_TARGETS", "Unsupported lunar point"));
        };
        match extended::lunar_points_ut1(eph, &targets, input_time(&time)) {
            Ok(r) => ExtendedOutcome {
                lunar: Some(LunarSet {
                    epoch: r.epoch.into(),
                    positions: r
                        .positions
                        .into_iter()
                        .map(|p| LunarPosition {
                            target: lunar_name(p.target).into(),
                            ecliptic: p.ecliptic.into(),
                            equatorial: p.equatorial.into(),
                        })
                        .collect(),
                }),
                chiron: None,
                star: None,
                error: None,
            },
            Err(e) => extended_error(extended_failure(e)),
        }
    }
    #[napi]
    pub fn modern_planets(&mut self, targets: Vec<String>, time: TimeInput) -> ExtendedOutcome {
        let Some(eph) = self.eph.as_mut() else {
            return extended_error(failure("ENGINE_CLOSED", "Engine is closed"));
        };
        let Some(targets) = targets.iter().map(|s| body(s)).collect::<Option<Vec<_>>>() else {
            return extended_error(failure("INVALID_TARGETS", "Unsupported planet"));
        };
        match extended::modern_planets_ut1(eph, &targets, input_time(&time)) {
            Ok(r) => ExtendedOutcome {
                lunar: Some(LunarSet {
                    epoch: r.epoch.into(),
                    positions: r
                        .positions
                        .into_iter()
                        .map(|p| LunarPosition {
                            target: body_name(p.target).expect("supported planet").into(),
                            ecliptic: p.ecliptic.into(),
                            equatorial: p.equatorial.into(),
                        })
                        .collect(),
                }),
                chiron: None,
                star: None,
                error: None,
            },
            Err(e) => extended_error(extended_failure(e)),
        }
    }
    #[napi]
    pub fn chiron(&mut self, time: TimeInput) -> ExtendedOutcome {
        let Some(eph) = self.eph.as_mut() else {
            return extended_error(failure("ENGINE_CLOSED", "Engine is closed"));
        };
        let Some(chiron) = self.chiron.as_ref() else {
            return extended_error(failure("SPK_REQUIRED", "Load a Chiron SPK first"));
        };
        match extended::chiron_ut1(eph, chiron, input_time(&time)) {
            Ok(r) => ExtendedOutcome {
                lunar: None,
                chiron: Some(ChironPosition {
                    epoch: r.epoch.into(),
                    ecliptic: r.ecliptic.into(),
                    equatorial: r.equatorial.into(),
                }),
                star: None,
                error: None,
            },
            Err(e) => extended_error(extended_failure(e)),
        }
    }
    #[napi]
    pub fn star(
        &mut self,
        star: StarInput,
        solar_deflection: bool,
        time: TimeInput,
    ) -> ExtendedOutcome {
        let Some(eph) = self.eph.as_mut() else {
            return extended_error(failure("ENGINE_CLOSED", "Engine is closed"));
        };
        let entry = FixedStarCatalogEntry {
            epoch_tdb: JulianDateTdb(star.epoch_tdb),
            right_ascension_deg: star.right_ascension_deg,
            declination_deg: star.declination_deg,
            proper_motion_ra_cos_dec_mas_per_year: star.proper_motion_ra_cos_dec_mas_per_year,
            proper_motion_dec_mas_per_year: star.proper_motion_dec_mas_per_year,
            parallax_mas: star.parallax_mas,
            radial_velocity_km_per_second: star.radial_velocity_km_per_second,
        };
        match extended::star_ut1(eph, entry, solar_deflection, input_time(&time)) {
            Ok(r) => ExtendedOutcome {
                lunar: None,
                chiron: None,
                star: Some(StarPosition {
                    epoch: r.epoch.into(),
                    ecliptic: r.ecliptic.into(),
                    solar_deflection: r.solar_deflection,
                }),
                error: None,
            },
            Err(e) => extended_error(extended_failure(e)),
        }
    }
    #[napi]
    pub fn calculate(&mut self, targets: Vec<String>, time: TimeInput) -> Outcome {
        let Some(eph) = self.eph.as_mut() else {
            return Outcome {
                result: None,
                error: Some(Failure {
                    code: "ENGINE_CLOSED".into(),
                    message: "Engine is closed".into(),
                    target: None,
                }),
            };
        };
        let Some(bodies) = targets
            .iter()
            .map(|name| body(name))
            .collect::<Option<Vec<_>>>()
        else {
            return Outcome {
                result: None,
                error: Some(Failure {
                    code: "INVALID_TARGETS".into(),
                    message: "Unsupported target".into(),
                    target: None,
                }),
            };
        };
        let t = Ut1Time {
            jd_ut1: time.jd_ut1,
            delta_t_seconds: time.delta_t_seconds,
            uncertainty_seconds: time.uncertainty_seconds,
            source: &time.source,
        };
        match calculate_ut1(eph, &bodies, t) {
            Ok(set) => Outcome {
                error: None,
                result: Some(PlanetarySet {
                    epoch: Epoch {
                        jd_ut1: set.epoch.jd_ut1,
                        jd_tt: set.epoch.jd_tt,
                        jd_tdb: set.epoch.jd_tdb,
                        delta_t_seconds: set.epoch.delta_t_seconds,
                        uncertainty_seconds: set.epoch.uncertainty_seconds,
                        delta_t_source: set.epoch.delta_t_source,
                    },
                    positions: set
                        .positions
                        .into_iter()
                        .map(|p| Position {
                            target: body_name(p.target)
                                .expect("v1 returns requested targets")
                                .into(),
                            ecliptic_longitude_deg: p.ecliptic_longitude_deg,
                            ecliptic_latitude_deg: p.ecliptic_latitude_deg,
                            distance_au: p.distance_au,
                            right_ascension_deg: p.right_ascension_deg,
                            declination_deg: p.declination_deg,
                            compatibility_longitude_deg_per_tdb_day: p
                                .compatibility_longitude_deg_per_tdb_day,
                            compatibility_latitude_deg_per_tdb_day: p
                                .compatibility_latitude_deg_per_tdb_day,
                            compatibility_distance_au_per_tdb_day: p
                                .compatibility_distance_au_per_tdb_day,
                            radial_correction_applied: p.radial_correction_applied,
                        })
                        .collect(),
                }),
            },
            Err(e) => {
                let code = match e.kind() {
                    ErrorKind::InvalidTargets => "INVALID_TARGETS",
                    ErrorKind::InvalidSource => "INVALID_SOURCE",
                    ErrorKind::OutOfRange => "OUT_OF_RANGE",
                    ErrorKind::InvalidTime => "INVALID_TIME",
                    ErrorKind::Orientation => "ORIENTATION",
                    ErrorKind::Calculation => "CALCULATION",
                    _ => "UNKNOWN",
                };
                Outcome {
                    result: None,
                    error: Some(Failure {
                        code: code.into(),
                        message: e.to_string(),
                        target: e.target().and_then(body_name).map(str::to_owned),
                    }),
                }
            }
        }
    }
}
