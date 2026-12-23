# Logging and secret redaction (WP-72, blueprint S-01)

`codeskimr` writes its log with `tracing` to **standard error**. Standard output stays free for command results and the MCP protocol.

## Level

The environment variable `CODESKIMR_LOG` sets the level: `error`, `warn` (default), `info`, `debug`, `trace` or `off`. A value that is not understood falls back to `warn`.

## Redaction

Every log line passes through `RedactingWriter` (`crates/app/src/log_writer.rs`) before it leaves the process, so it does not matter whether a secret sits in the message, in a field or in the text of an error. The masking lives in `crates/app/src/redact.rs`, a pure function `redact(&str) -> String`. It masks:

| What | Example | Result |
|---|---|---|
| User info in URLs | `https://user:tok@host/r.git` | `https://host/r.git` (reuses `codeskimr_source::redact_credentials`) |
| `Authorization` and `Cookie` values, to the end of the line or the closing quote | `Authorization: Bearer abc` | `Authorization: [redacted]` |
| Bearer tokens anywhere | `sent Bearer abc` | `sent Bearer [redacted]` |
| Values of fields named `password`, `passwd`, `secret`, `token`, `api_key`, `api-key`, `apikey`, `private_key`, `credential`, `session_id` (also inside `access_token` and similar names) | `?access_token=abc&page=2` | `?access_token=[redacted]&page=2` |
| Well-known token formats (GitHub, GitLab, Slack, AWS, Google API keys, JWT, `sk-` keys, and the `csk_` token and the `cske_` editor keys of CodeSkimr itself) with at least 16 characters after the prefix | `ghp_…` | `[redacted]` |

Masking errs on the safe side: a value that only looks like a secret is hidden as well, and text such as `token: expired` loses its value. Applying `redact` twice gives the same result.

Also masked: `Debug` shapes (`Some("x")`, `Token("x")`, `"key" => "x"`, JSON with escaped quotes), longer key names (`AWS_SECRET_ACCESS_KEY`, `secret_key`, `passphrase`), PEM private key blocks and more token formats (`ASIA`, `sk_live_`, `npm_`, `xapp-`). An unquoted value runs to the next blank or `&`, so commas and brackets inside a password do not end it.

## Scan analysis (stage Analyze)

The workers that parse the files report about themselves, so that a slow or stopped scan leaves a trace (`crates/application/src/pipeline/analyze_watch.rs`):

| Event | Level | Meaning |
|---|---|---|
| `analyze_slow_file` | warn | one file took at least 2 s (`file`, `took_ms`) |
| `analyze_stalled` | warn | every 5 s while a file has been in work for 2 s or more, or the count of finished files stands still: the files in work (`file`, `in_work_ms`), `done` of `total` |
| `analyze_summary` | info; warn if the scan was stopped or the workers waited 1 s or more for the progress lock | `done`, `total`, `cancelled`, `wall_ms`, `busy_ms` (the sum of the time in files) and `waited_ms` (the sum of the waits for the progress lock) |

The file names are those of the scanned project, so look at the log before you hand it on.

## Error output

Text that the program prints to standard error (error lines and the parser's text for wrong arguments, which can echo an argument with a secret) passes through the same writer. Standard output (command results, MCP) is not filtered; it never carries log lines.

## Panics

`logging::init` replaces the default panic hook. A panic is logged as an `ERROR` event with `code=APP-901`, the location and the message, and therefore goes through the same redaction. With `CODESKIMR_LOG=off` a panic prints nothing, and `RUST_BACKTRACE` has no effect because the default hook is gone. This is intended: a panic text can carry a secret, and a backtrace cannot be masked reliably. The hook is only replaced if this subscriber was installed.

## Limits

Redaction recognises shapes, not values. A secret in an unknown shape (a random password inside an ordinary sentence) is not found. This is why secrets never reach a log in the first place (blueprint 12.4: no `format!`, `SecretString` never prints its content); the redaction layer is the second line of defence.

Known gaps: a key word, a blank and a bracket whose whole content is only letters, blanks and `,;.:` (`Token (auch Passwörter)`) is read as prose and masks nothing, so a secret of pure letters in exactly that shape (`password (hunter)`) is not found; any content with a digit or another symbol (`password (hunter2)`, `token (sk-abc123)`, `secret (a_b)`, `password (hunter!2)`) is still masked and the bracket of a `Debug` call (`Token("x")`) follows the name directly; a quoted value that itself contains an escaped quote ends at that quote; presigned-URL signatures (`X-Amz-Signature=…`) and scp-style `user:password@host:path` are not recognised; `codeskimr_source::redact_credentials` leaves a password that contains an unencoded `/` or `?` (issue linked in the PR).

## Tests

- `redact.rs`: canaries in every shape (also inside `Debug`-escaped JSON, where quotes appear as `\"`), ordinary text stays unchanged, idempotence.
- `log_writer.rs`: a secret split over several writes is masked.
- `logging.rs`: canaries in messages, fields, `Debug` output and a panic never reach the output of a real subscriber.
- `tests/commands.rs`: through the real binary, a canary in an argument appears neither in the log (`CODESKIMR_LOG=debug`, whose line must be present) nor in the error output, and the log level does not disturb standard output.

The full canary suite S-02 (REST/MCP responses, the database file, crash output of a child process) belongs to the security role and builds on these tests.
