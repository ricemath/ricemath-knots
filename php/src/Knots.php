<?php

declare(strict_types=1);

namespace RiceMath\Knots;

use FFI\CData;

/**
 * Exact knot and braid invariants. Each method calls one function of the C library.
 *
 * Each call has its own memory, and no memory stays after the call.
 */
final class Knots
{
    private const MAX_CROSSINGS = 64;
    private const MAX_LETTERS = 64;
    private const WORKSPACE_WORDS = 33280;
    private const MAX_UINT32 = 4294967295;

    private function __construct()
    {
    }

    private static function ffi(): \FFI
    {
        return Loader::ffi();
    }

    private static function detail(): CData
    {
        return self::ffi()->new('rm_knots_error_detail');
    }

    /** Throw a KnotsException when the status is not zero. */
    private static function check(int $status, CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $set = $detail->set;
        $text = static fn (CData $chars): string => \FFI::string($chars);
        throw new KnotsException(
            ErrorKind::fromStatus($status),
            $text($detail->field),
            $text($detail->reason),
            ($status >> 8) - 1,
            ($set & 1) !== 0 ? $detail->expected : null,
            ($set & 2) !== 0 ? $detail->found : null,
            ($set & 4) !== 0 ? $detail->index : null,
            ($set & 8) !== 0 ? $detail->expected_value : null,
            ($set & 16) !== 0 ? $detail->found_value : null,
        );
    }

    private static function invalid(string $field, string $reason): KnotsException
    {
        return new KnotsException(ErrorKind::INVALID_INPUT, $field, $reason);
    }

    /** Check that a number fits an unsigned 32-bit argument. */
    private static function unsigned32(int $value, string $field): int
    {
        if ($value < 0 || $value > self::MAX_UINT32) {
            throw self::invalid($field, 'the number is outside 0 to 4294967295');
        }

        return $value;
    }

    /** Check that a number is not negative, for a size argument. */
    private static function size(int $value, string $field): int
    {
        if ($value < 0) {
            throw self::invalid($field, 'the number is negative');
        }

        return $value;
    }

    /** Return a whole number of 64 bits as an unsigned value: an int, or a decimal text. */
    private static function unsigned64(int $value): int|string
    {
        return $value >= 0 ? $value : sprintf('%u', $value);
    }

    /** Return the 128-bit number made of two 64-bit words as an int, or a decimal text. */
    private static function unsigned128(int $lo, int $hi): int|string
    {
        if ($hi === 0) {
            return self::unsigned64($lo);
        }
        $limbs = [$lo & 0xFFFFFFFF, ($lo >> 32) & 0xFFFFFFFF, $hi & 0xFFFFFFFF, ($hi >> 32) & 0xFFFFFFFF];
        $digits = '';
        while ($limbs !== [0, 0, 0, 0]) {
            $rest = 0;
            for ($k = 3; $k >= 0; --$k) {
                $cur = ($rest << 32) | $limbs[$k];
                $limbs[$k] = intdiv($cur, 1000000000);
                $rest = $cur % 1000000000;
            }
            $digits = ($limbs === [0, 0, 0, 0] ? (string) $rest : sprintf('%09d', $rest)) . $digits;
        }

        return $digits;
    }

    private static function pd(PdCode $code): CData
    {
        $crossings = $code->crossings;
        if (count($crossings) > self::MAX_CROSSINGS) {
            throw self::invalid('crossings', 'there are more than 64 crossings');
        }
        $struct = self::ffi()->new('rm_knots_pd');
        $struct->count = count($crossings);
        foreach (array_values($crossings) as $i => $crossing) {
            if (count($crossing) !== 4) {
                throw self::invalid('pd', 'a crossing needs four labels');
            }
            foreach (array_values($crossing) as $j => $label) {
                if ($label < 0 || $label > 255) {
                    throw self::invalid('pd', 'a label is outside 0 to 255');
                }
                $struct->crossings[$i][$j] = $label;
            }
        }

        return $struct;
    }

    private static function braid(Braid $word): CData
    {
        $letters = array_values($word->letters);
        if (count($letters) > self::MAX_LETTERS || $word->strands < 0) {
            throw self::invalid('letters', 'the braid has more than 64 letters or a negative strand count');
        }
        $struct = self::ffi()->new('rm_knots_braid');
        $struct->strands = $word->strands;
        $struct->len = count($letters);
        foreach ($letters as $i => $letter) {
            if ($letter < -128 || $letter > 127) {
                throw self::invalid('b', 'a letter is outside -128 to 127');
            }
            $struct->letters[$i] = $letter;
        }

        return $struct;
    }

