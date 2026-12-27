<?php

declare(strict_types=1);

// Each function of the C header has a call in the PHP wrapper, or a line with a reason in
// php/not-in-this-package.tsv, and a line in the table of the page.

require __DIR__ . '/bootstrap.php';

/**
 * Return the names of the functions in a C header text.
 *
 * @return list<string>
 */
function headerFunctions(string $header): array
{
    preg_match_all('/\brm_knots_([a-z0-9_]+)\(/', $header, $m);

    return array_values(array_unique($m[1]));
}

/**
 * Return the faults: one text for each function that is not covered.
 *
 * @param array<string, string> $exceptions the function and the reason
 * @return list<string>
 */
function faults(string $header, string $wrapper, array $exceptions, string $page): array
{
    $names = headerFunctions($header);
    $faults = [];
    if ($names === []) {
        return ['the header scan found no function'];
    }
    foreach ($names as $name) {
        $called = preg_match('/->rm_knots_' . preg_quote($name, '/') . '\(/', $wrapper) === 1;
        $listed = isset($exceptions[$name]) && trim($exceptions[$name]) !== '';
        if (!$called && !$listed) {
            $faults[] = "$name: no call in the wrapper and no line in php/not-in-this-package.tsv";
        }
        if (!str_contains($page, "| `$name` |")) {
            $faults[] = "$name: no line in the table of php/README.md";
        }
    }
    foreach (array_keys($exceptions) as $name) {
        if (!in_array($name, $names, true)) {
            $faults[] = "$name: the line in php/not-in-this-package.tsv names no function of the header";
        }
    }

    return $faults;
}

$root = repoRoot();
$header = (string) file_get_contents($root . '/capi/include/ricemath_knots.h');
$wrapper = '';
foreach (glob($root . '/php/src/*.php') ?: [] as $file) {
    $wrapper .= (string) file_get_contents($file);
}
$page = (string) file_get_contents($root . '/php/README.md');
$exceptions = [];
foreach (file($root . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || str_starts_with($line, '#')) {
        continue;
    }
    $cells = explode("\t", $line, 2);
    check(count($cells) === 2 && trim($cells[1]) !== '', "a line without a reason: $line");
    $exceptions[$cells[0]] = $cells[1];
}

// The check itself must fail and name a function that has no call and no line.
$probe = faults($header . "\nint32_t rm_knots_probe_function(void);\n", $wrapper, $exceptions, $page . '| `probe_function` |');
check(count($probe) === 1 && str_starts_with($probe[0], 'probe_function:'), 'the probe: ' . implode('; ', $probe));
check(faults('', $wrapper, $exceptions, $page) !== [], 'an empty header must fail');

$names = headerFunctions($header);
$faults = faults($header, $wrapper, $exceptions, $page);
check($faults === [], implode("\n", $faults));
echo 'coverage ok: ', count($names), " functions\n";
