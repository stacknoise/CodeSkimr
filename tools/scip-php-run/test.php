<?php
// Self-test of run.php (ADR 0210): `php tools/scip-php-run/test.php`. Uses a fake scip-php that
// writes an index file and exits with a chosen status; checks that no `index.scip` stays in the
// project after any outcome, and that an existing file or link is never touched.
declare(strict_types=1);

$run = __DIR__ . '/run.php';
$base = sys_get_temp_dir() . '/scip-php-run-test-' . getmypid();
mkdir($base . '/project/vendor', 0777, true);
foreach (['composer.json', 'composer.lock', 'vendor/autoload.php'] as $file) {
    file_put_contents($base . '/project/' . $file, '');
}
$fake = $base . '/fake-scip-php.php';
file_put_contents($fake, '<?php file_put_contents("index.scip", "x"); exit((int) (getenv("FAKE_STATUS") ?: 0));');
$failures = 0;

function check(string $what, bool $ok): void
{
    global $failures;
    echo ($ok ? 'ok   ' : 'FAIL ') . $what . "\n";
    $failures += $ok ? 0 : 1;
}

function run(string $base, string $run, string $fake, string $status): int
{
    $env = 'SCIP_PHP=' . escapeshellarg($fake) . ' FAKE_STATUS=' . $status;
    exec($env . ' ' . escapeshellarg(PHP_BINARY) . ' ' . escapeshellarg($run) . ' --project ' . escapeshellarg($base . '/project') . ' --output ' . escapeshellarg($base . '/out.scip') . ' 2>&1', $lines, $code);
    return $code;
}

check('a good run exits 0', run($base, $run, $fake, '0') === 0);
check('the index is at the output path', is_file($base . '/out.scip'));
check('no index stays in the project', !file_exists($base . '/project/index.scip'));
unlink($base . '/out.scip');
check('a failing scip-php exits 4', run($base, $run, $fake, '1') === 4);
check('no index stays in the project after a failure', !file_exists($base . '/project/index.scip'));
check('no output after a failure', !file_exists($base . '/out.scip'));
file_put_contents($base . '/project/index.scip', 'mine');
check('an existing index.scip is refused', run($base, $run, $fake, '0') === 2);
check('an existing index.scip is left alone', file_get_contents($base . '/project/index.scip') === 'mine');
unlink($base . '/project/index.scip');
if (@symlink($base . '/elsewhere', $base . '/project/index.scip')) {
    check('a link named index.scip is refused', run($base, $run, $fake, '0') === 2);
    check('the link is left alone', is_link($base . '/project/index.scip'));
    unlink($base . '/project/index.scip');
}
unlink($base . '/project/composer.lock');
check('a project without composer.lock exits 3', run($base, $run, $fake, '0') === 3);
exit($failures === 0 ? 0 : 1);
