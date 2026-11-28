// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): thin Python binding to planetary Rust v1.
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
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
fn name(body: Body) -> Option<&'static str> {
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
type Epoch = (f64, f64, f64, f64, f64, String);
type Position = (String, f64, f64, f64, f64, f64, f64, f64, f64, bool);
type Output = (
    Option<(Epoch, Vec<Position>)>,
    Option<(String, String, Option<String>)>,
);

#[pyclass]
struct Engine {
    eph: Option<De441<File>>,
}
#[pymethods]
impl Engine {
    #[new]
    fn new(path: String) -> PyResult<Self> {
        let eph = De441::open(path).map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok(Self { eph: Some(eph) })
    }
    fn close(&mut self) {
        self.eph.take();
    }
    fn calculate(
        &mut self,
        targets: Vec<String>,
        jd_ut1: f64,
        delta_t_seconds: f64,
        uncertainty_seconds: f64,
        source: String,
    ) -> Output {
        let Some(eph) = self.eph.as_mut() else {
            return (
                None,
                Some(("ENGINE_CLOSED".into(), "Engine is closed".into(), None)),
            );
        };
        let Some(targets) = targets.iter().map(|n| body(n)).collect::<Option<Vec<_>>>() else {
            return (
                None,
                Some(("INVALID_TARGETS".into(), "Unsupported target".into(), None)),
            );
        };
        let time = Ut1Time {
            jd_ut1,
            delta_t_seconds,
            uncertainty_seconds,
            source: &source,
        };
        match calculate_ut1(eph, &targets, time) {
            Ok(set) => {
                let e = set.epoch;
                let epoch = (
                    e.jd_ut1,
                    e.jd_tt,
                    e.jd_tdb,
                    e.delta_t_seconds,
                    e.uncertainty_seconds,
                    e.delta_t_source,
                );
                let positions = set
                    .positions
                    .into_iter()
                    .map(|p| {
                        (
                            name(p.target)
                                .expect("v1 returns requested targets")
                                .to_owned(),
                            p.ecliptic_longitude_deg,
                            p.ecliptic_latitude_deg,
                            p.distance_au,
                            p.right_ascension_deg,
                            p.declination_deg,
                            p.compatibility_longitude_deg_per_tdb_day,
                            p.compatibility_latitude_deg_per_tdb_day,
                            p.compatibility_distance_au_per_tdb_day,
                            p.radial_correction_applied,
                        )
                    })
                    .collect();
                (Some((epoch, positions)), None)
            }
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
                (
                    None,
                    Some((
                        code.into(),
                        e.to_string(),
                        e.target().and_then(name).map(str::to_owned),
                    )),
                )
            }
        }
    }
}
#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Engine>()?;
    Ok(())
}
