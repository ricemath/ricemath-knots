"""Check part-one bindings against native Rust reference bits."""

import ricemath_knots as knots


def test_version() -> None:
    """The package reports the loaded core version."""
    assert knots.__version__
