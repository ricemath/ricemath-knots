<?php

declare(strict_types=1);

// The user page holds the example source, its real output, an error example and each function.
// Usage: php page.php <file with the real output of the example>

require __DIR__ . '/bootstrap.php';

use RiceMath\Knots\Knots;

/** Stop the test when the page lacks the text. */
function need(string $page, string $text, string $what): void
{
    check(str_contains($page, $text), "php/README.md lacks $what");
}

$root = repoRoot();
$page = (string) file_get_contents($root . '/php/README.md');
check(isset($argv[1]), 'usage: page.php <example output file>');
need($page, trim((string) file_get_contents($root . '/php/examples/example.php')), 'the example source');
need($page, trim((string) file_get_contents($argv[1])), 'the output of the example');
need($page, '## How to read an error', 'the error section');
need($page, 'error INVALID_INPUT in crossings', 'an error example');
need($page, '## Release notes', 'the release notes');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require command');

foreach ((new ReflectionClass(Knots::class))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
    $snake = strtolower((string) preg_replace('/([A-Z])/', '_$1', $method->getName()));
    need($page, "\n### $snake\n", 'a section for ' . $method->getName());
    need($page, "| `$snake` |", 'a table line for ' . $method->getName());
}
echo "page ok\n";
