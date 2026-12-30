"""Print the state of the GIL before and after the import of the package, one fresh process."""

import importlib
import sys


def state() -> bool:
    """Return True when the GIL is on."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def probe() -> tuple[bool, bool]:
    """Return the two states, before and after the import of the package."""
    before = state()
    importlib.import_module("pyrmathknots")
    return before, state()


def main() -> None:
    """Print the two states as `before after`."""
    print(*probe())


if __name__ == "__main__":
    main()
