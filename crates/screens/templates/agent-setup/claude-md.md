## CodeSkimr

This project is indexed by CodeSkimr and offered to you as the MCP server `codeskimr`. Ask it before you read many files.

- Before you change a symbol: call `get_context` for it, then `find_usages` and `impact_of_change` to see who depends on it. `find_tests` names the tests that cover it.
- After you changed files: call `verify_change`. It scans the changed files and lists what is still open: callers you did not touch, new rule and convention findings, and the tests to run.
- Answers can be out of date. Read `snapshot.stale`; pass `refresh: "if_stale"` to a reading tool to scan the changed files first (that needs the permission `scan`).
- A result marked `verified: false` or `preliminary` is a guess of the first stage. An empty list is not proof that nothing uses a symbol: read the `reliability` block of the answer.
- Long lists cost context: pass `detail: "compact"` or name the `fields` you need.
- Before you write new code, call `find_similar_code` and `find_constants` so that you reuse what exists.
- CodeSkimr never changes your source files and never commits. It keeps its own index of the project, and it writes the file `.codeskimr.toml` only when you allow it.
