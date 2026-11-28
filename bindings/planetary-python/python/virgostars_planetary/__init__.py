"""Planetary v1 interface backed by the VirgoStars Rust core.

SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
Modification (2026-11-28): expose explicit UT1 and caller-supplied ΔT.
"""
from os import PathLike, fspath
from importlib.resources import files
import json
from typing import Literal, TypedDict

from . import _native

Planet = Literal["Sun", "Moon", "Mercury", "Venus", "MarsBarycenter", "JupiterBarycenter",
                 "SaturnBarycenter", "UranusBarycenter", "NeptuneBarycenter", "PlutoBarycenter"]
PLANETS: tuple[Planet, ...] = ("Sun", "Moon", "Mercury", "Venus", "MarsBarycenter", "JupiterBarycenter",
                              "SaturnBarycenter", "UranusBarycenter", "NeptuneBarycenter", "PlutoBarycenter")
LunarPoint = Literal["MeanNode", "TrueNode", "MeanApogee", "OsculatingApogee"]
LUNAR_POINTS: tuple[LunarPoint, ...] = ("MeanNode", "TrueNode", "MeanApogee", "OsculatingApogee")


class Coordinates(TypedDict):
    longitude_deg: float
    latitude_deg: float
    distance_au: float
    longitude_rate_deg_per_tdb_day: float
    latitude_rate_deg_per_tdb_day: float
    distance_rate_au_per_tdb_day: float


class StarAstrometry(TypedDict):
    epoch_tdb: float
    right_ascension_deg: float
    declination_deg: float
    proper_motion_ra_cos_dec_mas_per_year: float
    proper_motion_dec_mas_per_year: float
    parallax_mas: float
    radial_velocity_km_per_second: float


class _CatalogAstrometryRequired(TypedDict):
    epoch_tdb: float
    right_ascension_deg: float
    declination_deg: float
    proper_motion_ra_cos_dec_mas_per_year: float
    proper_motion_dec_mas_per_year: float
    parallax_mas: float


class CatalogAstrometry(_CatalogAstrometryRequired, total=False):
    radial_velocity_km_per_second: float | None


class _StarRecordRequired(TypedDict):
    name: str
    identifier: str
    aliases: list[str]
    provenance: str


class StarRecord(_StarRecordRequired, total=False):
    astrometry: CatalogAstrometry | None


class Epoch(TypedDict):
    jd_ut1: float
    jd_tt: float
    jd_tdb: float
    delta_t_seconds: float
    uncertainty_seconds: float
    delta_t_source: str


class LunarPosition(TypedDict):
    target: LunarPoint
    ecliptic: Coordinates
    equatorial: Coordinates


class LunarSet(TypedDict):
    epoch: Epoch
    positions: list[LunarPosition]


class ModernPlanetPosition(TypedDict):
    target: Planet
    ecliptic: Coordinates
    equatorial: Coordinates


class ModernPlanetSet(TypedDict):
    epoch: Epoch
    positions: list[ModernPlanetPosition]


class ChironPosition(TypedDict):
    epoch: Epoch
    ecliptic: Coordinates
    equatorial: Coordinates


class StarPosition(TypedDict):
    epoch: Epoch
    ecliptic: Coordinates
    solar_deflection: bool


class CatalogPosition(TypedDict):
    name: str
    identifier: str
    provenance: str
    radial_velocity_assumed_zero: bool
    position: StarPosition


class Position(TypedDict):
    target: Planet
    ecliptic_longitude_deg: float
    ecliptic_latitude_deg: float
    distance_au: float
    right_ascension_deg: float
    declination_deg: float
    compatibility_longitude_deg_per_tdb_day: float
    compatibility_latitude_deg_per_tdb_day: float
    compatibility_distance_au_per_tdb_day: float
    radial_correction_applied: bool


class PlanetarySet(TypedDict):
    epoch: Epoch
    positions: list[Position]


class PlanetaryError(Exception):
    """Stable error code and optional failed target; message is diagnostic."""
    def __init__(self, code: str, message: str, target: str | None = None):
        super().__init__(message)
        self.code = code
        self.target = target


_EPOCH_KEYS = ("jd_ut1", "jd_tt", "jd_tdb", "delta_t_seconds", "uncertainty_seconds", "delta_t_source")
_COORDINATE_KEYS = ("longitude_deg", "latitude_deg", "distance_au", "longitude_rate_deg_per_tdb_day",
                    "latitude_rate_deg_per_tdb_day", "distance_rate_au_per_tdb_day")
