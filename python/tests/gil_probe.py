"""Print the state of the GIL before and after the import of the package, one fresh process."""

import importlib
import sys


def state() -> bool:
    """Return True when the GIL is on."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Print the two states as `before after`."""
    before = state()
    importlib.import_module("pyrmathknots")

    print(before, state())


if __name__ == "__main__":
    main()
