# Planetary v1 Rust contract

This document defines the compatibility boundary for the planetary MVP. The
official stable package is available as the [planetary-v1.0.0 release](https://github.com/Cesare-ml/VirgoStars-Ephemeris/releases/tag/planetary-v1.0.0)
and Git tag. It does
not promote the remainder of the crate, the older experimental Node binding,
stellar calculations, SPK support, Desktop or the web server to stable.
The separately scoped [Node planetary interface](PLANETARY_NODE_V1.md) calls
this same contract; it does not stabilize the older Node facade.

## Input and data

The `virgostars-planetary` crate's `calculate_ut1` takes a caller-opened classic JPL DE441 reader,
a nonempty ordered selection from `PLANETS` with no duplicates, and explicit
`Ut1Time`. The ten targets are Sun, Moon, Mercury, Venus and the **system
barycenters** of Mars through Pluto. Earth, planetary centers beyond Venus,
stars and astrological points are outside this contract. No kernel is bundled,
downloaded or silently substituted. The caller identifies and verifies the
source and hash of the data it supplies; the API does not authenticate it.

The input is a Julian Date in **UT1**, not UTC or local civil time. The caller
supplies ΔT = TT−UT1 in seconds, a descriptive source and nonnegative
uncertainty. This uncertainty is the caller's assertion, not a calculated
angular error or confidence interval. TT is obtained from UT1 and ΔT; TDB uses
the existing leading periodic approximation. Historical civil-time conversion,
timezone selection, measured ΔT, leap seconds and automatic model selection are
outside this interface.

The accepted UT1 interval is the proleptic Gregorian astronomical-year range
**−12999 through 3999**, with astronomical year zero. The start of −12999 is
inclusive and the start of 4000 is exclusive. Kernel coverage, light-time and
neighboring rate samples can impose narrower bounds. A valid date or successful
read does not promise physical accuracy at that epoch.

## Output and error behavior

The result contains the original UT1, derived TT/TDB, ΔT, uncertainty and
source, and one result per requested body in request order. Directions are
geocentric apparent mixed ecliptic/equinox of date using the Vondrák long-term
equator with direct obliquity and extrapolated nutation. The pipeline includes
light-time, solar deflection and annual aberration. It excludes topocentric
parallax, atmospheric refraction, planetary deflection and conversion of outer
system barycenters to body centers. Right ascension and declination use the
corresponding equator of date. Directions are degrees and distance is AU.

The `compatibility_*` speed fields use the explicitly selected Swiss-compatible
candidate conventions; angular speeds are degrees/TDB day and radial speed is
AU/TDB day. **They are not derivatives of the returned positions.** The
`radial_correction_applied` flag reports whether that candidate correction was
used; it is not applied to the Sun. No unadvertised astrological interpretation
or favorable/unfavorable judgment is included.

The call returns all requested bodies or an error, never a partial set.
`ErrorKind` classifies invalid selection/source/time, range, orientation and
calculation errors. `target()` identifies a body when a per-body calculation
failed. The chained underlying error is diagnostic and its text is not a
versioned machine-readable contract. Opening a reader can independently fail
with a DE441 reader error. No error triggers an implicit fallback.

```rust,no_run
use virgostars_planetary::{calculate_ut1, De441, Ut1Time, PLANETS};

let mut eph = De441::open("de441.eph")?;
let time = Ut1Time {
    jd_ut1: 2_451_545.0,
    delta_t_seconds: 64.0,
    uncertainty_seconds: 2.0,
    source: "example estimate",
};
let result = calculate_ut1(&mut eph, &PLANETS, time)?;
for position in result.positions {
    println!("{:?}: {}°", position.target, position.ecliptic_longitude_deg);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Evidence and compatibility limits

The [release checkpoint](MVP1_RELEASE_PREPARATION_2026-11-28.md) records fresh
Windows tests with the full DE441 and separately identified JPL/Horizons
reference cases. Swiss 2.09.03 uses the **same** DE441 as this engine. For the
preselected samples, the accepted limits are 1″ in direction, 0.3″/TDB day
for lunar longitude, 0.1″/TDB day for the other selected angular components,
0.0000005 AU/TDB day radially and 15 seconds TDB for sampled stations. Sampled
conformance does not establish a continuous bound, physical ephemeris accuracy,
or the uncertainty of ancient Earth rotation. Solar-neighborhood behavior and
the limited observational meaning of ancient UT1 remain subject to the detailed
evidence and caveats in that checkpoint.

The versioned surface is the `virgostars-planetary` crate, which
reuses the core's `planetary_v1` module, the named `Body` targets and the
caller-supplied classic `De441` reader necessary to invoke it. The crate is
configured `publish = false`: the source distribution is a
Git tag, not a crates.io publication. The underlying core stays at `0.1.0` and
its other public modules remain experimental. `ErrorKind` and output structs are non-exhaustive to permit compatible
additions; consumers must handle unknown error kinds. Changing the established
meaning, units, time scale, corrections or supported targets requires a new
versioned interface or a documented breaking release. Neither this contract nor
the source tag constitutes a release of Desktop.

A Cargo consumer can use:

```toml
virgostars-planetary = { git = "https://github.com/Cesare-ml/VirgoStars-Ephemeris", tag = "planetary-v1.0.0", version = "1.0.0" }
```

Compatible fixes preserve this contract; breaking changes require a new major
version or an explicitly distinct versioned interface. No maintenance period
or schedule is guaranteed by this document.
