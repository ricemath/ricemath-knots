<?php

declare(strict_types=1);

// Replay of the reference data that the Java tests replay: each result equals the data exactly.
// The library has no real number result, so there is no float form to compare.

require __DIR__ . '/bootstrap.php';

use RiceMath\Knots\Braid;
use RiceMath\Knots\ErrorKind;
use RiceMath\Knots\Knots;
use RiceMath\Knots\KnotsException;
use RiceMath\Knots\Laurent;
use RiceMath\Knots\PdCode;
use RiceMath\Knots\Poly2;

function pdOf(string $text): PdCode
{
    if ($text === '-') {
        return PdCode::of([]);
    }
    $crossings = [];
    foreach (explode(';', $text) as $part) {
        $crossings[] = array_map('intval', explode(',', $part));
    }

    return PdCode::of($crossings);
}

function braidOf(string $text): Braid
{
    $parts = explode(':', $text);
    $letters = ($parts[1] ?? '') === '' ? [] : array_map('intval', explode(',', $parts[1]));

    return new Braid((int) $parts[0], $letters);
}

function laurentText(Laurent $p): string
{
    return $p->coeffs === [] ? '' : $p->low . ';' . implode(';', $p->coeffs);
}

function pdText(PdCode $p): string
{
    $text = (string) count($p->crossings);
    foreach ($p->crossings as $i => $labels) {
        $text .= ';' . implode(';', $labels) . ';' . $p->signs[$i];
    }

    return $text;
}

function homflyText(Poly2 $p): string
{
    $vlo = 64;
    $vhi = -1;
    $zlo = 32;
    $zhi = -1;
    foreach ($p->coeffs as $a => $row) {
        foreach ($row as $b => $value) {
            if ($value !== 0) {
                $vlo = min($vlo, $a);
                $vhi = max($vhi, $a);
                $zlo = min($zlo, $b);
                $zhi = max($zhi, $b);
            }
        }
    }
    if ($vhi < 0) {
        return '0;0;1;1;0';
    }
    $text = ($vlo - 32) . ';' . ($zlo - 12) . ';' . ($vhi - $vlo + 1) . ';' . ($zhi - $zlo + 1);
    for ($a = $vlo; $a <= $vhi; ++$a) {
        for ($b = $zlo; $b <= $zhi; ++$b) {
            $text .= ';' . $p->coeffs[$a][$b];
        }
    }

    return $text;
}

function boolText(bool $v): string
{
    return $v ? '1' : '0';
}

