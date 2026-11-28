# Stellar follow-up: literature and proper-motion provenance

This is a diagnostic follow-up to [the HIP2/Gaia report](IAU_HIP2_FOLLOWUP_2026-11-28.md),
not a change to the bundled catalogue or a certification of accuracy.
All third-party responses and derived per-star output remain local and are not
redistributed. They have separately applicable terms.

SIMBAD's proper-motion measurement bibliography was searched for the 122
name-only stars and the six strict-sample Gaia discrepancies. Twenty of the
name-only entries and Barnard's Star have a measurement attributed to the
2005 LSPM-North catalogue. A separate query to NASA HEASARC LSPM-North found
21 HIP identifiers but **22 matching records**: HIP 3821 (Achird) maps to
two LSPM records. Their identities and components require individual review.

The underlying proper-motion source flags are ten unique HIP identifiers
with ASCC-2.5 (`A`, including both Achird rows) and eleven with Tycho-2 (`T`).
None of these 22 rows carries the `S` flag for a SUPERBLINK-derived proper
motion. The [NASA catalogue description](https://heasarc.gsfc.nasa.gov/W3Browse/star-catalog/lspmnorth.html)
defines these flags. A bibliography citation to LSPM alone therefore does not
establish a new independent measurement: ASCC is a compilation and Tycho-2
has its own component and shared-reference issues. Source-level review is
needed before asserting independence of any particular row.

The local comparison uses the two ICRS proper-motion components, with
right ascension multiplied by cos(declination), in milliarcseconds per Julian
year. It compares SIMBAD's LSPM-attributed values to the HIP2 candidate
values; it does not propagate a position or establish an uncertainty budget.
Differences in the vector magnitude include approximately 57.11 mas/year
for Tegmine (HIP 40167, Tycho-2 flag), 68.73 for Dubhe (HIP 54061, ASCC
flag), and 51.12 for Barnard's Star (HIP 87937, Tycho-2 flag). They are
diagnostic differences, not proof of error: source identity, resolution,
component motion, epoch baseline, errors, covariance and possible shared
observations remain to be assessed. The apparently small 0.70 mas/year for
Achird does not resolve its two-record ambiguity.

Another useful reference concerns Rigil Kentaurus, α Centauri A (HIP 71683).
[Pourbaix and Boffin (2016)](https://doi.org/10.1051/0004-6361/201527859)
report an orbital parallax of 743 ± 1.3 mas for the α Centauri system,
versus 754.81 ± 4.11 mas for HIP 71683 in the revised Hipparcos catalogue.
Their paper combines a binary orbit with radial-velocity data, and explicitly
discusses the disagreement. This identifies a relevant independent modelling
reference, but a scalar parallax alone cannot validate a complete position
and motion model; binary-component and covariance treatment is essential.
Rigil Kentaurus remains name-only in the package.

## Reproduction

The offline `scripts/audit_lspm_followup.py` verifies the hashes of the
existing local HIP2 and SIMBAD follow-up outputs, the SIMBAD measurement
response, and the HEASARC VOTable before producing a new local JSON report.
The HEASARC query selected `hip_name, name, astrometry_flag, tyc_name,
ascc_name` from `lspmnorth` for the 21 SIMBAD LSPM HIP identifiers. Its raw
VOTable SHA-256 is `f9f9135155ada88995eca46b1037075e9eebd58e93487c351f84f5fc29176b21`;
the SIMBAD measurement CSV SHA-256 is
`14748f2c1792a45765c4fed7aea017403eda440ff39296866c628cfe04992bf8`.
The SIMBAD bibliography query requested ICRS proper motions, errors and
bibliographic identifiers from `mesPM`, joined through `ident` for the 128
HIP identifiers. No network access is performed by the audit script.

The comparison does not supply missing radial velocities, validate parallax
or justify promoting any of the 122 name-only records. Further work needs
individual component identification, suitable independently traceable
multi-epoch observations and a documented error budget.
