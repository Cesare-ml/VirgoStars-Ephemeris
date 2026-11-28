// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): test-only Rust reference for Node field mapping.
use virgostars_planetary::{calculate_ut1, De441, Ut1Time, PLANETS};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var_os("DE441_PATH").ok_or("DE441_PATH required")?;
    let jd: f64 = std::env::args().nth(1).ok_or("JD required")?.parse()?;
    let mut eph = De441::open(path)?;
    let set = calculate_ut1(
        &mut eph,
        &PLANETS,
        Ut1Time {
            jd_ut1: jd,
            delta_t_seconds: 64.0,
            uncertainty_seconds: 2.0,
            source: "test reference",
        },
    )?;
    let e = set.epoch;
    println!(
        "{},{},{},{},{},{}",
        e.jd_ut1, e.jd_tt, e.jd_tdb, e.delta_t_seconds, e.uncertainty_seconds, e.delta_t_source
    );
    for p in set.positions {
        println!(
            "{:?},{},{},{},{},{},{},{},{},{}",
            p.target,
            p.ecliptic_longitude_deg,
            p.ecliptic_latitude_deg,
            p.distance_au,
            p.right_ascension_deg,
            p.declination_deg,
            p.compatibility_longitude_deg_per_tdb_day,
            p.compatibility_latitude_deg_per_tdb_day,
            p.compatibility_distance_au_per_tdb_day,
            p.radial_correction_applied
        );
    }
    Ok(())
}
