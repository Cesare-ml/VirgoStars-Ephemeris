# Stellar catalog distribution review — 2026-11-28

**Status: historical review of the larger project-generated candidate.** A
later, narrower IAU/HIP2 subset uses the owner's confirmed Hipparcos
authorization and is described in its [data notice](../bindings/planetary-python/python/virgostars_planetary/data/README.md).
The broader Swiss/NEC-derived candidate remains separate and is not bundled.
This review does not change the repository license or authorize reuse of any
third-party dataset. The owner has stated that an authorization exists; its
source, covered datasets, permitted uses, recipients and distribution terms
must be checked before any derived astrometry is committed or published.

## Findings

- [ARIHIP at GAVO](https://dc.g-vo.org/browse/arihip/q) labels its compilation
  CC BY 4.0, but explicitly describes incorporating Hipparcos and Tycho data,
  including original Hipparcos solutions. Its [table documentation](https://dc.g-vo.org/tableinfo/arihip.main)
  identifies parallaxes taken from Hipparcos. [CDS I/239](https://cdsarc.cds.unistra.fr/viz-bin/Cat?cat=I%2F239)
  labels the original Hipparcos/Tycho catalog CC BY-NC 3.0 IGO. The scope of
  the GAVO grant relative to those underlying rights is not resolved here.
- [NASA HEASARC's Bright Star Catalog page](https://heasarc.gsfc.nasa.gov/W3Browse/star-catalog/bsc5p.html)
  explicitly says HEASARC does not own the copyright and cannot authorize
  commercial use. The more generic NASA data-portal metadata alone is not a
  sufficient basis to assert that the underlying Yale catalog is public domain.
- An IAU/WGSN name snapshot mirrored by `tos-kamiya/zstarview` at commit
  `3ef0e7ce9ed8b4548d9c82c6c4477d2912e423f3` contains 605 records. The CSV
  SHA-256 is `ee2ae0552bcb04b3c751f5a30520d3cb6039d6a76790b16a05ab1f0c94b7fbaa`.
  That project's README identifies this IAU name data as CC BY 4.0; the IAU
  also states a [CC BY 4.0 policy for its web texts](https://www.iau.org/IAU/Iau/Copyright.aspx).
  This is evidence about names, not a grant for unrelated astrometry or proof
  of every cross-identification. No content from that snapshot is included here.

## Local cross-checks

The earlier project-generated manifest was located under the nested
`target/mvp1-reconcile` worktree. The latest found candidate,
`manifest-iau-near-aliases.json`, has 1,062 identities, 690 aliases, 1,061
HIP references and one explicit Gaia-sourced entry. Five entries contain a
radial-velocity measurement; the others have none. Its SHA-256 is
`5dc46732ab8638b25c927c9430ec9499ac53e9f1469b36e2ab2c7eff7c65f731`.
The file records HIP2, Hipparcos I/239, Gaia, historical IAU names and Swiss
alias inputs. Project generation and ownership of that compilation do not by
themselves identify the redistribution terms for each input.

Its own archived nine-epoch diagnostic reports 174 comparisons above one
arcsecond across 18 stars, with all 174 marked as known warnings; this is a
comparison to the local reference using the same DE441, not independent
validation. The associated lookup-coverage report marks 42 names and 48
designations missing. A local-only integration check loaded all 1,062
identities into the new Rust index and resolved HIP records from the separate
HIP2 file; this tests indexing and parsing, not physical accuracy or rights.
An additional local conversion using the strict HIP2 filter produced 1,062
searchable identities and 721 entries with attached astrometry. With genuine
HIP2 and classic DE441, Node and Python resolved Regulus (HIP 49669) and
returned exactly matching six-field results at JD UT1 2451545.0 with ΔT 64 s,
uncertainty 2 s, solar deflection enabled, and an explicitly assumed zero
radial velocity. This tests cross-binding parity with the same Rust engine and
kernel; it is not an independent astrometric reference.

Using the historical IAU-CSN snapshot whose SHA-256 is
`84fac0c90f1b19abc491c2793469e0caa7b003ad1bc93a790ca41147010d0eb0`, all 451
historical names matched the newer name snapshot; where both gave numeric HIP
identifiers there were no conflicts. A separate check of the 59 2024–2025
names in the [IAU announcement](https://www.iau.org/Iau/News/Ann2026/New-Star-Names-2026.aspx)
also found all 59 names and no conflicting numeric HIPs. These are identity
checks against related IAU sources, not independent astrometric validation.
The remaining 95 names in the 605-row snapshot were not individually checked
against those two historical sources.

Among the 605 names, 531 distinct numeric HIP identifiers are present. An
ARIHIP TAP query on those identifiers returned 260, of which 259 had positive
parallax, 202 had positive parallax plus radial velocity, and 138 had positive
parallax plus an astrometric-excellence flag. Sirius, Regulus, Aldebaran,
Spica, Antares and Polaris were not returned by that query. ARIHIP alone is
therefore insufficient for the intended familiar-star coverage.

The locally held HIP2 archive and extracted data matched the SHA-256 values in
the existing [HIP2 provenance record](evidence/hip2-source-provenance-2026-11-16.json);
both genuine-file HIP2 tests passed. Of those 531 distinct HIP identifiers,
530 had HIP2 records, 529 had positive parallax, 358 passed the existing strict
numeric policy and 453 passed the traditional numeric filter. That filter was
previously approved only for 16 named stars; these aggregate numbers do not
approve additional identities or solutions. HIP2 does not supply radial
velocities. The reference comparison in the earlier report used velocities from
the local reference library and cannot establish redistribution rights.

## Remaining work

1. Inspect the owner's authorization for its exact catalog, data rights,
   adaptation, commercial use and redistribution scope; identify other rights
   holders and terms for names, cross-identifications and radial velocities.
2. Resolve components, missing and ambiguous identifiers, nonstellar entries,
   quality decisions and radial-velocity sources or explicit assumptions.
3. Independently validate identities and numerical output for the declared
   catalog and dates; record tolerances and limitations. Name matches alone,
   source hashes and same-DE441 comparisons are not accuracy certification.
4. Only then bundle separately licensed data, integrate lookup into Rust,
   Node/TypeScript and Python, test packaging, and consider a stable release.

No production server replacement is authorized or implied by this review.
