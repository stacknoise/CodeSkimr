<?php
// Runs scip-php (davidrjenni/scip-php) for CodeSkimr (ADR 0210). scip-php takes no option for the
// place of its index: it writes `index.scip` into the working folder. This script runs it in the
// project folder and moves the file to the path CodeSkimr asks for.
//
// Usage: php run.php --project FOLDER --output FILE
// scip-php is found as `scip-php` on the PATH, or by the variable SCIP_PHP, which names its
// `bin/scip-php` file. It needs `composer.json`, `composer.lock` and an installed `vendor/`.
// CodeSkimr never runs `composer`. Exit codes: 2 wrong call, 3 nothing to index (the project is
// not prepared), 4 scip-php failed. Everything is reported on standard error.

declare(strict_types=1);

const EXIT_USAGE = 2;
const EXIT_NOTHING = 3;
const EXIT_FAILED = 4;
const NOTHING_MARK = 'scip-php-run: nothing to index: ';
const INDEX_NAME = 'index.scip';
const MEMORY_LIMIT = '2G';
const NEEDED = ['composer.json', 'composer.lock', 'vendor/autoload.php'];

function stop(int $code, string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit($code);
}

/** The command that starts scip-php. */
function command(): string
{
    $script = getenv('SCIP_PHP');
    $program = is_string($script) && $script !== ''
        ? escapeshellarg(PHP_BINARY) . ' ' . escapeshellarg($script)
        : 'scip-php';
    return $program . ' --memory-limit=' . MEMORY_LIMIT;
}

$options = getopt('', ['project:', 'output:']);
$project = $options['project'] ?? null;
$output = $options['output'] ?? null;
if (!is_string($project) || !is_string($output) || !is_dir($project)) {
    stop(EXIT_USAGE, 'usage: run.php --project FOLDER --output FILE');
}
foreach (NEEDED as $file) {
    if (!is_file($project . '/' . $file)) {
        stop(EXIT_NOTHING, NOTHING_MARK . "$file is missing; run `composer install` in the project first (scip-php needs composer.lock and vendor/)");
    }
}
$index = $project . '/' . INDEX_NAME;
if (file_exists($index)) {
    stop(EXIT_USAGE, 'the project already holds a file ' . INDEX_NAME . '; move it away, scip-php would overwrite it');
}
if (!chdir($project)) {
    stop(EXIT_USAGE, 'cannot enter the project folder');
}
passthru(command(), $status);
try {
    if ($status !== 0 || !is_file($index)) {
        stop(EXIT_FAILED, "scip-php failed (exit $status); is it installed and on the PATH (or named by SCIP_PHP)?");
    }
    if (!rename($index, $output) && !(copy($index, $output) && unlink($index))) {
        stop(EXIT_FAILED, 'cannot move the index to the output path');
    }
} finally {
    if (file_exists($index)) {
        unlink($index);
    }
}
