# Planetary MVP release preparation — 2026-11-28

**Status: candidate work in progress, not a stable release.** The base is
Ephemeris `ffd45c7376f52c3121eeefad43e6e46bb4a2f87a`; the candidate includes
subsequent boundary and test changes. Stellar calculations and
the public server remain outside planetary release acceptance.

## Contract and changes

Both `planets_ut1` and `planets_ut1_with_provider` now reject UT1 outside
astronomical Gregorian years −12999 through 3999 before reading states. The
earliest instant is inclusive and the start of year 4000 is exclusive. This
changes the previously experimental API: callers matching `PlanetaryError`
must handle the new `OutOfRange` variant. The check does not imply that the
caller-provided kernel covers an accepted date or that the sampled comparison
limits hold continuously. Delta T, source and uncertainty remain explicit;
the rates remain Swiss-compatibility candidates rather than position
derivatives. Mars–Pluto are system barycenters.

For Desktop source compatibility, the candidate also incorporates the
experimental stellar direction APIs and synthetic tests from commit
`28f4ce81fd5bf9a0434faec8fcb5aecdde378856` (2026-11-21). This preserves
the existing Desktop capability; it does not make stellar positions part of
the stable planetary contract or establish their independent accuracy.

## Locally verified

- On Windows, `cargo test --workspace --locked --offline` passed after the
  boundary change. The two boundary unit tests passed; ignored tests were not
  counted as executed. The immediately adjacent floating-point values were
  checked in a subsequent focused unit test.
- `cargo fmt --all -- --check` and strict offline workspace Clippy passed.
- Root `npm test`: 105 passed, nine skipped. After building its native addon,
  Node binding `npm test`: 113 passed, 90 skipped without optional datasets.
- A separate ignored Rust test ran against the locally staged Desktop DE441
  base (SHA-256 `72ee04b5ee048320ae3198f9f70d02e03aef2229260ade0bc2404efe7a744f32`):
  all ten bodies returned finite planetary results at J2000, and UT1 epochs
  outside the MVP years returned the explicit range error. Eleven selected
  Node engine/station tests passed with the same base. This base covers only
  1000–2200; these checks are not independent accuracy validation and do not
  exercise the supported historical endpoints.
- Desktop `aea1bcd` build doctor: 17 checks passed. Its JavaScript suite
  reported one failure in the macOS viewport source check; a separate Desktop
  worktree fixes comment handling; its full JavaScript suite passed 1,190 tests
  with 14 skipped. An offline Cargo path override compiled Desktop against this
  candidate. The full Desktop Rust suite passed 225 tests with 17 ignored;
  some other tests return early when their optional data are missing. Two
  explicitly run native tests with the same DE441 base passed: a J2000 chart
  and comparison of all ten historical-planet results against the core MVP.
  Both were run against the local candidate through the temporary override.
  This is not a published or permanently pinned integration.
- A separate native Desktop multipack test, using the pinned catalog, its
  1000–2200 base and the verified 800–999 slice, passed against the local
  candidate. All ten bodies at years 900, 1000 and 2000 matched the respective
  single-file provider for sampled positions, longitude rates and ΔT sensitivity
  samples. A wrong catalog pin and epochs outside the installed 800–2200 years
  were rejected. This is same-source provider parity, not independent accuracy
  or a download/UI/end-to-end test.
- The Desktop native historical-planet command passed a J2000 test with the
  same base and local candidate: all ten bodies serialized with explicit
  time/source metadata and sensitivity results; the calendar command returned
  the requested UT1 epoch. This tests the native function, not WebView transport.
- Reassessed the saved, SHA-256-bound Swiss reports: 5,480 positions, 608
  non-lunar-longitude angular components, 320 radial cases, 194 lunar
  longitude speeds and 96 stations passed their respective chosen thresholds.
  This replays stored reports; it does not recalculate them using the current
  candidate, run Swiss or independently validate the physical ephemeris.

## Open release gates

