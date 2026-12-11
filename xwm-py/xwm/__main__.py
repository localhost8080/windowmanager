"""Entry point: `python -m xwm` or the `xwm` script."""

import argparse
import logging
import os

from .backends.x11 import X11Backend
from .manager import WindowManager


def main() -> None:
    parser = argparse.ArgumentParser(prog="xwm")
    parser.add_argument("--display", default=os.environ.get("DISPLAY", ":0"))
    parser.add_argument("--layout", choices=["tiling", "stacking"], default="tiling")
    parser.add_argument("--workspaces", type=int, default=9)
    parser.add_argument("-v", "--verbose", action="store_true")
    args = parser.parse_args()

    logging.basicConfig(level=logging.DEBUG if args.verbose else logging.INFO)
    backend = X11Backend(args.display)
    wm = WindowManager([backend], layout=args.layout, workspaces=args.workspaces)
    wm.run()


if __name__ == "__main__":
    main()