/** Return the result text of a function, or null when the function has no replay here. */
function run(string $fn, array $row): ?string
{
    $pdText = $row[2];
    $braidText = $row[3];
    $ints = $row[4] === '-' ? [] : explode(';', $row[4]);
    $two = explode('|', $braidText);

    return match ($fn) {
        'alexander_polynomial' => laurentText(Knots::alexanderPolynomial(pdOf($pdText))),
        'conway_polynomial' => laurentText(Knots::conwayPolynomial(pdOf($pdText))),
        'kauffman_bracket' => laurentText(Knots::kauffmanBracket(pdOf($pdText))),
        'jones_polynomial' => laurentText(Knots::jonesPolynomial(pdOf($pdText))),
        'knot_determinant' => (string) Knots::knotDeterminant(pdOf($pdText)),
        'is_tricolorable' => boolText(Knots::isTricolorable(pdOf($pdText))),
        'is_alternating' => boolText(Knots::isAlternating(pdOf($pdText))),
        'is_plus_adequate' => boolText(Knots::isPlusAdequate(pdOf($pdText))),
        'is_minus_adequate' => boolText(Knots::isMinusAdequate(pdOf($pdText))),
        'component_count' => (string) Knots::componentCount(pdOf($pdText)),
        'seifert_circle_count' => (string) Knots::seifertCircleCount(pdOf($pdText)),
        'all_a_state_circles' => (string) Knots::allAStateCircles(pdOf($pdText)),
        'all_b_state_circles' => (string) Knots::allBStateCircles(pdOf($pdText)),
        'braid_index_lower_bound' => (string) Knots::braidIndexLowerBound(pdOf($pdText)),
        'kink_count' => (string) Knots::kinkCount(pdOf($pdText)),
        'writhe' => (string) Knots::writhe(pdOf($pdText)),
        'arf_invariant' => (string) Knots::arfInvariant(pdOf($pdText)),
        'linking_number' => (string) Knots::linkingNumber(pdOf($pdText), (int) $ints[0], (int) $ints[1]),
        'mirror' => pdText(Knots::mirror(pdOf($pdText))),
        'homfly_polynomial' => homflyText(Knots::homflyPolynomial(pdOf($pdText))),
        'fox_coloring_count' => (string) Knots::foxColoringCount(pdOf($pdText), (int) $ints[0]),
        'fox_coloring_count_mod' => (string) Knots::foxColoringCountMod(pdOf($pdText), (int) $ints[0]),
        'remove_kinks' => (static function () use ($pdText): string {
            $r = Knots::removeKinks(pdOf($pdText));

            return pdText($r->diagram) . ';' . $r->circles;
        })(),
        'braid_closure' => pdText(Knots::braidClosure(braidOf($braidText))),
        'exponent_sum' => (string) Knots::exponentSum(braidOf($braidText)),
        'is_trivial_braid' => boolText(Knots::isTrivialBraid(braidOf($braidText))),
        'handle_reduce' => (static function () use ($braidText): string {
            $b = Knots::handleReduce(braidOf($braidText));

            return $b->strands . implode('', array_map(static fn (int $x): string => ';' . $x, $b->letters));
        })(),
        'braids_equal' => boolText(Knots::braidsEqual(braidOf($two[0]), braidOf($two[1] ?? ''))),
        'sigma_compare' => (string) Knots::sigmaCompare(braidOf($two[0]), braidOf($two[1] ?? '')),
        default => null,
    };
}

/**
 * Replay one data file.
 *
 * @param array{rows: int, errors: int} $counts
 * @param array<string, int> $skipped
 * @param list<string> $failures
 */
function replayFile(string $file, array &$counts, array &$skipped, array &$failures): void
{
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || str_starts_with($line, '#') || str_starts_with($line, "function\t")) {
            continue;
        }
        $row = explode("\t", $line);
        $fn = $row[0];
        $want = $row[5];
        try {
            $got = run($fn, $row);
        } catch (KnotsException $e) {
            $name = $e->kind === ErrorKind::NO_VALUE ? 'NoValue' : 'InvalidInput:' . $e->field;
            if ($name !== $want) {
                $failures[] = "$fn {$row[1]}: expected $want, got $name";
            }
            ++$counts['errors'];
            ++$counts['rows'];
            continue;
        }
        if ($got === null) {
            $skipped[$fn] = ($skipped[$fn] ?? 0) + 1;
            continue;
        }
        if ($want !== '-') {
            $failures[] = "$fn {$row[1]}: expected error $want, got $got";
            continue;
        }
        ++$counts['rows'];
        if ($got !== $row[6]) {
            $failures[] = "$fn {$row[1]}: expected {$row[6]}, got $got";
        }
    }
}

$base = repoRoot() . '/tests';
$counts = ['rows' => 0, 'errors' => 0];
$skipped = [];
$failures = [];
$files = array_merge([$base . '/fixtures/exact.tsv'], glob($base . '/data/*.tsv') ?: []);
check(count($files) > 1, 'no replay data found under tests/data');
foreach ($files as $file) {
    replayFile($file, $counts, $skipped, $failures);
}
echo 'replay rows: ', $counts['rows'], ', error rows: ', $counts['errors'], "\n";
foreach ($skipped as $fn => $n) {
    echo "not replayed: $fn ($n rows): the reference data of the Java tests has no replay for it\n";
}
check($counts['rows'] >= 1000 && $counts['errors'] > 0, 'too few rows replayed');
check($failures === [], implode("\n", array_slice($failures, 0, 20)) . "\n" . count($failures) . ' failures');
echo "replay ok\n";
