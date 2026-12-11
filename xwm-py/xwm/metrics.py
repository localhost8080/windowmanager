"""Event latency measurement. Disabled by default, cheap when enabled."""

import time
from collections import defaultdict


class Metrics:
    def __init__(self, enabled: bool = False) -> None:
        self.enabled = enabled
        self.samples: dict[str, list[float]] = defaultdict(list)

    def start(self) -> float:
        return time.perf_counter() if self.enabled else 0.0

    def record(self, kind: str, started: float) -> None:
        if self.enabled:
            self.samples[kind].append(time.perf_counter() - started)

    def summary(self, kind: str) -> dict[str, float]:
        data = sorted(self.samples[kind])
        if not data:
            return {}
        return {"count": len(data), "p50": data[len(data) // 2], "p99": data[int(len(data) * 0.99)]}
