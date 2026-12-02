# Geometric twilight altitude circles

**Status:** experimental Rust core API in this checkout, 2 December 2026. Not an event calculator or a release. No external files or runtime dependencies are required.

`twilight::twilight_altitude_circles()` returns three sampled circles in local horizontal coordinates. It follows the [US Naval Observatory definitions](https://aa.usno.navy.mil/faq/RST_defs) of the geometric altitude of the Sun's centre at the dark limits of civil, nautical, and astronomical twilight: −6°, −12°, and −18°. The azimuth is measured from north toward east, and each circle contains 181 directions at two-degree intervals including both 0° and 360°. `horizontal_geometric_v1` identifies this sampling and coordinate convention, not a planetary provider.

The horizontal frame is centered on the observer, with an ideal horizontal plane. The circles do not depend on observer latitude or date and are present even where the Sun never crosses a threshold; at the geographic poles the consumer needs a consistent local north convention. They do not predict the actual position of the Sun, event times, atmospheric light, visibility, refraction, horizon dip or local terrain. There is no epoch or time scale because the result is purely a fixed local directional construction. These lines lie entirely below the ideal horizon and an opaque ground surface may hide them.

The Rust tests check the declared levels, cardinal azimuths, finite coordinates, unit-length Cartesian projections, independent tabulated vertical/horizontal components and curve closure. They validate this construction, not a solar ephemeris or twilight-event time. Bindings and stable released interfaces are not implied.
