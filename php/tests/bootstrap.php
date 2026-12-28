<?php

declare(strict_types=1);

// Shared start of the test programs: the autoloader, E_ALL, and a check function.
// Any PHP message (notice, warning, deprecation) stops the test with exit code 1.

require __DIR__ . '/../src/autoload.php';

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});
set_exception_handler(static function (Throwable $e): void {
    fwrite(STDERR, 'FAIL: ' . get_class($e) . ': ' . $e->getMessage() . "\n");
    exit(1);
});

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, 'FAIL: ' . $what . "\n");
        exit(1);
    }
}

/** Return the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}
