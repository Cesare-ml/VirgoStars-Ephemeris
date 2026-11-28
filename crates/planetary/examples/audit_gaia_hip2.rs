// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): compare local stellar propagation with Gaia DR3.
//! Offline observational diagnostic. Input Gaia data and output rows must stay
//! local unless their separate redistribution terms have been reviewed.
use std::{collections::BTreeMap, env, error::Error, fs};
use virgostars_ephemeris_core::{
    de441::JulianDateTdb,
    fixed_star::{propagate_star_icrs_astrometric, FixedStarCatalogEntry},
};

const HEADER: &str = "original_ext_source_id,source_id,angular_distance,number_of_neighbours,xm_flag,ra,dec,ra_error,dec_error,parallax,pmra,pmdec,radial_velocity,ruwe";
const J2016_TCB_AS_TDB: f64 = 2_457_389.0;

fn finite(value: &str) -> Result<f64, Box<dyn Error>> {
    let number: f64 = value.parse()?;
    if !number.is_finite() {
        return Err("non-finite number".into());
    }
    Ok(number)
}

fn separation_arcsec(ra1: f64, dec1: f64, ra2: f64, dec2: f64) -> f64 {
    let (ra1, dec1, ra2, dec2) = (
        ra1.to_radians(),
        dec1.to_radians(),
        ra2.to_radians(),
        dec2.to_radians(),
    );
    let h = ((dec2 - dec1) / 2.0).sin().powi(2)
        + dec1.cos() * dec2.cos() * ((ra2 - ra1) / 2.0).sin().powi(2);
    2.0 * h.clamp(0.0, 1.0).sqrt().asin().to_degrees() * 3600.0
}

