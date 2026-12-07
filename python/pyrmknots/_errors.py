"""Per-call C error information and Python exception classes."""

from ._native import LIB, Detail


class KnotsError(Exception):
    """A C status and its caller-owned detail record."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy detail before its call buffer expires."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_knots_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value")
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name} ({self.name}): {self.reason}")


class InvalidInputError(KnotsError, ValueError):
    """An input violates the core contract."""


class NoValueError(KnotsError, ArithmeticError):
    """The result exceeds the core capacity."""


class NullPointerError(KnotsError):
    """A required C pointer is null."""


class PanicError(KnotsError):
    """The core call panicked."""


class UnknownError(KnotsError):
    """An unknown or future C error occurred."""


def check(code: int, detail: Detail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}.get(
            code & 255, UnknownError
        )(code, detail)
