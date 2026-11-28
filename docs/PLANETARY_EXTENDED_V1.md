# Planetary extended interface — 1.1.0

The existing planetary v1 API is unchanged. This additive interface exposes
modern-epoch mean/true ascending lunar nodes, mean/osculating lunar apogees,
2060 Chiron, and stars described by caller-supplied astrometry. A Git release
and publication to package registries are separate events. No ephemeris,
SPK or stellar catalog is distributed or downloaded by the API.

## Common time and frames

Every call requires Julian Date UT1 and caller-supplied TT−UT1, uncertainty
and source. TT is derived from UT1; TDB uses the existing leading periodic
approximation. The uncertainty is a caller assertion, not an angular error
bound. Computations are geocentric and use IAU 2006 precession and IAU 2000B
nutation. The **true ecliptic/equinox of date** and **true equator of date**
are distinct from the mixed ecliptic of the existing planetary v1 contract:
do not subtract their longitudes without first reconciling their frames.
Angles are degrees, distance AU and rates per TDB day. `equatorial` uses the
same generic fields `longitude`/`latitude` for right ascension/declination.
For comparisons in the true frames, `modern_planets_ut1` (Node:
`calculateModernPlanetsUt1`; Python: `calculate_modern_planets_ut1`) computes
the ten planetary v1 targets with the modern IAU orientation and the apparent
pipeline. Its rates are the modern pipeline's rates, not v1 compatibility rates.
The distinct physical models and correction sets still apply to lunar points,
Chiron and stars.

Inputs are restricted to TT JD **2415020.02 through 2488069.98**, inclusive,
leaving room for the models' neighboring samples. DE441, an SPK's coverage,
retarded samples or numerical geometry can impose narrower limits. The guard
is a computational interval, not a certification of accuracy over it.

## Lunar points

`MeanNode`, `TrueNode`, `MeanApogee`, `OsculatingApogee` are distinct models.
Both nodes are **ascending**; interpolated apsides are not implemented. Mean
points use the Simon et al. (1994) mean elements; the mean apogee has orbital
inclination and nonzero latitude. Osculating points use the Moon's DE441
geocentric state at a light-time-retarded epoch. The points are mathematical
directions: annual aberration and solar deflection are not applied. Rates are
centered differences of the complete point/frame calculation, ±0.01 TDB day.
No lower-precision fallback is used. Details and sampled local comparison:
[MVP2 lunar points](MVP2_LUNAR_POINTS_2026-11-16.md).

## Chiron

The caller must explicitly load a separate DAF/SPK little-endian type-21 file
for **NAIF 20002060 relative to the Sun (10)**. The file is loaded into memory;
the path loader rejects files over 256 MiB. A failed load leaves the previous
kernel in place. Coverage and the orbit solution are properties of the
supplied file; the API does not authenticate it. The calculation combines it
with DE441 and applies one-way light-time, first-order solar deflection and
annual aberration. Rates are those of the existing apparent-state pipeline,
not planetary v1's compatibility fields. Near a coverage edge the retarded
epoch may fall outside the SPK and produce `CALCULATION`. Missing data produce
`SPK_REQUIRED`; malformed or wrong-target data produce `SPK_FILE`.

For local validation on 2026-11-28, a separate JPL Horizons request generated
a 3,694,592-byte type-21 file for `2060;`, 1899-12-01 to 2101-02-01. Its
SHA-256 was `b5995cbf48b4130e4234170050d0121c2fca49bc69c250a50c2374c0ef61bbf5`;
this hash identifies local bytes and does not authenticate the publisher. A
test compared its J2000 state against a separate Horizons **VECTORS** query
for solution **JPL#171**, Sun-centered, geometric ICRF, JD 2451545.0 TDB,
KM-S, `REF_PLANE=FRAME`, `VEC_CORR=NONE`. The accepted tolerances are 0.01 km
and 1e-8 km/s per component. Both use the same orbit solution, so this checks
interpolation, not the orbit's physical accuracy. More pipeline comparisons
are recorded in [the earlier Chiron report](MVP2_CHIRON_2026-11-16.md).
JPL describes SPK generation in its [Horizons API documentation](https://ssd-api.jpl.nasa.gov/doc/horizons.html).

## Stars

Each call requires ICRS right ascension and declination (degrees), catalog
epoch (JD TDB), proper motions μα* = μα cos δ and μδ (milliarcseconds/year),
positive parallax (milliarcseconds), radial velocity (km/s), and an explicit
choice of first-order solar deflection. No name lookup, magnitude, default
radial velocity or catalog provenance is inferred. The model uses constant
rectilinear stellar motion, Earth parallax and annual aberration. It omits
stellar light-time, nonlinear motion, planetary deflection, topocentric
effects and atmospheric refraction. Stellar output is ecliptic only; its
rates are centered differences ±0.01 TDB day. Invalid astrometry, solar-disk
occultation and unavailable DE441 samples fail explicitly. Parallax must be
0.001–10000 mas and declination must be strictly between −90° and +90°.
Catalog quality, uncertainty and long-term physical accuracy depend on the
caller-supplied data; the historical comparison is described in
[the fixed-star report](MVP1_FIXED_STARS_2026-11-16.md).

## Node.js and Python

```js
const { PlanetaryEngine, LUNAR_POINTS } = require('virgostars-planetary-node');
const e = new PlanetaryEngine('/path/to/de441.eph');
const t = {jdUt1: 2451545, deltaTSeconds: 64, uncertaintySeconds: 2, source: 'example'};
try {
  const points = e.calculateLunarPointsUt1(LUNAR_POINTS, t);
  const planets = e.calculateModernPlanetsUt1(['Sun', 'Moon'], t);
  e.loadChiron('/path/to/chiron-type21.bsp');
  const chiron = e.calculateChironUt1(t);
  const star = e.calculateStarUt1({epochTdb:2451545, rightAscensionDeg:90, declinationDeg:20,
    properMotionRaCosDecMasPerYear:10, properMotionDecMasPerYear:-20,
    parallaxMas:10, radialVelocityKmPerSecond:5}, true, t);
  console.log(planets.positions[0], points.positions[0], chiron.ecliptic, star.ecliptic);
} finally { e.close(); }
```

Python uses `calculate_lunar_points_ut1`, `load_chiron`,
`calculate_chiron_ut1` and `calculate_star_ut1`, with snake_case field names.
The stellar example is fictional. Errors are all-or-error, never a partial
selection. The DE441 and SPK are separately licensed, caller-supplied data;
the stellar input's licensing and provenance are also the caller's concern.
