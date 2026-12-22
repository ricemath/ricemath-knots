package com.ricemath.knots;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.OptionalDouble;
import java.util.OptionalLong;

/** The error of a call. It has the error kind and the fields of the error detail of the library. */
public final class KnotsException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private static final int EXPECTED = 1;
    private static final int FOUND = 2;
    private static final int INDEX = 4;
    private static final int EXPECTED_VALUE = 8;
    private static final int FOUND_VALUE = 16;

    /** The error kind. */
    private final ErrorKind kind;
    /** The zero-based argument position, or -1. */
    private final int argument;
    /** The name of the input. */
    private final String field;
    /** The reason in plain words. */
    private final String reason;
    private final transient OptionalLong expected;
    private final transient OptionalLong found;
    private final transient OptionalLong index;
    private final transient OptionalDouble expectedValue;
    private final transient OptionalDouble foundValue;

    KnotsException(ErrorKind kind, String field, String reason) {
        this(kind, -1, field, reason, OptionalLong.empty(), OptionalLong.empty(),
            OptionalLong.empty(), OptionalDouble.empty(), OptionalDouble.empty());
    }

    private KnotsException(ErrorKind kind, int argument, String field, String reason,
            OptionalLong expected, OptionalLong found, OptionalLong index,
            OptionalDouble expectedValue, OptionalDouble foundValue) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /** Build the exception of a status and a filled error detail (208 bytes). */
    static KnotsException of(int status, MemorySegment detail) {
        int code = detail.get(ValueLayout.JAVA_INT, 0);
        int use = code != 0 ? code : status;
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        return new KnotsException(ErrorKind.ofCode(use & 0xff), (use >> 8) - 1,
            detail.getString(48), detail.getString(80),
            (set & EXPECTED) != 0 ? OptionalLong.of(detail.get(ValueLayout.JAVA_LONG, 8)) : OptionalLong.empty(),
            (set & FOUND) != 0 ? OptionalLong.of(detail.get(ValueLayout.JAVA_LONG, 16)) : OptionalLong.empty(),
            (set & INDEX) != 0 ? OptionalLong.of(detail.get(ValueLayout.JAVA_LONG, 24)) : OptionalLong.empty(),
            (set & EXPECTED_VALUE) != 0 ? OptionalDouble.of(detail.get(ValueLayout.JAVA_DOUBLE, 32)) : OptionalDouble.empty(),
            (set & FOUND_VALUE) != 0 ? OptionalDouble.of(detail.get(ValueLayout.JAVA_DOUBLE, 40)) : OptionalDouble.empty());
    }

    /**
     * Return the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Return the zero-based position of the argument that caused the error.
     *
     * @return the position, or -1 when the library names none
     */
    public int argument() {
        return argument;
    }

    /**
     * Return the name of the field or input.
     *
     * @return the name
     */
    public String field() {
        return field;
    }

    /**
     * Return the reason in plain words.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }

    /**
     * Return the expected whole number, when the library gives one.
     *
     * @return the number or empty
     */
    public OptionalLong expected() {
        return expected;
    }

    /**
     * Return the whole number that was found, when the library gives one.
     *
     * @return the number or empty
     */
    public OptionalLong found() {
        return found;
    }

    /**
     * Return the index of the fault, when the library gives one.
     *
     * @return the index or empty
     */
    public OptionalLong index() {
        return index;
    }

    /**
     * Return the expected real value, when the library gives one.
     *
     * @return the value or empty
     */
    public OptionalDouble expectedValue() {
        return expectedValue;
    }

    /**
     * Return the real value that was found, when the library gives one.
     *
     * @return the value or empty
     */
    public OptionalDouble foundValue() {
        return foundValue;
    }
}
