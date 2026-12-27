<?php

declare(strict_types=1);

// Input that the library rejects gives a KnotsException, and the process goes on.

require __DIR__ . '/bootstrap.php';

use RiceMath\Knots\Braid;
use RiceMath\Knots\ErrorKind;
use RiceMath\Knots\Knots;
use RiceMath\Knots\KnotsException;
use RiceMath\Knots\PdCode;

/** Run the call and return the exception that it throws; stop the test when it throws none. */
function thrown(callable $call, string $what): KnotsException
{
    try {
        $call();
    } catch (KnotsException $e) {
        return $e;
    }
    check(false, "no exception for $what");
}

$e = thrown(static fn () => Knots::writhe(PdCode::of([[1, 2, 3, 9]])), 'a bad diagram');
check($e->kind === ErrorKind::INVALID_INPUT, 'kind ' . $e->kind->name);
check($e->field !== '' && $e->reason !== '', 'field and reason');
check($e->argument === 0, 'argument ' . $e->argument);
echo $e->getMessage(), "\n";

$trefoil = PdCode::of([[1, 5, 2, 4], [3, 1, 4, 6], [5, 3, 6, 2]]);
$e = thrown(static fn () => Knots::linkingNumber($trefoil, 0, 7), 'a bad component');
check($e->kind === ErrorKind::INVALID_INPUT && $e->field === 'j', $e->getMessage());
$e = thrown(static fn () => Knots::exponentSum(new Braid(99, [1])), '99 strands');
check($e->kind === ErrorKind::INVALID_INPUT, $e->getMessage());
$e = thrown(static fn () => Knots::isFoxColorable($trefoil, -1), 'a negative modulus');
check($e->kind === ErrorKind::INVALID_INPUT && $e->field === 'n', $e->getMessage());
$e = thrown(static fn () => Knots::writhe(PdCode::of([[1, 2, 3]])), 'three labels');
check($e->kind === ErrorKind::INVALID_INPUT, $e->getMessage());
$e = thrown(
    static fn () => Knots::writhe(PdCode::of(array_fill(0, 65, [1, 2, 3, 4]))),
    '65 crossings',
);
check($e->field === 'crossings', $e->getMessage());

// The process still works after the errors.
check(Knots::writhe($trefoil) !== 0, 'writhe after errors');
check(Knots::version() !== '', 'version');
check(Knots::isFoxColorable($trefoil, 3), 'the trefoil has a colouring modulo 3');
check(count(Knots::burauMatrix(new Braid(2, [1, 1, 1]))) === 4, 'the Burau matrix of 2 strands');
check(Knots::foxColoringCount($trefoil, 3) === 9, 'Fox colourings of the trefoil modulo 3');
echo "errors ok\n";
