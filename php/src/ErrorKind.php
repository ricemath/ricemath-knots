<?php

declare(strict_types=1);

namespace RiceMath\Knots;

/** The kind of an error. The first five are the kinds of the C library. */
enum ErrorKind: int
{
    case INVALID_INPUT = 1;
    case NO_VALUE = 2;
    case NULL_POINTER = 3;
    case PANIC = 4;
    case UNKNOWN_ERROR = 5;
    /** The package cannot find or load the C library. */
    case LIBRARY = 6;

    /** Return the kind for the low byte of a C status; an unknown number is `UNKNOWN_ERROR`. */
    public static function fromStatus(int $status): self
    {
        $kind = self::tryFrom($status & 0xFF);

        return $kind === null || $kind === self::LIBRARY ? self::UNKNOWN_ERROR : $kind;
    }
}