type DiagnosticMatches = BTreeMap<u32, (f64, bool, u32, Option<f64>)>;
fn audit(input: &str, gaia: &str) -> Result<(usize, DiagnosticMatches), Box<dyn Error>> {
    let mut lines = input.lines();
    if !matches!(
        lines.next(),
        Some("quality\tstrict" | "quality\ttraditional" | "quality\texperimental")
    ) {
        return Err("expected explicit strict, traditional or experimental HIP2 input".into());
    }
    let mut candidates = BTreeMap::new();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        if row.len() < 9 || row[0].is_empty() {
            return Err("invalid stellar input row".into());
        }
        if row[3..9].iter().all(|x| x.is_empty()) {
            continue;
        }
        if row[3..9].iter().any(|x| x.is_empty()) {
            return Err("incomplete astrometry".into());
        }
        let hip: u32 = row[1]
            .strip_prefix("HIP ")
            .ok_or("expected HIP identity")?
            .parse()?;
        let radial_velocity = if row[2].is_empty() {
            0.0
        } else {
            finite(row[2])?
        };
        let entry = FixedStarCatalogEntry {
            epoch_tdb: JulianDateTdb(finite(row[3])?),
            right_ascension_deg: finite(row[4])?,
            declination_deg: finite(row[5])?,
            proper_motion_ra_cos_dec_mas_per_year: finite(row[6])?,
            proper_motion_dec_mas_per_year: finite(row[7])?,
            parallax_mas: finite(row[8])?,
            radial_velocity_km_per_second: radial_velocity,
        };
        if candidates.insert(hip, (entry, row[2].is_empty())).is_some() {
            return Err("duplicate HIP".into());
        }
    }
    let mut rows = gaia.lines();
    if rows.next() != Some(HEADER) {
        return Err("unexpected Gaia CSV header".into());
    }
    let mut seen = BTreeMap::new();
    for row in rows {
        let fields: Vec<_> = row.split(',').collect();
        if fields.len() != 14 {
            return Err("invalid Gaia CSV row".into());
        }
        let hip: u32 = fields[0].parse()?;
        if !fields[1].bytes().all(|v| v.is_ascii_digit()) || fields[1].is_empty() {
            return Err("invalid Gaia ID".into());
        }
        let (entry, assumed_zero) = candidates
            .get(&hip)
            .ok_or("Gaia returned an unrequested HIP")?;
        let predicted = propagate_star_icrs_astrometric(*entry, JulianDateTdb(J2016_TCB_AS_TDB))?;
        let ra = finite(fields[5])?;
        let dec = finite(fields[6])?;
        if !(0.0..360.0).contains(&ra) || dec.abs() >= 90.0 {
            return Err("invalid Gaia coordinates".into());
        }
        let separation = separation_arcsec(
            predicted.right_ascension_deg,
            predicted.declination_deg,
            ra,
            dec,
        );
        let neighbours: u32 = fields[3].parse()?;
        let ruwe = if fields[13].is_empty() {
            None
        } else {
            let value = finite(fields[13])?;
            if value <= 0.0 {
                return Err("invalid Gaia RUWE".into());
            }
            Some(value)
        };
        if seen
            .insert(hip, (separation, *assumed_zero, neighbours, ruwe))
            .is_some()
        {
            return Err("duplicate Gaia match".into());
        }
    }
    Ok((candidates.len(), seen))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if !(3..=4).contains(&args.len())
        || args[2] != "TCB_JD_AS_TDB_JD_APPROXIMATION"
        || (args.len() == 4 && args[3] != "--details")
    {
        return Err("usage: audit_gaia_hip2 <local-astrometry.tsv> <gaia.csv> TCB_JD_AS_TDB_JD_APPROXIMATION [--details]".into());
    }
    let (requested, seen) = audit(
        &fs::read_to_string(&args[0])?,
        &fs::read_to_string(&args[1])?,
    )?;
    if args.len() == 4 {
        println!("hip,separation_arcsec,assumed_zero_rv,neighbours,ruwe");
        for (hip, (separation, assumed_zero, neighbours, ruwe)) in &seen {
            println!(
                "{hip},{separation},{assumed_zero},{neighbours},{}",
                ruwe.map_or(String::new(), |v| v.to_string())
            );
        }
        return Ok(());
    }
    println!("requested,matched,missing,le_0_1_arcsec,gt_0_1_arcsec,gt_1_arcsec,max_arcsec,assumed_zero_rv,ruwe_lt_1_4,unique_neighbour");
    let mut max = 0.0_f64;
    for (separation, _, _, _) in seen.values() {
        max = max.max(*separation);
    }
    println!(
        "{},{},{},{},{},{},{},{},{},{}",
        requested,
        seen.len(),
        requested - seen.len(),
        seen.values().filter(|r| r.0 <= 0.1).count(),
        seen.values().filter(|r| r.0 > 0.1).count(),
        seen.values().filter(|r| r.0 > 1.0).count(),
        max,
        seen.values().filter(|r| r.1).count(),
        seen.values()
            .filter(|r| r.3.is_some_and(|v| v < 1.4))
            .count(),
        seen.values().filter(|r| r.2 == 1).count()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spherical_separation_wraps_at_zero_and_handles_the_pole() {
        assert!((separation_arcsec(359.999, 0.0, 0.001, 0.0) - 7.2).abs() < 1e-9);
        assert!(separation_arcsec(0.0, 89.999, 180.0, 89.999) < 8.0);
        assert_eq!(separation_arcsec(12.0, -30.0, 12.0, -30.0), 0.0);
    }
    #[test]
    fn matches_requested_rows_and_rejects_bad_inputs() {
        let stars = "quality\tstrict\nExample\tHIP 1\t\t2457389\t90\t20\t0\t0\t10\n";
        let source = format!("{HEADER}\n1,123,0,1,8,90,20,1,1,10,0,0,,1.0\n");
        let (requested, matches) = audit(stars, &source).unwrap();
        assert_eq!(requested, 1);
        assert_eq!(matches.len(), 1);
        assert!(matches[&1].0 < 1e-8);
        assert!(matches[&1].1);
        assert!(audit(stars, &source.replace("1,123,", "2,123,")).is_err());
        assert!(audit(stars, &source.replace("1.0\n", "-1.0\n")).is_err());
        assert!(audit(&stars.replace("strict", "experimental"), &source).is_ok());
        assert!(audit(&stars.replace("strict", "unrecognized"), &source).is_err());
        assert!(audit(stars, "wrong header\n").is_err());
    }
}
