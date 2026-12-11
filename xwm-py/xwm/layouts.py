"""Layouts turn an ordered list of window ids into geometry."""

from abc import ABC, abstractmethod

from .backends.base import Geometry


class Layout(ABC):
    name = "layout"

    @abstractmethod
    def arrange(self, windows: list[int], area: Geometry) -> dict[int, Geometry]:
        """Return the geometry for each window id."""


class Tiling(Layout):
    """Master and stack: one big window on the left, the rest stacked right."""

    name = "tiling"

    def __init__(self, master_ratio: float = 0.55, gap: int = 4) -> None:
        self.master_ratio = master_ratio
        self.gap = gap

    def arrange(self, windows: list[int], area: Geometry) -> dict[int, Geometry]:
        if not windows:
            return {}
        if len(windows) == 1:
            return {windows[0]: area}
        master_w = int(area.width * self.master_ratio)
        out = {windows[0]: Geometry(area.x, area.y, master_w - self.gap, area.height)}
        rest = windows[1:]
        height = area.height // len(rest)
        for i, window in enumerate(rest):
            out[window] = Geometry(
                area.x + master_w, area.y + i * height, area.width - master_w, height
            )
        return out


class Stacking(Layout):
    """Floating windows keep their own geometry; this only fixes the order."""

    name = "stacking"

    def arrange(self, windows: list[int], area: Geometry) -> dict[int, Geometry]:
        # TODO: remember each window's requested geometry and cascade new ones.
        return {w: Geometry(area.x + 40, area.y + 40, 800, 600) for w in windows}


LAYOUTS = {"tiling": Tiling, "stacking": Stacking}
