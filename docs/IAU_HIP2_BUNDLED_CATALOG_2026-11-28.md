# IAU/HIP2 package subset — validation record

The owner confirmed authorization for commercial redistribution of Hipparcos
data. The package candidate uses IAU-CSN 2022 names and HIP identifiers and
Hipparcos new-reduction I/311 astrometry. It does not redistribute the larger
Swiss/NEC-derived local candidate, Swiss/NEC aliases, Gaia rows, measured
radial velocities, magnitudes or ephemeris kernels. See the
[data notice](../bindings/planetary-python/python/virgostars_planetary/data/README.md)
for sources and separate terms.

From 411 unique IAU names with HIP identifiers, 280 have HIP2 astrometry
passing the strict numerical filter and nine use the previously approved
traditional filter. The remaining 122 are searchable identities without
astrometry. The strict and traditional filter rules and limits are documented
in `MVP1_FIXED_STARS_2026-11-16.md`; they are not individual accuracy or
component-identity certification. HIP2 supplies no radial velocity: callers
must explicitly choose rejection or an assumed zero and results report the
assumption. In particular, Sirius is name-only in this subset.

The local deterministic generator was run twice on the two input files with
SHA-256 values documented in the data notice; both JSON outputs matched
`223cebd1c9b19c0338ece91ec2d338a49503d54f30b30f79f0b8c606aad20599`.
The generator test checks source identities, missing astrometry and radial
velocity, output digest and aggregate counts. The data and documentation are
included in Python wheels and the npm candidate; Node and Python look up all
411 names and identifiers in tests.

## Independent observational diagnostic

The 280 strict entries were queried by HIP ID against the Gaia DR3
`hipparcos2_best_neighbour` and `gaia_source` tables at the Gaia ARI TAP
service, using the same fields and comparison model documented in
`GAIA_DR3_STRICT_CATALOG_DIAGNOSTIC_2026-11-28.md`. The local strict TSV
SHA-256 is `03ce8144cd50a830f4f7b976006ee2e053821ee4652e5f85e6f1dddbd1c0b8ef`;
the local Gaia CSV SHA-256 is
`1578898c6e888bd63553401b6cd2b90cea944a19c504bddc1136e0bd4e5f0408`.
Neither local file is bundled. Reproduce the arithmetic with:

```text
cargo run --locked -p virgostars-planetary --example audit_gaia_hip2 -- <strict.tsv> <gaia.csv> TCB_JD_AS_TDB_JD_APPROXIMATION
```

The output was 203 matches, 77 unmatched, 197 at or below 0.1 arcsecond,
six above 0.1 arcsecond and one above 1 arcsecond; the maximum was about
2.6986 arcseconds. The six require individual investigation. This is a
single-epoch geometric barycentric ICRS direction diagnostic with explicit
zero radial velocity, not an accuracy threshold or independent identification
proof. Gaia J2016.0 TCB is approximated as the same numeric JD in TDB; no
apparent-position corrections are included. The nine traditional solutions
are outside this 280-star Gaia check. The engine's separate 16-star comparison
used measured velocities and does not certify the zero-velocity assumption or
catalog-wide accuracy.

## Binding and build checks

On Windows, `cargo fmt --all -- --check`, `cargo test --workspace --locked
--offline`, and `cargo clippy --workspace --all-targets --locked --offline --
-D warnings` passed. Both genuine HIP2 tests and the DE441 stellar deflection
test passed. Node tests with DE441 passed 13 cases with two optional cases
skipped (Chiron SPK and backend integration); TypeScript checking passed.
Python wheels installed in isolated Python 3.10 and 3.12 environments and the
source-built wheel passed the nine-test suite with two optional tests skipped
(Chiron SPK and separate Rust-reference executable). Regulus and Vega produced
identical six-coordinate Node/Python results against the same DE441 file,
with zero radial velocity explicitly selected. That parity shares one Rust
core and is not independent astronomical validation.
