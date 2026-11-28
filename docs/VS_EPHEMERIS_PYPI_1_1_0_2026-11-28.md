# vs-ephemeris 1.1.0 — PyPI publication

The owner authorized publication under `vs-ephemeris`. Version 1.1.0 was
published to [PyPI](https://pypi.org/project/vs-ephemeris/1.1.0/) on
2026-11-28 from the source tree merged in commit `64a700ac66f625c8079f0c71712123e37bff5085`.
The four wheels were produced and tested by the read-only CI run for PR #675;
the sdist was built from the same tree and independently rebuilt on Windows.
Public registry digests were checked against the verified local artifacts:

| Artifact | SHA-256 |
|---|---|
| CPython abi3 macOS x64 | `38fdb24de9811af536091274418efc8a4d0286e740fa96335599a7a465fd2deb` |
| CPython abi3 macOS arm64 | `fedd23aee0e2c0a236313e01e3c23ae5e54c00575ef009c834b014f75c3f5481` |
| CPython abi3 manylinux 2.35 x64 | `57e5d86138269129f43eaff88e081b7538186446fa969cf25a0f35e5de304dd5` |
| CPython abi3 Windows x64 | `c9270b99df6c4565add609c99a585f605d49fd6d330d2891e8ed94f5e0dd7cd3` |
| Source distribution | `9e8bad6074610b4c542059f937a66693dedb9fd780db6e81dedb676e8b43d4d6` |

The public Windows wheel installed from PyPI into a fresh Python 3.12 virtual
environment and passed the nine-test planetary suite with two optional tests
skipped. Cross-binding Regulus and Vega calculations matched the separately
installed npm candidate using the same external DE441 file. This is shared-core
parity, not independent validation.

The release includes the separately attributed IAU/HIP2 subset. Its 411 names
include 289 with astrometry and 122 name-only records; radial velocities are
absent. The Gaia comparison leaves six discrepancies and 77 unmatched strict
entries, and does not certify identities or range-wide accuracy. No DE441 or
SPK kernel is included. See the [catalog validation record](IAU_HIP2_BUNDLED_CATALOG_2026-11-28.md)
and its data notice for the full scientific contract, ownership and limitations.
The separate npm package was subsequently published; see its [release record](VS_EPHEMERIS_NPM_1_1_0_2026-11-29.md).
