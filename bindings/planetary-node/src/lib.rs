// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): bind the planetary Rust v1 contract to Node-API.
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::fs::File;
use virgostars_planetary::{calculate_ut1, Body, De441, ErrorKind, Ut1Time};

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

#[napi]
pub struct NativePlanetary {
    eph: Option<De441<File>>,
}
#[napi]
impl NativePlanetary {
    #[napi(constructor)]
    pub fn new(path: String) -> Result<Self> {
        let eph = De441::open(path)
            .map_err(|e| Error::new(Status::GenericFailure, format!("EPHEMERIS_FILE: {e}")))?;
        Ok(Self { eph: Some(eph) })
    }
    #[napi]
    pub fn close(&mut self) {
        self.eph.take();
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
