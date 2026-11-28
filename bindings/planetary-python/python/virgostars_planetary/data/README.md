# Bundled IAU/Hipparcos star subset

The `iau_hip2.json` file contains 411 IAU-CSN 2022 names associated with HIP
identifiers. Its IAU source snapshot has SHA-256
`84fac0c90f1b19abc491c2793469e0caa7b003ad1bc93a790ca41147010d0eb0`.
The IAU requests attribution of its star-name catalog; see the
[IAU star-names page](https://iauarchive.eso.org/public/themes/naming_stars/).
The source states IAU-produced text is made available under Creative Commons
Attribution; see the [IAU copyright policy](https://www.iau.org/IAU/Iau/Copyright.aspx).

For 289 names, astrometry is derived from the Hipparcos new reduction I/311,
`hip2.dat` SHA-256
`c45d6325bd59dd691764af173a9702e543804a2b6c1d9fea59210e8332e50a4a`.
The project owner has confirmed authorization for commercial redistribution
of Hipparcos data. The data has separate terms and is not relicensed under the
CPAL source-code license. Cite F. van Leeuwen, *Hipparcos, the New Reduction of
the Raw Data*, Springer, 2007, and the Hipparcos mission and ESA.

The remaining 122 names have no bundled astrometry: 121 fail the applicable
numerical filter and one HIP identifier is absent from HIP2. For 280 stars the strict filter
requires a five-parameter, single-component solution and parallax
signal-to-noise ratio at least 5; it is a project filter, not a proof of
accuracy or identity. Nine additional named stars use the less restrictive
traditional filter approved by the maintainer after local comparison:
Aldebaran, Algol, Antares, Arcturus, Betelgeuse, Capella, Procyon, Spica and
Vega. Their HIP2 solutions are less reliable; the comparison used measured
velocities, whereas this subset supplies none. See the historical comparison
in `docs/MVP1_FIXED_STARS_2026-11-16.md` for its setup and limitations.
IAU component names can refer to a component while a
HIP2 solution represents the Hipparcos measured source. No Swiss/NEC aliases,
Gaia astrometry or radial-velocity measurements are included.

Coordinates are barycentric ICRS, with HIP2 epoch J1991.25 represented as
JD 2448349.0625 TDB by the engine convention. Angles are degrees, proper
motions milliarcseconds per Julian year, and parallax milliarcseconds.
Radial velocity is missing for every entry. Computing a position requires the
caller to reject missing velocities or explicitly assume zero; that assumption
is reported in results and can introduce epoch-dependent error. No precision
guarantee across a date range is implied by this subset.

As an observational check at Gaia J2016.0, approximating its TCB epoch by the
same numeric TDB Julian date, 203 of the 280 strict entries had a Gaia DR3
crossmatch. Of these, 197 were within 0.1 arcsecond and six were above that
diagnostic boundary; 77 had no match. The comparison is geometric barycentric
ICRS and is neither independent proof of identity nor an acceptance test of
apparent positions. See `docs/GAIA_DR3_STRICT_CATALOG_DIAGNOSTIC_2026-11-28.md`
in the source repository for methodology and limitations.

The six initial outliers were Nihal, Alterf, Zhang, Proxima Centauri,
Sharjah and Barnard's Star. A local sensitivity check using Gaia radial
velocities brought the Proxima Centauri and Barnard's Star comparisons below
the diagnostic boundary; the other four remained above it. None is thereby
certified. The follow-up found 43 direct Gaia matches and 46 further
SIMBAD-associated Gaia sources among the 121 name-only entries with a HIP2
record; those additional associations have quality limitations. The names
remain name-only; see
`docs/IAU_HIP2_FOLLOWUP_2026-11-28.md` for details and data limitations.

The catalog is deterministic output of
`scripts/prepare_iau_hip2_catalog.py` from the two hash-pinned source files.
The expected JSON SHA-256 is
`223cebd1c9b19c0338ece91ec2d338a49503d54f30b30f79f0b8c606aad20599`.