### Follow-up: full kernel and fresh sampled comparisons

The owner's classic DE441 file is 2,788,676,624 bytes and its SHA-256 is
`476096486def4e41bfceb29aa27f50784da0bce318902bcf7b88caad058cd4da`,
matching the JPL-byte-identity checkpoint. Windows tests used candidate source
`a7deb8c` plus the subsequently added endpoint test; no astronomy code was
changed after that commit. The file was read only and was not bundled.

- `cargo test --locked --offline --test mvp_planets --test light_time_horizons
  --test de441 -- --ignored`: five passed, including independent previously
  captured Horizons light-time vectors and both endpoint-year MVP cases.
  `cargo test --locked --offline --test apparent_ecliptic_of_date -- --ignored`:
  four passed, including the versioned lunar regression.
- `full_kernel_covers_both_exact_mvp_ut1_boundaries` passed for all ten bodies
  at the first representable UT1 instant in year −12999 and immediately before
  year 4000, with fictional ΔT=0. Adjacent out-of-range instants fail closed.
  This is a coverage/wiring check, not evidence of historical UT1 accuracy.
- Node binding `npm test` with DE441 and local Swiss 2.09.03: 180 passed,
  23 skipped. Desktop's real-kernel historical chart and native command tests
  passed for years −12999, 2000 and 3999 with the candidate path override.
- Recomputed, rather than merely reassessed, the two Swiss fixed-ICRS grids,
  corresponding ecliptic decompositions, lunar-speed, angular-speed, radial
  speed and station matrices with the current addon and core. The position
  assessment passed 5,480 cases at the selected 1″ threshold (maximum
  0.002231148″); lunar longitude passed 194 at 0.3″/TDB-day (maximum
  0.270162″/day); other angular components passed 608 checks at 0.1″/day
  (maximum 0.024042″/day); radial rates passed 320 at 0.0000005 AU/day
  (maximum 0.000000231740 AU/day); 96 stations passed 15 s TDB (maximum
  11.536 s). All are geocentric apparent samples; the ecliptic uses the mixed
  direct-obliquity convention. Swiss and the candidate share DE441, and Swiss
  was evaluated at approximate TT. These results are neither continuous
  guarantees nor independent estimates of historical physical uncertainty.
- Reproducibility: new local ecliptic source reports SHA-256
  `012f5b4eb8b7b737d3a66f19b2a17f5387de23b23fbffdf7d535b24ce016dfee` and
  `02499b422080749d3ff1e88ecc3ca3db1503667482cd0195de4168b622b54bcd`;
  angular `3e72923716c355d2a4f0e2f5f046ca7db2e7fa118584045e6751b1609a2d3ae0`;
  radial `7dfc232ce4874124c7fcc68aa4cca83ecf483d0167a93f38ae06651943a973fe`;
  stations `9b43977859b83c4d1e76abc90490a61291907437a5fed010530ef499a3f9b870`
  and `1c9ada55e948987432acafabcb271cecfd8014d6f6f8f16a6dc2d3ce236c2101`;
  lunar `40de9642355c112142230ee63f7b469fc7080c537303e12af26b86324fda00d1`.
  Reports remain local. The assessment tools and their required arguments are
  recorded in the linked planetary, lunar, speed and station checkpoints.

### Remaining gates

1. Review the sampled scientific evidence and pin the final source revision;
   the full-kernel tests above do not validate every instant or physical ΔT.
2. Review the reconciled stellar changes from Desktop's current pin, and
   select a versioned Ephemeris commit for Desktop after acceptance. The path
   override used locally does not change Desktop's committed dependency.
3. Verify the Desktop WebView IPC/UI flow and broader multipack transitions with the
   candidate, including coverage boundaries and explicit time source. The local
   native tests do not verify the download, packaging or complete UI path.
4. Complete API/compatibility review, cross-platform and CI checks, package
   preparation and scientific evidence review before marking the engine
   stable. No package or application was published by this checkpoint.
