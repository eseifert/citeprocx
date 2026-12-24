<?php

define("CASES", getenv("CITEPROCX_CASES") ?: __DIR__ . "/../../cases");

function content(string $name): string
{
    return file_get_contents(CASES . "/files/$name");
}

/** Prints the exception that a call must throw. */
function fails(callable $call): void
{
    try {
        $call();
        echo "no exception\n";
    } catch (Throwable $error) {
        echo get_class($error), ": ", $error->getMessage(), "\n";
    }
}
