<?php

declare(strict_types=1);

// Autoloader for a program that does not use Composer.

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Knots\\';
    if (!str_starts_with($class, $prefix)) {
        return;
    }
    $name = substr($class, strlen($prefix));
    $types = ['PdCode', 'Braid', 'Laurent', 'Poly2', 'RemovedKinks'];
    $file = in_array($name, $types, true) ? 'Types' : $name;
    $path = __DIR__ . DIRECTORY_SEPARATOR . $file . '.php';
    if (is_file($path)) {
        require_once $path;
    }
});
