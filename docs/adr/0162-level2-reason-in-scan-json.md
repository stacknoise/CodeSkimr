# 0162 – The reason of a skipped level 2 language in the JSON of a scan

Status: accepted (decision of Anton of 2026-12-02: "Beides", code, parameters and the finished sentence). Feedback on 1.1.0-rc.8.

## Context

`codeskimr scan --json` writes `level2[].reason` as the bare code (`"not_confirmed"`), or `{"failed":"IDX-501"}` for a failure. A script can read the code but not show a sentence, and the sentence that the console prints (`cli-level2-reason-*`) is not in the JSON; a failure has an error code but no stable shape next to the other codes.

## Options

1. Code and parameters, text from the language files by the reader. Machine readable, but every reader needs the texts.
2. The finished sentence only. Rejected: not machine readable.
3. Both. The reader gets the stable `code`, the `params` and the sentence in the language of the command.

## Decision

Option 3. `reason` of a skipped language is an object `{ "code", "params", "text" }`: `code` is one of `not_permitted`, `not_confirmed`, `unavailable`, `no_project_file`, `stale`, `cancelled`, `failed`; `params` is an object of strings (for `failed` the error code as `code`, otherwise empty, so later parameters can be added without a new shape); `text` is the sentence that the console prints, in the language of the command. A checked language has no `reason`, as before. The codes are the ones the bare string had, so a script that compares `reason.code` instead of `reason` keeps working with one change; this is a deliberate break of the shape of one field, announced in `docs/cli.md` and the changelog. JSON of the REST commands of the UI (`projects.add`, `projects.rescan`) is not changed.

## Consequences

- The JSON writer takes the messages and the language (`scan_json`), and the fields of the JSON appear in alphabetical order (the writer goes through a JSON value); no reader depends on the order.
- A test checks the object for a skipped and a failed language.
