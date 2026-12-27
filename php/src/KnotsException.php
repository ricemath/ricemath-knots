<?php

declare(strict_types=1);

namespace RiceMath\Knots;

/** The error of each call that the library rejects. The process goes on after it. */
final class KnotsException extends \RuntimeException
{
    /**
     * @param ErrorKind $kind the kind of the error
     * @param string $field the name of the input that is wrong, or an empty text
     * @param string $reason the reason in plain words
     * @param int $argument the zero-based position of the argument that is wrong, or -1
     * @param int|null $expected the expected whole number, when the library gives it
     * @param int|null $found the found whole number, when the library gives it
     * @param int|null $index the index, when the library gives it
     * @param float|null $expectedValue the expected real value, when the library gives it
     * @param float|null $foundValue the found real value, when the library gives it
     */
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $argument = -1,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $where = $field === '' ? '' : ' in ' . $field;
        parent::__construct('error ' . $kind->name . $where . ': ' . $reason);
    }
}
