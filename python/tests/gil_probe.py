"""Print the state of the GIL before and after the import of the package, one fresh process."""

import sys


def state() -> bool:
    """Return True when the GIL is on."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Print the two states as `before after`."""
    before = state()
    import pyrmathknots  # noqa: F401, PLC0415

    print(before, state())


if __name__ == "__main__":
    main()
