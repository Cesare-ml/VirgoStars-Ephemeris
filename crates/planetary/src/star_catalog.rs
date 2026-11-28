// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): add a validated offline stellar-identity index.
//! An index over explicit star records. It performs no network access and does
//! not include a real catalog. Source and identity quality remain the caller's
//! responsibility; index validation does not certify scientific correctness.

use crate::{
    extended::{self, FixedStarCatalogEntry, JulianDateTdb},
    De441, Ut1Time,
};
use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    io::{Read, Seek},
};

/// A named identity can exist even when astrometry is incomplete.
#[derive(Clone, Debug)]
pub struct StarRecord {
    pub name: String,
    pub identifier: String,
    pub aliases: Vec<String>,
    pub provenance: String,
    pub astrometry: Option<StarAstrometry>,
}

/// ICRS astrometry at the catalog epoch, expressed as Julian Date TDB. Proper
/// motion in RA is μα* = μα cos δ. A missing radial velocity is not silently
/// represented as a measurement.
#[derive(Clone, Debug)]
pub struct StarAstrometry {
    pub epoch_tdb: f64,
    pub right_ascension_deg: f64,
    pub declination_deg: f64,
    pub proper_motion_ra_cos_dec_mas_per_year: f64,
    pub proper_motion_dec_mas_per_year: f64,
    pub parallax_mas: f64,
    pub radial_velocity_km_per_second: Option<f64>,
}

/// Explicit behavior if the record has no radial-velocity measurement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingRadialVelocity {
    Reject,
    AssumeZero,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CatalogErrorKind {
    InvalidRecord,
    DuplicateIdentifier,
    DuplicateName,
    NotFound,
    AmbiguousName,
    MissingAstrometry,
    MissingRadialVelocity,
    Calculation,
}

#[derive(Debug)]
pub struct CatalogError {
    kind: CatalogErrorKind,
    message: String,
    source: Option<extended::ExtendedError>,
}
impl CatalogError {
    pub fn kind(&self) -> CatalogErrorKind {
        self.kind
    }
    fn new(kind: CatalogErrorKind, message: impl fmt::Display) -> Self {
        Self {
            kind,
            message: message.to_string(),
            source: None,
        }
    }
}
impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl Error for CatalogError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_ref()
            .map(|source| source as &(dyn Error + 'static))
    }
}

