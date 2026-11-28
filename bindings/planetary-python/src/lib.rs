// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): thin Python binding to planetary Rust v1.
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::fs::File;
use virgostars_planetary::extended::{
    self, ChironKernel, FixedStarCatalogEntry, JulianDateTdb, LunarPoint,
};
use virgostars_planetary::star_catalog::{
    StarAstrometry as CoreStarAstrometry, StarCatalog, StarRecord as CoreStarRecord,
};
use virgostars_planetary::{calculate_ut1, Body, De441, ErrorKind, Ut1Time};

type CatalogAstrometryInput = (f64, f64, f64, f64, f64, f64, Option<f64>);
type CatalogRecordInput = (
    String,
    String,
    Vec<String>,
    String,
    Option<CatalogAstrometryInput>,
);

#[pyclass]
struct NativeStarCatalog {
    inner: StarCatalog,
}
#[pymethods]
impl NativeStarCatalog {
    #[new]
    fn new(records: Vec<CatalogRecordInput>) -> PyResult<Self> {
        let records = records
            .into_iter()
            .map(
                |(name, identifier, aliases, provenance, astrometry)| CoreStarRecord {
                    name,
                    identifier,
                    aliases,
                    provenance,
                    astrometry: astrometry.map(|a| CoreStarAstrometry {
                        epoch_tdb: a.0,
                        right_ascension_deg: a.1,
                        declination_deg: a.2,
                        proper_motion_ra_cos_dec_mas_per_year: a.3,
                        proper_motion_dec_mas_per_year: a.4,
                        parallax_mas: a.5,
                        radial_velocity_km_per_second: a.6,
                    }),
                },
            )
            .collect();
        let inner = StarCatalog::new(records).map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok(Self { inner })
    }
    fn candidates(&self, name: &str) -> Vec<CatalogRecordInput> {
        self.inner
            .lookup_candidates(name)
            .into_iter()
            .map(|r| {
                (
                    r.name.clone(),
                    r.identifier.clone(),
                    r.aliases.clone(),
                    r.provenance.clone(),
                    r.astrometry.as_ref().map(|a| {
                        (
                            a.epoch_tdb,
                            a.right_ascension_deg,
                            a.declination_deg,
                            a.proper_motion_ra_cos_dec_mas_per_year,
                            a.proper_motion_dec_mas_per_year,
                            a.parallax_mas,
                            a.radial_velocity_km_per_second,
                        )
                    }),
                )
            })
            .collect()
    }
    fn __len__(&self) -> usize {
        self.inner.len()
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
type Failure = (String, String, Option<String>);
type Coordinates = (f64, f64, f64, f64, f64, f64);
type LunarOutput = (
    Option<(Epoch, Vec<(String, Coordinates, Coordinates)>)>,
    Option<Failure>,
);
type ChironOutput = (Option<(Epoch, Coordinates, Coordinates)>, Option<Failure>);
type StarOutput = (Option<(Epoch, Coordinates, bool)>, Option<Failure>);

fn extended_error(e: extended::ExtendedError) -> Failure {
    let code = match e.kind() {
        extended::ErrorKind::InvalidTime => "INVALID_TIME",
        extended::ErrorKind::InvalidSource => "INVALID_SOURCE",
        extended::ErrorKind::InvalidTargets => "INVALID_TARGETS",
        extended::ErrorKind::OutOfRange => "OUT_OF_RANGE",
        extended::ErrorKind::SpkFile => "SPK_FILE",
        extended::ErrorKind::Calculation => "CALCULATION",
        _ => "UNKNOWN",
    };
    (code.into(), e.to_string(), None)
}
fn extended_epoch(e: extended::Epoch) -> Epoch {
    (
        e.jd_ut1,
        e.jd_tt,
        e.jd_tdb,
        e.delta_t_seconds,
        e.uncertainty_seconds,
        e.delta_t_source,
    )
}
fn coordinates(p: extended::Coordinates) -> Coordinates {
    (
        p.longitude_deg,
        p.latitude_deg,
        p.distance_au,
        p.longitude_rate_deg_per_tdb_day,
        p.latitude_rate_deg_per_tdb_day,
        p.distance_rate_au_per_tdb_day,
    )
}
fn lunar_name(p: LunarPoint) -> &'static str {
    match p {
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
fn fail(code: &str, message: &str) -> Failure {
    (code.into(), message.into(), None)
}

#[pyclass]
struct Engine {
    eph: Option<De441<File>>,
    chiron: Option<ChironKernel>,
}
#[pymethods]
impl Engine {
    #[new]
    fn new(path: String) -> PyResult<Self> {
        let eph = De441::open(path).map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok(Self {
            eph: Some(eph),
            chiron: None,
        })
    }
    fn close(&mut self) {
        self.eph.take();
        self.chiron.take();
    }
    fn load_chiron(&mut self, path: String) -> Option<Failure> {
        if self.eph.is_none() {
            return Some(fail("ENGINE_CLOSED", "Engine is closed"));
        }
        match ChironKernel::open(path) {
            Ok(spk) => {
                self.chiron = Some(spk);
                None
            }
            Err(e) => Some(extended_error(e)),
        }
    }
    fn lunar_points(
        &mut self,
        targets: Vec<String>,
        jd_ut1: f64,
        delta_t_seconds: f64,
        uncertainty_seconds: f64,
        source: String,
    ) -> LunarOutput {
        let Some(eph) = self.eph.as_mut() else {
            return (None, Some(fail("ENGINE_CLOSED", "Engine is closed")));
        };
        let Some(targets) = targets
            .iter()
            .map(|s| lunar_point(s))
            .collect::<Option<Vec<_>>>()
        else {
            return (
                None,
                Some(fail("INVALID_TARGETS", "Unsupported lunar point")),
            );
        };
        let time = Ut1Time {
            jd_ut1,
            delta_t_seconds,
            uncertainty_seconds,
            source: &source,
        };
        match extended::lunar_points_ut1(eph, &targets, time) {
            Ok(r) => (
                Some((
                    extended_epoch(r.epoch),
                    r.positions
                        .into_iter()
                        .map(|p| {
                            (
                                lunar_name(p.target).into(),
                                coordinates(p.ecliptic),
                                coordinates(p.equatorial),
                            )
                        })
                        .collect(),
                )),
                None,
            ),
            Err(e) => (None, Some(extended_error(e))),
        }
    }
    fn modern_planets(
        &mut self,
        targets: Vec<String>,
        jd_ut1: f64,
        delta_t_seconds: f64,
        uncertainty_seconds: f64,
        source: String,
    ) -> LunarOutput {
        let Some(eph) = self.eph.as_mut() else {
            return (None, Some(fail("ENGINE_CLOSED", "Engine is closed")));
        };
        let Some(targets) = targets.iter().map(|s| body(s)).collect::<Option<Vec<_>>>() else {
            return (None, Some(fail("INVALID_TARGETS", "Unsupported planet")));
        };
        let time = Ut1Time {
            jd_ut1,
            delta_t_seconds,
            uncertainty_seconds,
            source: &source,
        };
        match extended::modern_planets_ut1(eph, &targets, time) {
            Ok(r) => (
                Some((
                    extended_epoch(r.epoch),
                    r.positions
                        .into_iter()
                        .map(|p| {
                            (
                                name(p.target).expect("supported planet").into(),
                                coordinates(p.ecliptic),
                                coordinates(p.equatorial),
                            )
                        })
                        .collect(),
                )),
                None,
            ),
            Err(e) => (None, Some(extended_error(e))),
        }
    }
    fn chiron(
        &mut self,
        jd_ut1: f64,
        delta_t_seconds: f64,
        uncertainty_seconds: f64,
        source: String,
    ) -> ChironOutput {
        let Some(eph) = self.eph.as_mut() else {
            return (None, Some(fail("ENGINE_CLOSED", "Engine is closed")));
        };
        let Some(spk) = self.chiron.as_ref() else {
            return (None, Some(fail("SPK_REQUIRED", "Load a Chiron SPK first")));
        };
        let time = Ut1Time {
            jd_ut1,
            delta_t_seconds,
            uncertainty_seconds,
            source: &source,
        };
        match extended::chiron_ut1(eph, spk, time) {
            Ok(r) => (
                Some((
                    extended_epoch(r.epoch),
                    coordinates(r.ecliptic),
                    coordinates(r.equatorial),
                )),
                None,
            ),
            Err(e) => (None, Some(extended_error(e))),
        }
    }
    fn star(
        &mut self,
        values: [f64; 7],
        solar_deflection: bool,
        jd_ut1: f64,
        delta_t_seconds: f64,
        uncertainty_seconds: f64,
        source: String,
    ) -> StarOutput {
        let Some(eph) = self.eph.as_mut() else {
            return (None, Some(fail("ENGINE_CLOSED", "Engine is closed")));
        };
        let entry = FixedStarCatalogEntry {
            epoch_tdb: JulianDateTdb(values[0]),
            right_ascension_deg: values[1],
            declination_deg: values[2],
            proper_motion_ra_cos_dec_mas_per_year: values[3],
            proper_motion_dec_mas_per_year: values[4],
            parallax_mas: values[5],
            radial_velocity_km_per_second: values[6],
        };
        let time = Ut1Time {
            jd_ut1,
            delta_t_seconds,
            uncertainty_seconds,
            source: &source,
        };
        match extended::star_ut1(eph, entry, solar_deflection, time) {
            Ok(r) => (
                Some((
                    extended_epoch(r.epoch),
                    coordinates(r.ecliptic),
                    r.solar_deflection,
                )),
                None,
            ),
            Err(e) => (None, Some(extended_error(e))),
        }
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
    m.add_class::<NativeStarCatalog>()?;
    Ok(())
}
