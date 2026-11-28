# Local HIP2–Gaia DR3 stellar diagnostic — 2026-11-28

**Status: observational diagnostic, not catalog or release certification.**
No Gaia rows or generated catalog are committed here. The owner asked to use
the previously generated catalog and stated that an authorization exists for
Hipparcos or an equivalent catalog; that statement and authorization to prepare
a release do not identify all source-specific redistribution terms.

## Method

The 721 HIP2 entries accepted by the existing `strict` numeric filter were
joined, by HIP, to the Gaia DR3 `hipparcos2_best_neighbour` and `gaia_source`
tables through the [Gaia ARI TAP service](https://gaia.ari.uni-heidelberg.de/tap).
Only the public HIP identifiers were sent. The `best_neighbour` crossmatch
uses catalog positions and is not an independent proof of object identity; its
[algorithm and limitations](https://gaia.aip.de/metadata/gaiadr3/hipparcos2_best_neighbour/)
must be considered. Gaia's observed astrometry is distinct from HIP2's.
Gaia is an ESA mission; its data were processed by the Gaia Data Processing
and Analysis Consortium (DPAC), funded by participating national institutions.

The query selected `original_ext_source_id`, `source_id`, `angular_distance`,
`number_of_neighbours`, `xm_flag`, `ra`, `dec`, `ra_error`, `dec_error`,
`parallax`, `pmra`, `pmdec`, `radial_velocity` and `ruwe` from the joined
tables, filtering the 721 HIP IDs using ADQL `IN (...)`. It used `REQUEST=doQuery`,
`LANG=ADQL`, `FORMAT=csv`, POST to `https://gaia.ari.uni-heidelberg.de/tap/sync`.
The strictly filtered local input TSV has SHA-256
`5bb80657ed51c46031272293e8d6f1d9fd04c3939524a3884e942ff72bd931c5`;
the local Gaia response has SHA-256
`008a1b6c3255662da337fc80527406231b2f06917dcc60190ffb955827d738b2`.
The original project manifest hash and provenance are recorded in
`STAR_CATALOG_DISTRIBUTION_REVIEW_2026-11-28.md`. Hashes identify bytes; they
do not authenticate a source or grant redistribution rights.

The new offline `audit_gaia_hip2` example propagates HIP2 with the Rust core
and compares the resulting solar-system-barycentric **ICRS direction** with
Gaia's catalog direction. Both coordinates are in degrees internally;
angular separations are reported in arcseconds. HIP2's J1991.25 epoch is
interpreted under the existing TDB convention. Gaia J2016.0 is specified in
TCB; the diagnostic explicitly approximates its numeric JD 2457389.0 as TDB.
This is a geometric direction comparison without DE441, Earth parallax,
annual aberration, solar deflection, precession, nutation or stellar light-time.
The 0.1″ and 1″ boundaries below are **diagnostic bins**, not established
accuracy guarantees or acceptance criteria.

```powershell
cargo run --locked -p virgostars-planetary --example audit_gaia_hip2 -- `
  <local-strict-astrometry.tsv> <local-gaia-response.csv> TCB_JD_AS_TDB_JD_APPROXIMATION
```

An optional `--details` prints local per-HIP separations. These details and the
source files may carry separately licensed data and are not bundled. The Gaia
table is presented as CC BY-NC 3.0 IGO by the linked archive; the owner's
authorization must cover any actual third-party material redistributed.

The optional local `scripts/annotate_local_gaia_diagnostic.mjs` joins a
hash-pinned manifest to a hash-pinned `--details` output using an explicitly
supplied arcsecond threshold and writes a **new** manifest without overwriting
the original. Each source identity is marked `not_compared`,
`within_threshold` or `above_threshold`; the latter gets an additional
diagnostic warning with its separation, RUWE when available and the explicit
radial-velocity assumption. Status is descriptive, not a certification. The
local JSON converter accepts this annotated manifest and preserves the status
and warning count in each catalog record's provenance. It verifies identities,
aliases and radial velocities before output. The resulting manifest and JSON
files remain local, not published data.

```powershell
node scripts/annotate_local_gaia_diagnostic.mjs <manifest.json> <manifest-sha256> `
  <new-local-details.csv> <details-sha256> 0.1 <new-annotated-manifest.json>
```

## Results and limitations

- 571 of 721 requested HIP IDs had Gaia matches; 150 did not. The local input
  lists all 150 unmatched stars with V magnitude below 6, including 55 below 3;
  this observation alone does not establish why they are missing.
- Of the 571 matches, 545 separations were at most 0.1″; 26 exceeded 0.1″,
  including one above 1″. Median separation was approximately 0.0169″ and the
  maximum was 2.6986″. All 571 matched rows reported one Gaia neighbour.
- None of those 26 matched entries had a `lookupWarnings` item in the local
  manifest. Absence of that older, reference-specific warning is therefore
  not evidence of agreement with Gaia or a general certification.
- The largest separation was for the HIP 25606 association; the returned Gaia
  row had neither proper motion nor RUWE. It must not be treated as a proven
  engine error or silently accepted as a validated identity.
- The calculation explicitly assumed zero radial velocity for 568 matched
  entries and used the three values present in the local manifest for the
  others. Only 222 matches had a reported RUWE below 1.4; 16 had no RUWE or
  Gaia proper motion. Formal uncertainties, covariance, multiplicity, source
  confusion, perspective acceleration and catalog systematics were not folded
  into an error budget.
- This single epoch checks neither the apparent geocentric ecliptic output nor
  accuracy across 1900–2100. The 150 unmatched records, existing identity and
  alias warnings, and outliers require separate investigation. No claim is
  made that all 1,062 identities or the resulting catalog are validated.
