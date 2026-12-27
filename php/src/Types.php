<?php

declare(strict_types=1);

namespace RiceMath\Knots;

/**
 * A diagram: a PD code.
 *
 * `signs` has one sign for each crossing in a result; it is empty for an input.
 */
final readonly class PdCode
{
    /**
     * @param list<list<int>> $crossings four labels for each crossing
     * @param list<int> $signs the sign of each crossing, in a result
     */
    public function __construct(public array $crossings, public array $signs = [])
    {
    }

    /** @param list<list<int>> $crossings four labels for each crossing */
    public static function of(array $crossings): self
    {
        return new self(array_values($crossings));
    }
}

/** A braid word: the number of strands and the letters. */
final readonly class Braid
{
    /** @param list<int> $letters each letter is plus or minus a number from 1 to strands - 1 */
    public function __construct(public int $strands, public array $letters)
    {
    }
}

/** A polynomial in one letter: `low` is the lowest power, `coeffs` the coefficients from there. */
final readonly class Laurent
{
    /** @param list<int> $coeffs */
    public function __construct(public int $low, public array $coeffs)
    {
    }
}

/** A polynomial in v and z. */
final readonly class Poly2
{
    /** @param list<list<int>> $coeffs 64 rows of 32; entry a + 32, b + 12 is for v^a z^b */
    public function __construct(public array $coeffs)
    {
    }

    /** Return the coefficient of v^a z^b. */
    public function coefficient(int $a, int $b): int
    {
        return $this->coeffs[$a + 32][$b + 12] ?? 0;
    }
}

/** The result of `removeKinks`: the new diagram and the number of circles. */
final readonly class RemovedKinks
{
    public function __construct(public PdCode $diagram, public int $circles)
    {
    }
}
