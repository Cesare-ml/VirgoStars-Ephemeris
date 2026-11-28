# Explicit stellar identity index

`virgostars_planetary::star_catalog` indexes caller-supplied records. Node and
Python adapters expose the same index and can load a bundled IAU/HIP2 subset
with `StarCatalog.builtin()`. The subset has 411 names, with astrometry for 289;
see its [source, attribution and limitations](../bindings/planetary-python/python/virgostars_planetary/data/README.md).
Index validation is not identity certification or a guarantee of coverage.
The earlier releases under the `virgostars-planetary` distribution names do
not contain this bundled subset.

Create a `StarCatalog` from `StarRecord` values. Each has a name, stable
identifier, aliases, provenance label and optional `StarAstrometry`. Lookups
accept names, aliases and identifiers; case and whitespace are normalized,
without fuzzy matching, transliteration or accent folding. Identifiers and
canonical names must be unique; aliases can be ambiguous. `lookup_candidates`
returns all candidates and `lookup` reports `AmbiguousName` if more than one
record matches. Unknown names return `NotFound`. No data or network access is
performed by this index.

For a record with valid astrometry, `calculate_ut1` uses the existing extended
stellar model and caller-supplied classic DE441 reader and UT1/Delta T. Input
astrometry is ICRS at the specified Julian Date TDB epoch: right ascension and
declination in degrees, μα cos δ and μδ in mas/Julian year, parallax in mas,
and barycentric radial velocity in km/s, positive receding. A missing radial
velocity requires choosing `Reject` or `AssumeZero`; the result flags the latter.
Missing astrometry is an error. The result is the existing modern-epoch
apparent geocentric true ecliptic-of-date result, with optional solar
deflection and its existing model, range and correction limits documented in
`PLANETARY_EXTENDED_V1.md`. Source provenance and scientific suitability remain
the caller's responsibility.

## Node and Python

`StarCatalog` accepts records containing name, identifier, aliases,
provenance and optional astrometry. `lookup` rejects ambiguity and
`candidates` returns every matching record. The caller can calculate with
`calculateUt1` in Node or `calculate_ut1` in Python, passing a planetary
engine, an explicit solar-deflection choice, UT1 and ΔT. Missing radial
velocity must be rejected (`reject`) or explicitly assumed zero (`assumeZero`
in Node, `assume_zero` in Python); the result indicates any assumption. Both
adapters call the Rust index and existing Rust stellar calculation. They do not
provide a default catalog or perform a network request.

## Local integration check

The ignored `project_identity_index_loads_with_explicit_hip2_data` test may be
run with independently obtained, caller-supplied data. For an existing project
manifest, generate a new **local-only** TSV without overwriting any files:

```powershell
node scripts/export_local_star_index_fixture.mjs <manifest.json> <new-local-fixture.tsv>
$env:STAR_INDEX_TSV = '<new-local-fixture.tsv>'
$env:HIP2_PATH = '<hip2.dat>'
cargo test -p virgostars-planetary project_identity_index_loads_with_explicit_hip2_data --locked -- --ignored
```

This check exercises identity lookup and HIP2 file parsing, not astrophysical
accuracy, authorization to redistribute the inputs, or complete coverage.

### Prepare records for local Node or Python experiments

The converter joins that TSV with the caller's complete HIP2 file through the
Rust HIP2 reader. It outputs names for all input identities, but attaches HIP2
astrometry only to entries that pass the explicitly chosen numeric policy.
Non-HIP identities and rejected HIP2 solutions have no astrometry. Available
radial velocities are carried from the input manifest; missing values remain
null. `strict`, `traditional` and `experimental` are selection filters, not
identity approval or accuracy guarantees. The earlier traditional policy was
individually accepted for only 16 stars, not the whole catalog.

```powershell
cargo run --locked -p virgostars-planetary --example export_local_star_catalog -- `
  <new-local-fixture.tsv> <hip2.dat> strict > <new-local-astrometry.tsv>
node scripts/local_star_catalog_json.mjs <new-local-astrometry.tsv> <new-node-records.json> node <manifest.json>
node scripts/local_star_catalog_json.mjs <new-local-astrometry.tsv> <new-python-records.json> python <manifest.json>
```

The JSON files are arrays for the corresponding `StarCatalog` constructor.
Choose new output paths: the JSON converter refuses to overwrite an existing
file. These files derive from caller-supplied materials and are local test
artifacts; generation does not establish their redistribution rights.
The intermediate identity TSV does **not** preserve individual source-manifest
warnings, magnitude, component decisions or per-entry quality evidence. The
JSON converter therefore verifies every name, identifier, alias and radial
velocity against the original manifest, and includes each record's warning
count in its provenance. If the supplied manifest contains local Gaia
diagnostics, the converter also preserves their warning count and whether the
entry was compared; see `GAIA_DR3_STRICT_CATALOG_DIAGNOSTIC_2026-11-28.md`.
Consult the original manifest for warning details and
before relying on a particular identification or position. The strict filter
evaluates HIP2 numeric fields and does not resolve identity or component
warnings.