/// Unicode lowercase and whitespace normalization only; no guessed spelling,
/// accent folding, Greek-letter transliteration or fuzzy matching is applied.
fn key(name: &str) -> Option<String> {
    if name.len() > 256 || name.chars().any(char::is_control) {
        return None;
    }
    let result = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

/// A deterministic immutable name index. Ambiguous aliases are exposed as
/// multiple candidates and never resolved to an arbitrary object.
pub struct StarCatalog {
    records: Vec<StarRecord>,
    names: BTreeMap<String, Vec<usize>>,
}
impl StarCatalog {
    pub fn new(records: Vec<StarRecord>) -> Result<Self, CatalogError> {
        let mut names = BTreeMap::new();
        let mut identifiers = BTreeMap::new();
        let mut canonical = BTreeMap::new();
        for (index, record) in records.iter().enumerate() {
            let id = key(&record.identifier).ok_or_else(|| {
                CatalogError::new(
                    CatalogErrorKind::InvalidRecord,
                    "a nonempty identifier is required",
                )
            })?;
            if key(&record.name).is_none() || key(&record.provenance).is_none() {
                return Err(CatalogError::new(
                    CatalogErrorKind::InvalidRecord,
                    "a name and provenance are required",
                ));
            }
            if let Some(a) = &record.astrometry {
                let vals = [
                    a.epoch_tdb,
                    a.right_ascension_deg,
                    a.declination_deg,
                    a.proper_motion_ra_cos_dec_mas_per_year,
                    a.proper_motion_dec_mas_per_year,
                    a.parallax_mas,
                ];
                if !vals.iter().all(|v| v.is_finite())
                    || !(0.0..360.0).contains(&a.right_ascension_deg)
                    || a.declination_deg.abs() >= 90.0
                    || !(0.001..=10_000.0).contains(&a.parallax_mas)
                    || a.radial_velocity_km_per_second
                        .is_some_and(|v| !v.is_finite() || v.abs() >= 299_792.458)
                {
                    return Err(CatalogError::new(
                        CatalogErrorKind::InvalidRecord,
                        "invalid stellar astrometry",
                    ));
                }
            }
            if identifiers.insert(id, index).is_some() {
                return Err(CatalogError::new(
                    CatalogErrorKind::DuplicateIdentifier,
                    "duplicate object identifier",
                ));
            }
            let primary = key(&record.name).expect("validated name");
            if canonical.insert(primary, index).is_some() {
                return Err(CatalogError::new(
                    CatalogErrorKind::DuplicateName,
                    "duplicate canonical name",
                ));
            }
            for candidate in std::iter::once(&record.name)
                .chain(std::iter::once(&record.identifier))
                .chain(&record.aliases)
            {
                let name = key(candidate).ok_or_else(|| {
                    CatalogError::new(CatalogErrorKind::InvalidRecord, "empty or invalid name")
                })?;
                let indices: &mut Vec<usize> = names.entry(name).or_default();
                if !indices.contains(&index) {
                    indices.push(index);
                }
            }
        }
        Ok(Self { records, names })
    }
    pub fn len(&self) -> usize {
        self.records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
    pub fn lookup(&self, name: &str) -> Result<&StarRecord, CatalogError> {
        let indices = key(name)
            .and_then(|n| self.names.get(&n))
            .ok_or_else(|| CatalogError::new(CatalogErrorKind::NotFound, "star name not found"))?;
        if indices.len() != 1 {
            return Err(CatalogError::new(
                CatalogErrorKind::AmbiguousName,
                "name refers to multiple catalog records",
            ));
        }
        Ok(&self.records[indices[0]])
    }
    /// Return all matching records in input order, without guessing a component.
    pub fn lookup_candidates(&self, name: &str) -> Vec<&StarRecord> {
        key(name)
            .and_then(|n| self.names.get(&n))
            .map(|indices| indices.iter().map(|i| &self.records[*i]).collect())
            .unwrap_or_default()
    }
    /// Resolve a star and calculate using the existing planetary stellar model.
    pub fn calculate_ut1<R: Read + Seek>(
        &self,
        eph: &mut De441<R>,
        name: &str,
        missing_velocity: MissingRadialVelocity,
        solar_deflection: bool,
        time: Ut1Time<'_>,
    ) -> Result<CatalogPosition, CatalogError> {
        let star = self.lookup(name)?;
        let astrometry = star.astrometry.as_ref().ok_or_else(|| {
            CatalogError::new(
                CatalogErrorKind::MissingAstrometry,
                "stellar astrometry is unavailable",
            )
        })?;
        let (radial_velocity, assumed_zero) =
            match (astrometry.radial_velocity_km_per_second, missing_velocity) {
                (Some(v), _) => (v, false),
                (None, MissingRadialVelocity::AssumeZero) => (0.0, true),
                (None, MissingRadialVelocity::Reject) => {
                    return Err(CatalogError::new(
                        CatalogErrorKind::MissingRadialVelocity,
                        "radial velocity is unavailable",
                    ))
                }
            };
        let entry = FixedStarCatalogEntry {
            epoch_tdb: JulianDateTdb(astrometry.epoch_tdb),
            right_ascension_deg: astrometry.right_ascension_deg,
            declination_deg: astrometry.declination_deg,
            proper_motion_ra_cos_dec_mas_per_year: astrometry.proper_motion_ra_cos_dec_mas_per_year,
            proper_motion_dec_mas_per_year: astrometry.proper_motion_dec_mas_per_year,
            parallax_mas: astrometry.parallax_mas,
            radial_velocity_km_per_second: radial_velocity,
        };
        let position =
            extended::star_ut1(eph, entry, solar_deflection, time).map_err(|e| CatalogError {
                kind: CatalogErrorKind::Calculation,
                message: e.to_string(),
                source: Some(e),
            })?;
        Ok(CatalogPosition {
            name: star.name.clone(),
            identifier: star.identifier.clone(),
            provenance: star.provenance.clone(),
            radial_velocity_assumed_zero: assumed_zero,
            position,
        })
    }
}

#[derive(Clone, Debug)]
pub struct CatalogPosition {
    pub name: String,
    pub identifier: String,
    pub provenance: String,
    pub radial_velocity_assumed_zero: bool,
    pub position: extended::StarPosition,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn star(name: &str, id: &str) -> StarRecord {
        StarRecord {
            name: name.into(),
            identifier: id.into(),
            aliases: vec![],
            provenance: "fictional test record".into(),
            astrometry: Some(StarAstrometry {
                epoch_tdb: 2_451_545.0,
                right_ascension_deg: 90.0,
                declination_deg: 20.0,
                proper_motion_ra_cos_dec_mas_per_year: 10.0,
                proper_motion_dec_mas_per_year: -20.0,
                parallax_mas: 10.0,
                radial_velocity_km_per_second: None,
            }),
        }
    }
    #[test]
    fn exact_lookup_normalizes_case_and_whitespace_without_guessing() {
        let mut s = star("Test Star", "FIC 1");
        s.aliases.push("α Test".into());
        let c = StarCatalog::new(vec![s]).unwrap();
        assert_eq!(c.lookup("  TEST   star ").unwrap().identifier, "FIC 1");
        assert_eq!(c.lookup("fic 1").unwrap().name, "Test Star");
        assert_eq!(c.lookup("Α TEST").unwrap().name, "Test Star");
        assert_eq!(
            c.lookup("alpha test").unwrap_err().kind(),
            CatalogErrorKind::NotFound
        );
        assert_eq!(
            c.lookup("  ").unwrap_err().kind(),
            CatalogErrorKind::NotFound
        );
    }
    #[test]
    fn conflicting_identities_and_invalid_astrometry_are_rejected() {
        let a = star("Alpha", "FIC 1");
        let mut b = star("Beta", "FIC 2");
        b.aliases.push(" ALPHA ".into());
        let c = StarCatalog::new(vec![a.clone(), b]).unwrap();
        assert_eq!(
            c.lookup("alpha").unwrap_err().kind(),
            CatalogErrorKind::AmbiguousName
        );
        assert_eq!(c.lookup_candidates("alpha").len(), 2);
        assert_eq!(
            StarCatalog::new(vec![a.clone(), star("alpha", "FIC 3")])
                .err()
                .unwrap()
                .kind(),
            CatalogErrorKind::DuplicateName
        );
        assert_eq!(
            StarCatalog::new(vec![a.clone(), star("Beta", "fic 1")])
                .err()
                .unwrap()
                .kind(),
            CatalogErrorKind::DuplicateIdentifier
        );
        let mut b = star("Beta", "FIC 2");
        b.astrometry.as_mut().unwrap().parallax_mas = -1.0;
        assert_eq!(
            StarCatalog::new(vec![a, b]).err().unwrap().kind(),
            CatalogErrorKind::InvalidRecord
        );
    }
    #[test]
    #[ignore = "requires DE441_PATH with a classic DE441 covering J2000"]
    fn missing_radial_velocity_requires_an_explicit_policy() {
        let mut incomplete = star("Unmeasured", "FIC 2");
        incomplete.astrometry = None;
        let catalog = StarCatalog::new(vec![star("Fictional", "FIC 1"), incomplete]).unwrap();
        let mut eph =
            De441::open(std::env::var_os("DE441_PATH").expect("DE441_PATH required")).unwrap();
        let time = Ut1Time {
            jd_ut1: 2_451_545.0,
            delta_t_seconds: 64.0,
            uncertainty_seconds: 2.0,
            source: "test",
        };
        assert!(catalog.lookup("Unmeasured").unwrap().astrometry.is_none());
        let error = catalog
            .calculate_ut1(
                &mut eph,
                "Unmeasured",
                MissingRadialVelocity::AssumeZero,
                true,
                time,
            )
            .unwrap_err();
        assert_eq!(error.kind(), CatalogErrorKind::MissingAstrometry);
        let error = catalog
            .calculate_ut1(
                &mut eph,
                "Fictional",
                MissingRadialVelocity::Reject,
                true,
                time,
            )
            .unwrap_err();
        assert_eq!(error.kind(), CatalogErrorKind::MissingRadialVelocity);
        let result = catalog
            .calculate_ut1(
                &mut eph,
                "fictional",
                MissingRadialVelocity::AssumeZero,
                true,
                time,
            )
            .unwrap();
        assert!(result.radial_velocity_assumed_zero);
        assert!(result.position.ecliptic.longitude_deg.is_finite());
        assert_eq!(result.name, "Fictional");
        assert_eq!(result.provenance, "fictional test record");
    }

    /// Local integration check of project-prepared identities and the real
    /// caller-supplied HIP2 file. This is not independent validation of either
    /// the identities or the astronomical measurements.
    #[test]
    #[ignore = "requires STAR_INDEX_TSV and HIP2_PATH; external data are not distributed"]
    fn project_identity_index_loads_with_explicit_hip2_data() {
        use std::{fs::File, io::BufReader};
        use virgostars_ephemeris_core::hipparcos::{read_hip2_selected, HIP2_EPOCH_JD};

        let identities = std::fs::read_to_string(
            std::env::var_os("STAR_INDEX_TSV").expect("STAR_INDEX_TSV required"),
        )
        .unwrap();
        let rows: Vec<Vec<&str>> = identities
            .lines()
            .map(|line| line.split('\t').collect())
            .collect();
        let hips: Vec<u32> = rows
            .iter()
            .filter_map(|row| row[1].strip_prefix("HIP "))
            .map(|id| id.parse().expect("numeric HIP identifier"))
            .collect();
        let hip_file =
            File::open(std::env::var_os("HIP2_PATH").expect("HIP2_PATH required")).unwrap();
        let hip_data = read_hip2_selected(BufReader::new(hip_file), &hips).unwrap();
        let by_hip: BTreeMap<u32, _> = hip_data
            .into_iter()
            .map(|record| (record.hip, record))
            .collect();
        let records = rows
            .iter()
            .map(|row| {
                assert!(row.len() >= 3);
                let velocity = if row[2].is_empty() {
                    None
                } else {
                    Some(row[2].parse::<f64>().unwrap())
                };
                let astrometry = row[1]
                    .strip_prefix("HIP ")
                    .and_then(|hip| by_hip.get(&hip.parse::<u32>().unwrap()))
                    .filter(|hip| {
                        (0.001..=10_000.0).contains(&hip.parallax_mas)
                            && hip.dec_rad.abs() < std::f64::consts::FRAC_PI_2
                    })
                    .map(|hip| StarAstrometry {
                        epoch_tdb: HIP2_EPOCH_JD,
                        right_ascension_deg: hip.ra_rad.to_degrees(),
                        declination_deg: hip.dec_rad.to_degrees(),
                        proper_motion_ra_cos_dec_mas_per_year: hip.pm_ra_cos_dec_mas_per_year,
                        proper_motion_dec_mas_per_year: hip.pm_dec_mas_per_year,
                        parallax_mas: hip.parallax_mas,
                        radial_velocity_km_per_second: velocity,
                    });
                StarRecord {
                    name: row[0].to_string(),
                    identifier: row[1].to_string(),
                    aliases: row[3..].iter().map(|v| (*v).to_string()).collect(),
                    provenance: "project local identity manifest and caller-provided HIP2".into(),
                    astrometry,
                }
            })
            .collect();
        let catalog = StarCatalog::new(records).unwrap();
        assert_eq!(catalog.len(), rows.len());
        assert!(catalog.len() > 1_000);
        for row in &rows {
            for name in std::iter::once(row[0])
                .chain(std::iter::once(row[1]))
                .chain(row[3..].iter().copied())
            {
                assert!(catalog
                    .lookup_candidates(name)
                    .iter()
                    .any(|star| star.identifier == row[1]));
            }
        }
        assert_eq!(catalog.lookup("Regulus").unwrap().identifier, "HIP 49669");
        assert_eq!(catalog.lookup("HIP 49669").unwrap().name, "Regulus");
        assert!(catalog.lookup("Regulus").unwrap().astrometry.is_some());
    }
}
