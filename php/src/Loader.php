<?php

declare(strict_types=1);

namespace RiceMath\Knots;

/** Finds the C library and opens it with FFI. */
final class Loader
{
    /** The name of the environment variable that holds the full path of the library. */
    public const ENV = 'RICEMATH_KNOTS_LIB';

    private static ?\FFI $ffi = null;

    /** Return the file name of the C library on this system. */
    public static function fileName(string $family = PHP_OS_FAMILY): string
    {
        return match ($family) {
            'Darwin' => 'libricemath_knots_capi.dylib',
            'Windows' => 'ricemath_knots_capi.dll',
            default => 'libricemath_knots_capi.so',
        };
    }

    /**
     * Return the places to try, in order.
     *
     * First the environment variable, then the folder `php/lib/`, then the system search.
     *
     * @return list<string>
     */
    public static function candidates(?string $env, string $libDir, ?string $family = null): array
    {
        $name = self::fileName($family ?? PHP_OS_FAMILY);
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = rtrim($libDir, '/\\') . DIRECTORY_SEPARATOR . $name;
        $list[] = $name;

        return $list;
    }

    /**
     * Open the first library that loads.
     *
     * @param list<string> $candidates
     * @throws KnotsException with kind LIBRARY, naming each place that was tried
     */
    public static function open(array $candidates): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach ($candidates as $candidate) {
            $isPath = str_contains($candidate, '/') || str_contains($candidate, '\\');
            if ($isPath && !is_file($candidate)) {
                $tried[] = $candidate . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $candidate);
            } catch (\Throwable $e) {
                $tried[] = $candidate . ' (' . $e->getMessage() . ')';
            }
        }
        $reason = 'the C library did not load; tried: ' . implode(', ', $tried)
            . '. Set ' . self::ENV . ' to the full path of the library file.';

        throw new KnotsException(ErrorKind::LIBRARY, 'library', $reason);
    }

    /** Return the FFI object of the library, and load the library on the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            $env = getenv(self::ENV);
            self::$ffi = self::open(self::candidates(
                $env === false ? null : $env,
                dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib',
            ));
        }

        return self::$ffi;
    }
}
