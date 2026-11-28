# Follow-up on name-only stars and Gaia outliers

This is a local validation investigation, not a new catalog or an approval to
promote weaker HIP2 solutions. The public 1.1.0 data and the explicit
missing-radial-velocity policy are unchanged. Gaia rows and the detailed
derived report are kept local; the aggregate results below do not establish
rights to redistribute Gaia data.

## The 122 name-only records

The previously generated `hip2.dat` contains records for 121 of these HIP
identifiers. All 121 pass the broader **experimental** numerical research
filter; this is not a quality guarantee. Of them, 115 have parallax S/N ≥ 5.
The remaining record, Alula Australis (HIP 55203), is absent from HIP2 and
has no standard five-parameter astrometry in the local original I/239 row.
Its IAU name/identifier association remains searchable; no substitute
component or position is inferred.

At the common J1991.25 epoch, all 121 available I/239 versus I/311
directions agree within 0.1″; seven differ by more than 10 mas per Julian
year in proper-motion vector. The two catalogues reduce the **same mission
observations**, so this is an internal consistency check, not independent
scientific validation. A close position agreement also says nothing about
unmodeled acceleration or binary orbital motion at other dates.

Using the same Gaia positional crossmatch and geometric comparison described
in `IAU_HIP2_BUNDLED_CATALOG_2026-11-28.md`, 43 of the 121 had Gaia matches:
33 lay at or below 0.1″ and ten above; 78 had no match. Six of the ten
above the boundary have Gaia two-parameter solutions and lack Gaia proper
motions. Supplying a Gaia radial velocity where available (nine of 43) in a
local sensitivity run did not change the 33/10 split. The 0.1″ boundary is
descriptive, not an established accuracy threshold. Missing or two-parameter
Gaia matches and correlated Hipparcos reductions do not justify publishing
new positions for the 122 names.

An additional local [SIMBAD](https://simbad.cds.unistra.fr/) identifier search
found a Gaia DR3 identifier for 46 of the 78 direct-crossmatch misses. The
corresponding 46 Gaia source rows exist. Compared at J2016.0 under the same
zero-velocity convention, 18 fall at or below 0.1″ and 28 above, including
two above 1″. Thirty-six have a RUWE value and all 36 have RUWE ≥ 1.4; ten
have no RUWE or Gaia proper motion. Thirteen have a Gaia radial velocity;
using those values in a local sensitivity test did not change the 18/28
split. SIMBAD associations are not independent proof of component identity,
and these direct Gaia rows are **not** entries in Gaia's HIP best-neighbour
crossmatch. Their crossmatch flags and neighbour counts are unknown, not zero.
Thirty-two of the 121 remain without either association; the 122nd has no HIP2
record. These quality and identity limits prevent promoting the 46 entries.

Among those 32 without a DR3 association, SIMBAD provides Gaia DR2
identifiers for Menkalinan and Sheratan. Both Gaia DR2 rows contain only
two-parameter astrometry, without parallax or proper motion. A local PyERFA
`pmsafe` propagation of the HIP2 entries, with radial velocity explicitly
assumed zero, differs from those two DR2 positions by about 0.034″ and
0.078″ respectively at J2015.5. The Gaia epoch is TCB and its numeric JD is
approximated as TDB; the two SIMBAD identity associations have not been
independently proven. The positions remain name-only: one agreement at one
epoch without a Gaia proper motion does not validate a motion model or
uncertainty across time. The local `scripts/audit_gaia_dr2_followup.py`
records its hash-pinned inputs, assumptions and results; it requires a
separately installed PyERFA and neither fetches nor distributes Gaia data.

For the 122 name-only entries, SIMBAD's default position reference is the
2007 Hipparcos new reduction for 59, Gaia EDR3 for 58, Gaia DR2 for three,
and another cited source for two. A SIMBAD result that repeats HIP2 or Gaia
must not be counted as an independent astrometric measurement.

For Sirius (HIP 32349), I/311 has solution type zero: the new reduction did
not provide a new astrometric solution. The [new-reduction documentation](https://cdsarc.u-strasbg.fr/ftp/cats/I/311/intro.pdf)
defines this code. The [ESA original Hipparcos record](https://hipparcos-tools.cosmos.esa.int/cgi-bin/HIPcatalogueSearch.pl?hipId=32349)
also flags qualifications on its reported uncertainties. These facts and the
absence of a Gaia crossmatch in this query require a specific treatment;
they do not prove Sirius is unobservable or rule out other valid sources.

## The six strict-sample discrepancies

All six remain subject to individual identity, component and error-budget
review. A local sensitivity run substituted Gaia radial velocity where it was
available, without distributing those values. Two of the six comparisons
moved below 0.1″, consistent with significant sensitivity to radial-velocity
assumptions; four remained above. Two of the original six have Gaia
two-parameter solutions without proper motion, and three required Gaia's
special crossmatch handling for source-quality indicators. These facts do not
prove why an individual mismatch occurs or validate the assumed-zero model.
The comparison remains one epoch only, uses ICRS barycentric directions and
approximates J2016.0 TCB by the same numeric TDB Julian date.

## Reproducibility and local report

`scripts/audit_iau_unavailable.py` verifies hashes of the released subset,
I/239, I/311, two Gaia responses and four derived diagnostic CSVs before
writing a new local JSON report. It contains a row for each of the 122 names
and the six original strict-sample outliers, including matching flags and
local sensitivity results. The input set and code are deliberately pinned;
the report contains Gaia-derived information and is not included in release
packages. It does not add astrometry or label any star scientifically valid.

The 121-row experimental HIP2 extraction and the 43-row Gaia comparison were
generated with the existing offline Rust exporter and `audit_gaia_hip2`
example, which now accepts an **explicit** `experimental` or `traditional`
header as well as `strict`. This extends the diagnostic only, not the
public catalog-selection policy. An unknown header is rejected.

The hash of the local 121-candidate Gaia CSV is
`9a91d8ea81bd8d95bdc03f3c8d55bd8091f186966ee33b99e100f2020aa866f1`;
the local comparison details have SHA-256
`a7d78229c301cb47bc57c3d0b9b069db0ea80ff52763098735fb6d3a63348419`.
The 280-star source hashes are recorded in the earlier validation report.
`scripts/audit_simbad_gaia_followup.py` checks the hashes of the local SIMBAD
identifier/bibliography responses, direct Gaia rows and comparison outputs,
then augments the local report. It explicitly records unknown Gaia crossmatch
flags and never copies Gaia coordinates or velocities to release packages.

Completing scientific validation would require appropriately licensed,
independent references and an explicit treatment of epoch, uncertainties,
components, non-linear motion and radial velocity, including the 78 missing
Gaia counterparts. No unvalidated record should be promoted solely because
its comparison falls below the illustrative boundary.