_STAR_KEYS = ("epoch_tdb", "right_ascension_deg", "declination_deg", "proper_motion_ra_cos_dec_mas_per_year",
              "proper_motion_dec_mas_per_year", "parallax_mas", "radial_velocity_km_per_second")


class StarCatalog:
    """Search explicit records or the separately attributed bundled IAU/HIP2 subset."""
    @classmethod
    def builtin(cls) -> "StarCatalog":
        """Load IAU names and HIP2 astrometry, including nine documented exceptions."""
        try:
            data = files(__package__).joinpath("data", "iau_hip2.json").read_text(encoding="utf-8")
            records = json.loads(data)
        except (OSError, ValueError) as exc:
            raise PlanetaryError("INVALID_CATALOG", "Cannot load bundled star catalog.") from exc
        return cls(records)

    def __init__(self, records: list[StarRecord] | tuple[StarRecord, ...]):
        if not isinstance(records, (list, tuple)):
            raise PlanetaryError("INVALID_CATALOG", "Records must be a list or tuple.")
        try:
            values = []
            for record in records:
                astrometry = record.get("astrometry")
                fields = None if astrometry is None else tuple(astrometry.get(key) for key in _STAR_KEYS)
                values.append((record["name"], record["identifier"], record["aliases"],
                               record["provenance"], fields))
            self._catalog = _native.NativeStarCatalog(values)
        except (TypeError, ValueError, KeyError, AttributeError, OverflowError) as exc:
            raise PlanetaryError("INVALID_CATALOG", "Cannot construct star catalog.") from exc

    def __len__(self) -> int:
        return len(self._catalog)

    def candidates(self, name: str) -> list[StarRecord]:
        if not isinstance(name, str):
            raise PlanetaryError("INVALID_ARGUMENT", "A name is required.")
        return [{"name": n, "identifier": i, "aliases": aliases, "provenance": source,
                 "astrometry": None if astrometry is None else dict(zip(_STAR_KEYS, astrometry))}
                for n, i, aliases, source, astrometry in self._catalog.candidates(name)]

    def lookup(self, name: str) -> StarRecord:
        candidates = self.candidates(name)
        if not candidates:
            raise PlanetaryError("STAR_NOT_FOUND", "Star name not found.")
        if len(candidates) != 1:
            raise PlanetaryError("STAR_AMBIGUOUS", "Star name has multiple matches.")
        return candidates[0]

    def calculate_ut1(self, engine: "PlanetaryEngine", name: str, *,
                      missing_velocity: Literal["reject", "assume_zero"], solar_deflection: bool,
                      jd_ut1: float, delta_t_seconds: float, uncertainty_seconds: float,
                      source: str) -> CatalogPosition:
        if not isinstance(engine, PlanetaryEngine) or missing_velocity not in ("reject", "assume_zero"):
            raise PlanetaryError("INVALID_ARGUMENT", "An engine and explicit radial-velocity policy are required.")
        record = self.lookup(name)
        astrometry = record["astrometry"]
        if astrometry is None:
            raise PlanetaryError("MISSING_ASTROMETRY", "Star astrometry is unavailable.")
        assumed = astrometry["radial_velocity_km_per_second"] is None
        if assumed and missing_velocity == "reject":
            raise PlanetaryError("MISSING_RADIAL_VELOCITY", "Radial velocity is unavailable.")
        astrometry = dict(astrometry)
        if assumed:
            astrometry["radial_velocity_km_per_second"] = 0.0
        position = engine.calculate_star_ut1(astrometry, solar_deflection=solar_deflection, jd_ut1=jd_ut1,
                                             delta_t_seconds=delta_t_seconds,
                                             uncertainty_seconds=uncertainty_seconds, source=source)
        return {"name": record["name"], "identifier": record["identifier"], "provenance": record["provenance"],
                "radial_velocity_assumed_zero": assumed, "position": position}


def _time_numbers(jd_ut1, delta_t_seconds, uncertainty_seconds, source):
    if not all(isinstance(x, (int, float)) and not isinstance(x, bool)
               for x in (jd_ut1, delta_t_seconds, uncertainty_seconds)):
        raise PlanetaryError("INVALID_TIME", "UT1, ΔT and its uncertainty must be numbers.")
    if not isinstance(source, str):
        raise PlanetaryError("INVALID_SOURCE", "A ΔT source string is required.")
    try:
        return float(jd_ut1), float(delta_t_seconds), float(uncertainty_seconds), source
    except OverflowError as exc:
        raise PlanetaryError("INVALID_TIME", "A time value is outside float range.") from exc


