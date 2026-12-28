<?php

declare(strict_types=1);

// The loader tries RICEMATH_KNOTS_LIB, then php/lib/, then the system search; it names what it tried.

require __DIR__ . '/bootstrap.php';

use RiceMath\Knots\ErrorKind;
use RiceMath\Knots\Loader;
use RiceMath\Knots\KnotsException;

check(Loader::ENV === 'RICEMATH_KNOTS_LIB', 'the name of the variable');
check(Loader::fileName('Linux') === 'libricemath_knots_capi.so', 'linux name');
check(Loader::fileName('Darwin') === 'libricemath_knots_capi.dylib', 'macos name');
check(Loader::fileName('Windows') === 'ricemath_knots_capi.dll', 'windows name');

$order = Loader::candidates('/x/env.so', '/x/lib', 'Linux');
check(
    $order === ['/x/env.so', '/x/lib' . DIRECTORY_SEPARATOR . 'libricemath_knots_capi.so', 'libricemath_knots_capi.so'],
    'order: ' . implode(' | ', $order),
);
check(count(Loader::candidates(null, '/x/lib', 'Linux')) === 2, 'no variable gives two places');
check(count(Loader::candidates('', '/x/lib', 'Linux')) === 2, 'an empty variable gives two places');

try {
    Loader::open(['/no/such/dir/lib_a.so', 'lib_that_does_not_exist_b.so']);
    check(false, 'no exception when no library loads');
} catch (KnotsException $e) {
    check($e->kind === ErrorKind::LIBRARY, 'kind ' . $e->kind->name);
    check(str_contains($e->getMessage(), '/no/such/dir/lib_a.so'), 'the first place is not named');
    check(str_contains($e->getMessage(), 'lib_that_does_not_exist_b.so'), 'the second place is not named');
    check(str_contains($e->getMessage(), Loader::ENV), 'the variable is not named');
    echo $e->getMessage(), "\n";
}

$lib = getenv(Loader::ENV);
check($lib !== false && $lib !== '', 'the test needs RICEMATH_KNOTS_LIB');
$ffi = Loader::open(['/no/such/dir/lib_a.so', $lib]);
check($ffi instanceof FFI, 'the second place loads when the first is missing');
echo "loader ok\n";
