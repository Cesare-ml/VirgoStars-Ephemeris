# vs-ephemeris 1.1.0 — npm publication

The owner authorized publication under `vs-ephemeris`. Version 1.1.0 is
public on [npm](https://www.npmjs.com/package/vs-ephemeris/v/1.1.0) and is
the `latest` tag. The published tarball was assembled from the tree merged in
commit `fc2c4d89585b853f580d8b5168d175bc4b04f55f` and the native artifacts
verified by the read-only CI for PR #677. It includes addons for Windows x64,
Linux x64 (glibc), macOS x64 and macOS arm64. Linux binaries were built on
Ubuntu 22.04; support for other distributions requires separate validation.

The local tarball SHA-256 is
`65ed27f7580e57d8457a014658ffe7087b67b9cde9803ee8f067180f5e39b6ec`.
Its SHA-512 integrity matches the public registry:
`sha512-B3lseXheo922+EaY/WmsW6u7arP/5fYM2RDrRxrZm6OyYwOC+KBf69G13+xzhr7aGuF+h0LVPjYe+N2OxV/rDA==`.

On Windows, a fresh isolated npm project installed `vs-ephemeris@1.1.0`
from the public registry. The nine-test Python planetary suite, with two
optional tests skipped, then passed using the public PyPI Python package,
the public npm installation and a separately supplied real classic DE441
file. Regulus and Vega results matched across the bindings, which share the
same Rust core: this is integration parity, not independent scientific
validation. Other platform addons were built and tested in CI; they were not
installed from the live registry on those platforms in this check.

The package contains the separately attributed IAU/HIP2 subset: 411 names,
289 with astrometry and 122 name-only. No radial velocities, DE441 files or
SPK kernels are bundled. The [catalog validation](IAU_HIP2_BUNDLED_CATALOG_2026-11-28.md),
[follow-up](IAU_HIP2_FOLLOWUP_2026-11-28.md), and package data notice describe
the limits and provenance. Publication does not establish full stellar
accuracy or resolve the identified Gaia discrepancies.
