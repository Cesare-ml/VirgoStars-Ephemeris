// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): exercise the public package with a real DE441.
use virgostars_planetary::{calculate_ut1, Body, De441, ErrorKind, Ut1Time};

#[test]
#[ignore = "requires caller-supplied classic DE441 covering J2000"]
fn package_returns_ordered_explicit_planetary_data_and_errors() {
    let mut eph = De441::open(std::env::var_os("DE441_PATH").expect("DE441_PATH required"))
        .expect("classic DE441 required");
    let time = Ut1Time {
        jd_ut1: 2_451_545.0,
        delta_t_seconds: 64.0,
        uncertainty_seconds: 2.0,
        source: "synthetic example",
    };
    let result = calculate_ut1(
        &mut eph,
        &[Body::PlutoBarycenter, Body::Moon, Body::Sun],
        time,
    )
    .expect("J2000 planetary result");
    assert_eq!(result.epoch.jd_ut1, time.jd_ut1);
    assert_eq!(result.epoch.delta_t_seconds, 64.0);
    assert_eq!(result.epoch.uncertainty_seconds, 2.0);
    assert_eq!(result.epoch.delta_t_source, "synthetic example");
    assert_eq!(
        result
            .positions
            .iter()
            .map(|p| p.target)
            .collect::<Vec<_>>(),
        [Body::PlutoBarycenter, Body::Moon, Body::Sun]
    );
    // Coarse J2000 sanity values only, not an independent precision assessment.
    assert!((result.positions[1].ecliptic_longitude_deg - 223.32).abs() < 0.03);
    assert!((result.positions[2].ecliptic_longitude_deg - 280.37).abs() < 0.02);
    assert!(result
        .positions
        .iter()
        .all(|p| p.compatibility_longitude_deg_per_tdb_day.is_finite()));
    assert!(!result.positions[2].radial_correction_applied);
    let error = calculate_ut1(&mut eph, &[Body::Earth], time).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidTargets);
    assert_eq!(error.target(), None);
}

#[test]
#[ignore = "requires DE441_SLICE_PATH with the 1000–2200 Desktop base"]
fn package_reports_missing_coverage_without_a_fallback() {
    let mut eph = De441::open(std::env::var_os("DE441_SLICE_PATH").expect("slice path required"))
        .expect("classic DE441 slice required");
    let error = calculate_ut1(
        &mut eph,
        &[Body::Sun],
        Ut1Time {
            jd_ut1: 2_050_000.0,
            delta_t_seconds: 69.0,
            uncertainty_seconds: 2.0,
            source: "synthetic example",
        },
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Calculation);
    assert_eq!(error.target(), Some(Body::Sun));
    assert!(std::error::Error::source(&error).is_some());
}
