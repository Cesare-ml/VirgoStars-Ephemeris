# VirgoStars Planetary v1.0.0

The `planetary-v1.0.0` release defines a stable, narrowly scoped Rust API for
the planetary MVP. It is distributed as Git source through this release's tag;
`virgostars-planetary` is configured `publish = false` and is not published to
crates.io. The underlying `virgostars-ephemeris-core` remains version 0.1.0;
its other APIs, Node bindings, SPK, stars and Desktop are not declared stable by
this release. See the [contract](PLANETARY_V1_CONTRACT.md) for usage, error
behavior and compatibility.

The caller supplies a classic DE441 file, Julian Date UT1, ΔT = TT−UT1,
its source and uncertainty. There is no bundled kernel, download, implicit
fallback or built-in historical ΔT guarantee. The accepted UT1 range is
astronomical Gregorian years −12999 through 3999; actual file coverage and
neighboring samples can narrow it. Results are geocentric apparent mixed
ecliptic/equinox of date and corresponding equatorial coordinates, in degrees
and AU. Mars through Pluto are system barycenters. The compatibility rates are
in degrees/TDB day and AU/TDB day and are not derivatives of the reported
positions. Details and corrections are in the contract.

## Verification and limitations

- Windows workspace formatting, tests and strict Clippy passed; Linux CI on the
  package PR passed. An independent Cargo consumer fetched the package by Git
  revision and calculated all ten targets using a locally supplied real DE441.
- Real-file tests covered both exact UT1 endpoints and J2000, with explicit
  synthetic ΔT. Separate JPL Horizons vector fixtures exercised light-time.
- Fresh sampled comparisons with Swiss 2.09.03 using the same DE441 passed the
  selected limits: 5,480 apparent directions (maximum 0.002231148 arcsecond),
  194 lunar-longitude rates (maximum 0.270162 arcsecond/TDB day), 608 other
  angular rates (maximum 0.024042 arcsecond/TDB day), 320 radial rates (maximum
  0.000000231740 AU/TDB day) and 96 station times (maximum 11.536 seconds TDB).
  Swiss used approximate TT. These samples are not continuous error bounds or
  independent validation of the shared ephemeris or historical Earth rotation.
- The full file was supplied separately and read locally. Its SHA-256 was
  `476096486def4e41bfceb29aa27f50784da0bce318902bcf7b88caad058cd4da`;
  no kernel is included in this repository. The [preparation checkpoint](MVP1_RELEASE_PREPARATION_2026-11-28.md)
  records commands, source revisions, thresholds and report hashes; its
  candidate-status statements describe that earlier point in time.

The source is licensed under [CPAL-1.0](../LICENSE), including the applicable
VirgoStars attribution. External data and dependencies have their own terms;
the release does not redistribute the DE441 file. No NASA/JPL, NAIF or
Astrodienst endorsement is implied.