    private static function readPd(CData $struct): PdCode
    {
        $count = min($struct->count, self::MAX_CROSSINGS);
        $crossings = [];
        $signs = [];
        for ($i = 0; $i < $count; ++$i) {
            $crossings[] = [
                $struct->crossings[$i][0], $struct->crossings[$i][1],
                $struct->crossings[$i][2], $struct->crossings[$i][3],
            ];
            $signs[] = $struct->signs[$i];
        }

        return new PdCode($crossings, $signs);
    }

    private static function readLaurent(CData $struct): Laurent
    {
        $coeffs = [];
        for ($k = 0, $len = min($struct->len, 128); $k < $len; ++$k) {
            $coeffs[] = $struct->coeffs[$k];
        }

        return new Laurent($struct->low, $coeffs);
    }

    /**
     * Call a function that takes a diagram and gives one output.
     *
     * @param \Closure(\FFI, CData, CData, CData): int $call
     */
    private static function ofPd(PdCode $pd, string $type, \Closure $call): CData
    {
        $ffi = self::ffi();
        $detail = self::detail();
        $in = self::pd($pd);
        $out = $ffi->new($type);
        self::check($call($ffi, \FFI::addr($in), \FFI::addr($out), \FFI::addr($detail)), $detail);

        return $out;
    }

    /**
     * Call a function that takes a braid and gives one output.
     *
     * @param \Closure(\FFI, CData, CData, CData): int $call
     */
    private static function ofBraid(Braid $b, string $type, \Closure $call): CData
    {
        $ffi = self::ffi();
        $detail = self::detail();
        $in = self::braid($b);
        $out = $ffi->new($type);
        self::check($call($ffi, \FFI::addr($in), \FFI::addr($out), \FFI::addr($detail)), $detail);

        return $out;
    }

    /**
     * Call a function that takes two braids and gives one number.
     *
     * @param \Closure(\FFI, CData, CData, CData, CData): int $call
     */
    private static function ofTwoBraids(Braid $a, Braid $b, \Closure $call): int
    {
        $ffi = self::ffi();
        $detail = self::detail();
        $first = self::braid($a);
        $second = self::braid($b);
        $out = $ffi->new('int32_t');
        self::check($call(
            $ffi,
            \FFI::addr($first),
            \FFI::addr($second),
            \FFI::addr($out),
            \FFI::addr($detail),
        ), $detail);

        return $out->cdata;
    }

    /** Return the version text of the core library. */
    public static function version(): string
    {
        // PHP FFI turns a returned `const char *` into a PHP string by itself.
        $text = self::ffi()->rm_knots_version();

        return is_string($text) ? $text : \FFI::string($text);
    }

    /** Count the components (the separate loops) of a diagram. */
    public static function componentCount(PdCode $pd): int
    {
        return self::ofPd($pd, 'size_t', static fn ($f, $p, $o, $d) => $f->rm_knots_component_count($p, $o, $d))->cdata;
    }

