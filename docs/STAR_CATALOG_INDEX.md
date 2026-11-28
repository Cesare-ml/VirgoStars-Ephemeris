# Explicit stellar identity index

`virgostars_planetary::star_catalog` indexes caller-supplied records. It is a
building block for a future catalog, not a bundled star list, data license,
identity certification, or guarantee of catalog coverage. Node and Python do
not yet expose this module.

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
