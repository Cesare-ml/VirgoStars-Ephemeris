"""Planetary v1 interface backed by the VirgoStars Rust core.

SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
Modification (2026-11-28): expose explicit UT1 and caller-supplied ΔT.
"""
from os import PathLike, fspath
from typing import Literal, TypedDict

from . import _native

Planet = Literal["Sun", "Moon", "Mercury", "Venus", "MarsBarycenter", "JupiterBarycenter",
                 "SaturnBarycenter", "UranusBarycenter", "NeptuneBarycenter", "PlutoBarycenter"]
PLANETS: tuple[Planet, ...] = ("Sun", "Moon", "Mercury", "Venus", "MarsBarycenter", "JupiterBarycenter",
                              "SaturnBarycenter", "UranusBarycenter", "NeptuneBarycenter", "PlutoBarycenter")


class Epoch(TypedDict):
    jd_ut1: float
    jd_tt: float
    jd_tdb: float
    delta_t_seconds: float
    uncertainty_seconds: float
    delta_t_source: str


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


__all__ = ["PLANETS", "Planet", "Epoch", "Position", "PlanetarySet", "PlanetaryError", "PlanetaryEngine"]