    /** Return the writhe: the sum of the signs of the crossings. */
    public static function writhe(PdCode $pd): int
    {
        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_writhe($p, $o, $d))->cdata;
    }

    /** Return the linking number of the components i and j, counted from 0. */
    public static function linkingNumber(PdCode $pd, int $i, int $j): int
    {
        self::size($i, 'i');
        self::size($j, 'j');

        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_linking_number($p, $i, $j, $o, $d))->cdata;
    }

    /** Count the Seifert circles of a diagram. */
    public static function seifertCircleCount(PdCode $pd): int
    {
        return self::ofPd($pd, 'size_t', static fn ($f, $p, $o, $d) => $f->rm_knots_seifert_circle_count($p, $o, $d))->cdata;
    }

    /** Close a braid: give the diagram of its closed loop. */
    public static function braidClosure(Braid $b): PdCode
    {
        return self::readPd(self::ofBraid($b, 'rm_knots_pd', static fn ($f, $p, $o, $d) => $f->rm_knots_braid_closure($p, $o, $d)));
    }

    /** Return the sum of the exponents of a braid word. */
    public static function exponentSum(Braid $b): int
    {
        return self::ofBraid($b, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_exponent_sum($p, $o, $d))->cdata;
    }

    /** Return the handle-reduced form of a braid. */
    public static function handleReduce(Braid $b): Braid
    {
        $out = self::ofBraid($b, 'rm_knots_braid', static fn ($f, $p, $o, $d) => $f->rm_knots_handle_reduce($p, $o, $d));
        $letters = [];
        for ($i = 0, $len = min($out->len, self::MAX_LETTERS); $i < $len; ++$i) {
            $letters[] = $out->letters[$i];
        }

        return new Braid($out->strands, $letters);
    }

    /** Test whether a braid is the identity braid. */
    public static function isTrivialBraid(Braid $b): bool
    {
        return self::ofBraid($b, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_is_trivial_braid($p, $o, $d))->cdata !== 0;
    }

    /** Test whether two braid words give the same braid. */
    public static function braidsEqual(Braid $a, Braid $b): bool
    {
        return self::ofTwoBraids($a, $b, static fn ($f, $p, $q, $o, $d) => $f->rm_knots_braids_equal($p, $q, $o, $d)) !== 0;
    }

    /** Compare two braids in the Dehornoy order: -1, 0 or 1. */
    public static function sigmaCompare(Braid $a, Braid $b): int
    {
        return self::ofTwoBraids($a, $b, static fn ($f, $p, $q, $o, $d) => $f->rm_knots_sigma_compare($p, $q, $o, $d));
    }

    /**
     * Return the Burau matrix of a braid, row by row: strands times strands entries.
     *
     * @return list<Laurent>
     */
    public static function burauMatrix(Braid $b): array
    {
        $ffi = self::ffi();
        $detail = self::detail();
        $in = self::braid($b);
        $count = $b->strands * $b->strands;
        $work = $ffi->new('uint64_t[' . self::WORKSPACE_WORDS . ']');
        $out = $ffi->new('rm_knots_laurent[' . max($count, 1) . ']');
        $written = $ffi->new('size_t');
        self::check($ffi->rm_knots_burau_matrix(
            \FFI::addr($in),
            $work,
            $count,
            $out,
            \FFI::addr($written),
            \FFI::addr($detail),
        ), $detail);
        $entries = [];
        for ($k = 0, $n = min($written->cdata, max($count, 1)); $k < $n; ++$k) {
            $entries[] = self::readLaurent($out[$k]);
        }

        return $entries;
    }

    /** Return the Alexander polynomial in t. */
    public static function alexanderPolynomial(PdCode $pd): Laurent
    {
        return self::readLaurent(self::ofPd($pd, 'rm_knots_laurent', static fn ($f, $p, $o, $d) => $f->rm_knots_alexander_polynomial($p, $o, $d)));
    }

    /** Return the Conway polynomial in z. */
    public static function conwayPolynomial(PdCode $pd): Laurent
    {
        return self::readLaurent(self::ofPd($pd, 'rm_knots_laurent', static fn ($f, $p, $o, $d) => $f->rm_knots_conway_polynomial($p, $o, $d)));
    }

    /** Return the knot determinant: an int, or a decimal text when it is above PHP_INT_MAX. */
    public static function knotDeterminant(PdCode $pd): int|string
    {
        return self::unsigned64(self::ofPd($pd, 'uint64_t', static fn ($f, $p, $o, $d) => $f->rm_knots_knot_determinant($p, $o, $d))->cdata);
    }

    /** Return the Arf invariant of a knot. */
    public static function arfInvariant(PdCode $pd): int
    {
        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_arf_invariant($p, $o, $d))->cdata;
    }

    /** Return the Kauffman bracket in A. */
    public static function kauffmanBracket(PdCode $pd): Laurent
    {
        return self::readLaurent(self::ofPd($pd, 'rm_knots_laurent', static fn ($f, $p, $o, $d) => $f->rm_knots_kauffman_bracket($p, $o, $d)));
    }

    /** Return the Jones polynomial in t^(1/2). */
    public static function jonesPolynomial(PdCode $pd): Laurent
    {
        return self::readLaurent(self::ofPd($pd, 'rm_knots_laurent', static fn ($f, $p, $o, $d) => $f->rm_knots_jones_polynomial($p, $o, $d)));
    }

    /** Return the HOMFLY-PT polynomial in v and z. */
    public static function homflyPolynomial(PdCode $pd): Poly2
    {
        $out = self::ofPd($pd, 'rm_knots_poly2', static fn ($f, $p, $o, $d) => $f->rm_knots_homfly_polynomial($p, $o, $d));
        $rows = [];
        for ($a = 0; $a < 64; ++$a) {
            $row = [];
            for ($b = 0; $b < 32; ++$b) {
                $row[] = $out->coeffs[$a][$b];
            }
            $rows[] = $row;
        }

        return new Poly2($rows);
    }

    /** Return a lower bound of the braid index. */
    public static function braidIndexLowerBound(PdCode $pd): int
    {
        return self::ofPd($pd, 'size_t', static fn ($f, $p, $o, $d) => $f->rm_knots_braid_index_lower_bound($p, $o, $d))->cdata;
    }

    /** Test whether the diagram is alternating. */
    public static function isAlternating(PdCode $pd): bool
    {
        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_is_alternating($p, $o, $d))->cdata !== 0;
    }

    /** Count the Reidemeister I kinks of a diagram. */
    public static function kinkCount(PdCode $pd): int
    {
        return self::ofPd($pd, 'size_t', static fn ($f, $p, $o, $d) => $f->rm_knots_kink_count($p, $o, $d))->cdata;
    }

    /** Remove the kinks: give the new diagram and the number of circles. */
    public static function removeKinks(PdCode $pd): RemovedKinks
    {
        $ffi = self::ffi();
        $detail = self::detail();
        $in = self::pd($pd);
        $out = $ffi->new('rm_knots_pd');
        $circles = $ffi->new('size_t');
        self::check($ffi->rm_knots_remove_kinks(
            \FFI::addr($in),
            \FFI::addr($out),
            \FFI::addr($circles),
            \FFI::addr($detail),
        ), $detail);

        return new RemovedKinks(self::readPd($out), $circles->cdata);
    }

    /** Return the mirror image of a diagram. */
    public static function mirror(PdCode $pd): PdCode
    {
        return self::readPd(self::ofPd($pd, 'rm_knots_pd', static fn ($f, $p, $o, $d) => $f->rm_knots_mirror($p, $o, $d)));
    }

    /** Test whether the diagram is plus-adequate. */
    public static function isPlusAdequate(PdCode $pd): bool
    {
        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_is_plus_adequate($p, $o, $d))->cdata !== 0;
    }

    /** Test whether the diagram is minus-adequate. */
    public static function isMinusAdequate(PdCode $pd): bool
    {
        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_is_minus_adequate($p, $o, $d))->cdata !== 0;
    }

    /** Count the circles of the all-A state. */
    public static function allAStateCircles(PdCode $pd): int
    {
        return self::ofPd($pd, 'size_t', static fn ($f, $p, $o, $d) => $f->rm_knots_all_a_state_circles($p, $o, $d))->cdata;
    }

    /** Count the circles of the all-B state. */
    public static function allBStateCircles(PdCode $pd): int
    {
        return self::ofPd($pd, 'size_t', static fn ($f, $p, $o, $d) => $f->rm_knots_all_b_state_circles($p, $o, $d))->cdata;
    }

    /**
     * Call a Fox colouring count and give the number as an int, or a decimal text.
     *
     * @param \Closure(\FFI, CData, int, CData, CData, CData): int $call
     */
    private static function fox(PdCode $pd, int $modulus, string $field, \Closure $call): int|string
    {
        $value = self::unsigned32($modulus, $field);
        $ffi = self::ffi();
        $detail = self::detail();
        $in = self::pd($pd);
        $lo = $ffi->new('uint64_t');
        $hi = $ffi->new('uint64_t');
        self::check($call(
            $ffi,
            \FFI::addr($in),
            $value,
            \FFI::addr($lo),
            \FFI::addr($hi),
            \FFI::addr($detail),
        ), $detail);

        return self::unsigned128($lo->cdata, $hi->cdata);
    }

    /** Count the Fox colourings modulo a prime p below 65536: an int, or a decimal text. */
    public static function foxColoringCount(PdCode $pd, int $p): int|string
    {
        return self::fox($pd, $p, 'p', static fn ($f, $q, $n, $lo, $hi, $d) => $f->rm_knots_fox_coloring_count($q, $n, $lo, $hi, $d));
    }

    /** Count the Fox colourings modulo n: an int, or a decimal text. */
    public static function foxColoringCountMod(PdCode $pd, int $n): int|string
    {
        return self::fox($pd, $n, 'n', static fn ($f, $q, $m, $lo, $hi, $d) => $f->rm_knots_fox_coloring_count_mod($q, $m, $lo, $hi, $d));
    }

    /** Test whether the diagram has a nonconstant Fox colouring modulo n. */
    public static function isFoxColorable(PdCode $pd, int $n): bool
    {
        $value = self::unsigned32($n, 'n');

        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_is_fox_colorable($p, $value, $o, $d))->cdata !== 0;
    }

    /** Test whether the diagram has a nonconstant 3-colouring. */
    public static function isTricolorable(PdCode $pd): bool
    {
        return self::ofPd($pd, 'int32_t', static fn ($f, $p, $o, $d) => $f->rm_knots_is_tricolorable($p, $o, $d))->cdata !== 0;
    }
}
