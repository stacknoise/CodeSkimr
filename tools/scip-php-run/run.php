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

/** The folder `$path` lies in, resolved, with a closing separator; used to skip PATH entries of the project. */
function inside(string $path, string $project): bool
{
    $real = realpath($path);
    $root = realpath($project);
    return $real !== false && $root !== false
        && ($real === $root || str_starts_with($real . DIRECTORY_SEPARATOR, $root . DIRECTORY_SEPARATOR));
}

/**
 * The full path of scip-php on the PATH, never from the project folder (cmd.exe would look there
 * first), or null.
 */
function findOnPath(string $project): ?string
{
    $names = PHP_OS_FAMILY === 'Windows' ? ['scip-php.bat', 'scip-php.cmd', 'scip-php.exe'] : ['scip-php'];
    foreach (explode(PATH_SEPARATOR, (string) getenv('PATH')) as $folder) {
        if ($folder === '' || inside($folder, $project)) {
            continue;
        }
        foreach ($names as $name) {
            $file = $folder . DIRECTORY_SEPARATOR . $name;
            if (is_file($file) && realpath($file) !== false && !inside($file, $project)) {
                return realpath($file);
            }
        }
    }
    return null;
}

/** The command that starts scip-php, or null if it is not installed. */
function command(string $project): ?string
{
    $script = getenv('SCIP_PHP');
    if (is_string($script) && $script !== '') {
        $absolute = realpath($script);
        if ($absolute === false || inside($absolute, $project)) {
            return null;
        }
        $program = escapeshellarg(PHP_BINARY) . ' ' . escapeshellarg($absolute);
    } else {
        $found = findOnPath($project);
        if ($found === null) {
            return null;
        }
        $program = escapeshellarg($found);
    }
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
// A link counts as a file too: scip-php would write through it.
if (file_exists($index) || is_link($index)) {
    stop(EXIT_USAGE, 'the project already holds a file ' . INDEX_NAME . '; move it away, scip-php would overwrite it');
}
// The program is resolved to an absolute path before the script enters the project folder, so a
// relative PATH entry cannot name a file of the project.
$command = command($project);
if ($command === null) {
    stop(EXIT_FAILED, 'scip-php is not installed: it is not on the PATH (outside the project) and SCIP_PHP is not set or does not name a file outside the project');
}
if (!chdir($project)) {
    stop(EXIT_USAGE, 'cannot enter the project folder');
}
// `exit` skips `finally`, so the shutdown function removes what scip-php left in the project, on
// every way out of the script.
register_shutdown_function(static function () use ($index): void {
    if (is_link($index) || file_exists($index)) {
        unlink($index);
    }
});
passthru($command, $status);
if ($status !== 0 || !is_file($index) || is_link($index)) {
    stop(EXIT_FAILED, "scip-php failed (exit $status) or wrote no index file");
}
if (!rename($index, $output) && !copy($index, $output)) {
    stop(EXIT_FAILED, 'cannot move the index to the output path');
}
