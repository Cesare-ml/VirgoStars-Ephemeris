// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): prepare explicit local stellar records from HIP2.
//! Offline converter for project-prepared identity TSV and caller-supplied HIP2.
//! No source data is bundled and producing a file does not grant data rights.
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs::File,
    io::{BufReader, Read},
};
use virgostars_ephemeris_core::hipparcos::{
    accepts_experimental_hip2, read_hip2_selected, Hip2QualityPolicy, RadialVelocity,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 3 || !["strict", "traditional", "experimental"].contains(&args[2].as_str()) {
        return Err("usage: export_local_star_catalog <identity.tsv> <hip2.dat> <strict|traditional|experimental>".into());
    }
    let mut input = String::new();
    File::open(&args[0])?.read_to_string(&mut input)?;
    let rows: Vec<Vec<&str>> = input
        .lines()
        .map(|line| line.split('\t').collect())
        .collect();
    let mut hips = Vec::new();
    for row in &rows {
        if row.len() < 3 || row[0].is_empty() || row[1].is_empty() {
            return Err("invalid identity row".into());
        }
        if let Some(hip) = row[1].strip_prefix("HIP ") {
            hips.push(hip.parse::<u32>()?);
        }
        if !row[2].is_empty() && !row[2].parse::<f64>()?.is_finite() {
            return Err("invalid radial velocity".into());
        }
    }
    let data = read_hip2_selected(BufReader::new(File::open(&args[1])?), &hips)?;
    let indexed: BTreeMap<u32, _> = data
        .into_iter()
        .map(|record| (record.hip, record))
        .collect();
    let mut output = Vec::with_capacity(rows.len());
    for row in rows {
        let rv = if row[2].is_empty() {
            None
        } else {
            Some(row[2].parse::<f64>()?)
        };
        let record = row[1]
            .strip_prefix("HIP ")
            .and_then(|id| id.parse::<u32>().ok())
            .and_then(|id| indexed.get(&id));
        let permitted = record.is_some_and(|r| {
            (0.001..=10_000.0).contains(&r.parallax_mas)
                && r.dec_rad.abs() < std::f64::consts::FRAC_PI_2
                && match args[2].as_str() {
                    "strict" => Hip2QualityPolicy::STRICT.accepts(r),
                    "traditional" => Hip2QualityPolicy::TRADITIONAL_STARS.accepts(r),
                    "experimental" => accepts_experimental_hip2(r),
                    _ => false,
                }
        });
        let mut fields = vec![row[0].to_string(), row[1].to_string(), row[2].to_string()];
        if permitted {
            let entry = record.expect("accepted record").to_catalog_entry(
                rv.map_or(RadialVelocity::AssumedZero, RadialVelocity::Measured),
            )?;
            fields.extend(
                [
                    entry.epoch_tdb.0,
                    entry.right_ascension_deg,
                    entry.declination_deg,
                    entry.proper_motion_ra_cos_dec_mas_per_year,
                    entry.proper_motion_dec_mas_per_year,
                    entry.parallax_mas,
                ]
                .into_iter()
                .map(|v| v.to_string()),
            );
        } else {
            fields.extend(std::iter::repeat_n(String::new(), 6));
        }
        fields.extend(row[3..].iter().map(|s| (*s).to_string()));
        output.push(fields.join("\t"));
    }
    println!("quality\t{}", args[2]);
    for line in output {
        println!("{line}");
    }
    Ok(())
}