def _checked(outcome):
    result, error = outcome
    if error is not None:
        raise PlanetaryError(*error)
    if result is None:
        raise PlanetaryError("UNKNOWN", "Native adapter returned no result.")
    return result


class PlanetaryEngine:
    """Owns one caller-supplied classic DE441 file; calculations are synchronous."""
    def __init__(self, de441_path: str | PathLike[str]):
        try:
            path = fspath(de441_path)
        except TypeError as exc:
            raise PlanetaryError("INVALID_ARGUMENT", "A DE441 file path is required.") from exc
        if not isinstance(path, str) or not path:
            raise PlanetaryError("INVALID_ARGUMENT", "A nonempty DE441 file path is required.")
        try:
            self._engine = _native.Engine(path)
        except (ValueError, OSError) as exc:
            raise PlanetaryError("EPHEMERIS_FILE", "Cannot open the classic DE441 file.") from exc
        self._closed = False

    def close(self) -> None:
        if not self._closed:
            self._engine.close()
            self._closed = True

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc, tb):
        self.close()

    def load_chiron(self, spk_path: str | PathLike[str]) -> None:
        if self._closed:
            raise PlanetaryError("ENGINE_CLOSED", "Engine is closed.")
        try:
            path = fspath(spk_path)
        except TypeError as exc:
            raise PlanetaryError("INVALID_ARGUMENT", "A Chiron SPK path is required.") from exc
        if not isinstance(path, str) or not path:
            raise PlanetaryError("INVALID_ARGUMENT", "A nonempty Chiron SPK path is required.")
        error = self._engine.load_chiron(path)
        if error is not None:
            raise PlanetaryError(*error)

    def calculate_lunar_points_ut1(self, targets: list[LunarPoint] | tuple[LunarPoint, ...], *, jd_ut1: float,
                                   delta_t_seconds: float, uncertainty_seconds: float, source: str) -> LunarSet:
        if self._closed:
            raise PlanetaryError("ENGINE_CLOSED", "Engine is closed.")
        if not isinstance(targets, (list, tuple)) or len(targets) > len(LUNAR_POINTS) or not all(isinstance(x, str) for x in targets):
            raise PlanetaryError("INVALID_TARGETS", "Targets must be a list or tuple of lunar-point names.")
        args = _time_numbers(jd_ut1, delta_t_seconds, uncertainty_seconds, source)
        epoch, positions = _checked(self._engine.lunar_points(list(targets), *args))
        return {"epoch": dict(zip(_EPOCH_KEYS, epoch)), "positions": [
            {"target": name, "ecliptic": dict(zip(_COORDINATE_KEYS, ecliptic)),
             "equatorial": dict(zip(_COORDINATE_KEYS, equatorial))} for name, ecliptic, equatorial in positions]}

    def calculate_chiron_ut1(self, *, jd_ut1: float, delta_t_seconds: float, uncertainty_seconds: float, source: str) -> ChironPosition:
        if self._closed:
            raise PlanetaryError("ENGINE_CLOSED", "Engine is closed.")
        args = _time_numbers(jd_ut1, delta_t_seconds, uncertainty_seconds, source)
        epoch, ecliptic, equatorial = _checked(self._engine.chiron(*args))
        return {"epoch": dict(zip(_EPOCH_KEYS, epoch)), "ecliptic": dict(zip(_COORDINATE_KEYS, ecliptic)),
                "equatorial": dict(zip(_COORDINATE_KEYS, equatorial))}

    def calculate_modern_planets_ut1(self, targets: list[Planet] | tuple[Planet, ...], *, jd_ut1: float,
                                     delta_t_seconds: float, uncertainty_seconds: float, source: str) -> ModernPlanetSet:
        if self._closed:
            raise PlanetaryError("ENGINE_CLOSED", "Engine is closed.")
        if not isinstance(targets, (list, tuple)) or len(targets) > len(PLANETS) or not all(isinstance(x, str) for x in targets):
            raise PlanetaryError("INVALID_TARGETS", "Targets must be a list or tuple of planet names.")
        args = _time_numbers(jd_ut1, delta_t_seconds, uncertainty_seconds, source)
        epoch, positions = _checked(self._engine.modern_planets(list(targets), *args))
        return {"epoch": dict(zip(_EPOCH_KEYS, epoch)), "positions": [
            {"target": name, "ecliptic": dict(zip(_COORDINATE_KEYS, ecliptic)),
             "equatorial": dict(zip(_COORDINATE_KEYS, equatorial))} for name, ecliptic, equatorial in positions]}

    def calculate_star_ut1(self, astrometry: StarAstrometry, *, solar_deflection: bool, jd_ut1: float,
                           delta_t_seconds: float, uncertainty_seconds: float, source: str) -> StarPosition:
        if self._closed:
            raise PlanetaryError("ENGINE_CLOSED", "Engine is closed.")
        if not isinstance(astrometry, dict) or not isinstance(solar_deflection, bool) or not all(
            key in astrometry and isinstance(astrometry[key], (int, float)) and not isinstance(astrometry[key], bool)
            for key in _STAR_KEYS
        ):
            raise PlanetaryError("INVALID_ARGUMENT", "Explicit stellar astrometry and solar-deflection choice are required.")
        args = _time_numbers(jd_ut1, delta_t_seconds, uncertainty_seconds, source)
        try:
            values = [float(astrometry[key]) for key in _STAR_KEYS]
        except OverflowError as exc:
            raise PlanetaryError("INVALID_ARGUMENT", "A stellar value is outside float range.") from exc
        epoch, ecliptic, correction = _checked(self._engine.star(values, solar_deflection, *args))
        return {"epoch": dict(zip(_EPOCH_KEYS, epoch)), "ecliptic": dict(zip(_COORDINATE_KEYS, ecliptic)),
                "solar_deflection": correction}

    def calculate_ut1(self, targets: list[Planet] | tuple[Planet, ...], *, jd_ut1: float,
                      delta_t_seconds: float, uncertainty_seconds: float, source: str) -> PlanetarySet:
        if self._closed:
            raise PlanetaryError("ENGINE_CLOSED", "Engine is closed.")
        if not isinstance(targets, (list, tuple)) or len(targets) > len(PLANETS) or not all(isinstance(x, str) for x in targets):
            raise PlanetaryError("INVALID_TARGETS", "Targets must be a list or tuple of target names.")
        if not all(isinstance(x, (int, float)) and not isinstance(x, bool)
                   for x in (jd_ut1, delta_t_seconds, uncertainty_seconds)):
            raise PlanetaryError("INVALID_TIME", "UT1, ΔT and its uncertainty must be numbers.")
        if not isinstance(source, str):
            raise PlanetaryError("INVALID_SOURCE", "A ΔT source string is required.")
        try:
            numbers = (float(jd_ut1), float(delta_t_seconds), float(uncertainty_seconds))
        except OverflowError as exc:
            raise PlanetaryError("INVALID_TIME", "A time value is outside float range.") from exc
        result, error = self._engine.calculate(list(targets), *numbers, source)
        if error is not None:
            raise PlanetaryError(*error)
        if result is None:
            raise PlanetaryError("UNKNOWN", "Native adapter returned no result.")
        epoch, positions = result
        epoch_keys = ("jd_ut1", "jd_tt", "jd_tdb", "delta_t_seconds", "uncertainty_seconds", "delta_t_source")
        position_keys = ("target", "ecliptic_longitude_deg", "ecliptic_latitude_deg", "distance_au",
                         "right_ascension_deg", "declination_deg", "compatibility_longitude_deg_per_tdb_day",
                         "compatibility_latitude_deg_per_tdb_day", "compatibility_distance_au_per_tdb_day",
                         "radial_correction_applied")
        return {"epoch": dict(zip(epoch_keys, epoch)),
                "positions": [dict(zip(position_keys, position)) for position in positions]}


__all__ = ["PLANETS", "LUNAR_POINTS", "Planet", "LunarPoint", "Epoch", "Position", "Coordinates", "StarAstrometry", "CatalogAstrometry", "StarRecord", "CatalogPosition", "StarCatalog", "LunarPosition", "LunarSet", "ModernPlanetPosition", "ModernPlanetSet", "ChironPosition", "StarPosition", "PlanetarySet", "PlanetaryError", "PlanetaryEngine"]
