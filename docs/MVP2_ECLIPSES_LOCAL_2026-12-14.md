# MVP 2 — local eclipse circumstances (2026-12-14)

**Status: Locally tested against the installed `swisseph` 0.5.17. Not integrated.**
`swe_sol_eclipse_how`, `swe_sol_eclipse_where`, `swe_sol_eclipse_when_loc`,
`swe_lun_eclipse_how` and `swe_lun_eclipse_when_loc`, completing the global calls of
[MVP2_ECLIPSES_2026-11-16.md](MVP2_ECLIPSES_2026-11-16.md). The VirgoStars backend does not
call these five today.

## What exists

| Piece | Where |
|---|---|
| Topocentric solar circumstances, ground point of the axis, local contacts and maximum | `ephemeris-core::solar_local` |
| Lunar shadow magnitudes at an instant, the Moon's height and azimuth from a place | `ephemeris-core::lunar_local` |
| `Engine.solarHowUt`, `solarWhereUt`, `solarWhenLocUt`, `lunarHowUt` | `bindings/node` |
| The five Swiss-shaped calls, with the reference's result keys and `rflag` conventions | `bindings/node/index.js` |

## Definitions

The observer is on the WGS84 ellipsoid and everything is topocentric. With `r☉`, `r☾` the
angular radii and `d` the separation of the centres: magnitude `(r☉ + r☾ − d)/(2r☉)`;
obscuration the lens area of the two discs (`(r☾/r☉)²` when one contains the other, so above
1 in a total eclipse); contacts where `d = r☉ + r☾` (first, fourth) and `d = |r☾ − r☉|`
(second, third); local maximum at the smallest `d`. Heights use the extended refraction
model at **10 °C** and the standard pressure of the place's height (fitted: it reproduces the
reference's apparent altitude to 0.1″ at 0–3000 m).

## Conventions of the reference, found by comparison

They are not documented by the reference's output, so each was inferred and then checked on
random cases:

- **Flags of `how`**: 4 total, 8 annular, 16 partial, plus 128 (visible), plus 1 if the shadow
  axis meets the globe at that instant, else 2. All zero circumstances while the Sun is down
  (`azimuth`, altitudes and the separation are still returned).
- **`where`**: type and 1 (central) or 2; the umbra may touch the globe without the axis.
- **Solar `when_loc`**: an eclipse counts only if the Sun's lower limb is above the horizon at
  the maximum or a contact. If the Sun is not up at the maximum but rises or sets during the
  eclipse, that rise or set (lower limb) is reported as `maximum`, with the circumstances
  there. 256 means the Sun was up at the true maximum; 512/1024/2048/4096 that it was up at
  contacts 1–4; bit 2 that the axis misses the globe at the reported instant.
- **Lunar `how`**: the umbral magnitude is clamped at 0, the penumbral one is not;
  `oppositeDegreeDist` is 0 outside the penumbra.
- **Lunar `when_loc`**: contacts before moonrise or after moonset are 0; a maximum that is not
  seen is reported at the moonset before it, else at the moonrise after it; both events are
  needed for this to happen (near the poles one can be days away).

## Evidence

Receipt: `docs/evidence/mvp2-eclipses-local-local-reference-receipt-2026-12-14.json`
(aggregates only).

| Call | Random cases | Flag mismatches | Agreement |
|---|---|---|---|
| `sol_eclipse_how` | 3,600 | **0** | altitudes and azimuth 0.3″, magnitude 2·10⁻⁴, core shadow 1.4 km |
| `sol_eclipse_where` | 600 | **0** | longitude 0.3°, latitude 0.2° (worst, at grazing instants; typically 0.1°) |
| `sol_eclipse_when_loc` | 600 | **0** | same eclipse every time; maximum and contacts 1 s rms (second and third up to 19 s on grazing totals) |
| `lun_eclipse_how` | 2,400 | **0** | magnitudes 7·10⁻⁴, altitudes 0.6″ |
| `lun_eclipse_when_loc` | 600 | **0** | same eclipse in 599; contacts 1–2 s rms (total up to 43 s), maximum, moonrise and moonset 1 s rms |

- Core: 7 offline tests with synthetic bodies. Node: 6 tests in `eclipses-local.test.mjs`.
- Published check: Dallas, 2024-04-08, totality from about 18:40:45 UT for nearly four
  minutes; greatest eclipse near 25.3° N, 104.1° W.

## Known differences and limits

- **Saros numbers are not computed** (`sarosNumber`, `sarosMember` are 0; the reference gives them).
- One lunar case in 600 differs: near latitude 70° the reference rejects an eclipse during
  which the Moon sets and does not rise again within a day; this engine reports it.
- `sol_eclipse_where` away from any eclipse returns `rflag` 0 with plain values; the reference's
  other fields there (for instance `solarDiscFraction` 1) are not reproduced.
- UT from 1900-01-01 to 2027-06-27 without a ΔT table. `how` and `where` accept a loaded
  table; the `when_loc` searches stop with `E_RANGE` if they run past that range.
- Occultations (`swe_lun_occult_*`) are not implemented.
