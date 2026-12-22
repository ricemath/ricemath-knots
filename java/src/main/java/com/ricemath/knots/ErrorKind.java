package com.ricemath.knots;

/** The kind of an error that the library reports. */
public enum ErrorKind {
    /** An input is invalid. */
    INVALID_INPUT,
    /** There is no representable result. */
    NO_VALUE,
    /** A pointer that the caller gave is null. */
    NULL_POINTER,
    /** A call of the core library panicked. */
    PANIC,
    /** An error kind that this version does not know. */
    UNKNOWN_ERROR;

    static ErrorKind ofCode(int kind) {
        return switch (kind) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NULL_POINTER;
            case 4 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
