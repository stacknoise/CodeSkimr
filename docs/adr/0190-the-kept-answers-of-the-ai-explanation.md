# 0190 – The kept answers of the AI explanation and the right of its status

Status: accepted (the product owner accepted it on 2026-12-06 on a decision card). Label `security-sensitive` (it stores text that came from the provider and changes who may read the setup). It carries out point 11 of ADR 0187 (the cache of answers) and the open question about the right of `explain_ai.status` (issue #1453); it changes no other rule of ADR 0158 or ADR 0187.

## Context

An AI explanation costs money (Anthropic) or time (a local model), and it sends source text out of the machine. The same method asked for twice, with nothing changed, should therefore not be sent twice. ADR 0187 named the cache but left it out of the first packages. The status command of the screen was registered as read-only with the right `read`, so every REST caller could read which provider is set up and whether a key exists, although the answer never holds the key.

## Decision

1. **A kept answer is found by one hash** over: the digest of the preview (provider, model, address of a local model, language of the code and the text that is sent), the id of the symbol, the level, the language of the answer and (since ADR 0187 point 12) the output (`explanation` or `pseudocode`). A changed text, another model, another provider, level or language is therefore another key and never gets an old answer; nothing has to be invalidated by hand.
2. **Where it is used.** Only inside `symbols.explain_ai` after every check of ADR 0187 point 8 and after the confirmed digest. So a switched-off explanation, a missing key, a text that is too long or one that looks like a secret never reach the cache, and the preview still comes first. A kept answer is returned with `cached: true` and `sent: false`; no request goes out and no `ai_explain_sent` line is logged.
3. **`refresh: true`** in the input skips the lookup, asks the provider and replaces the kept answer. The button "Explain again" sends it.
4. **Storage.** One private file `explain-ai-cache.json` in the data folder (same writer as `explain-ai.json`). It holds the key hash, the text of the answer and the name of the model, never the source text that was sent, a path, a project name or a key; the answers themselves come from the provider and can quote parts of the code. At most 100 answers (the oldest make room), an answer of more than 20 000 characters is not kept, and a file over 4 MiB counts as empty, as does a damaged one, and the oldest answers are dropped on writing until the file stays under that size. The answers can quote parts of the code, so "Forget them" deletes the file; the answers of a removed project stay until they are pushed out or forgotten (their key holds the text digest, so only the same text gets them). Failing to read or write the cache never fails a request.
5. **Forgetting.** The new command `explain_ai.cache_clear` deletes the file. It needs the right `explain_ai` and the proof of the UI like the other commands that change something. The status tells how many answers are kept (`cached_answers`); the tab "AI explanation" of the settings shows it with the button "Forget them".
6. **The right of the status.** `explain_ai.status` now needs the right `explain_ai` and is not read-only (the registry accepts a read-only command only with the right `read`). It needs no proof of the UI, because the page reads it on every start. The local owner and `browser_client` hold the right, `remote_client` (every MCP channel) and a reader do not; over REST a caller without it gets `AUTH-401`. The status still never carries the key.
7. **Nothing leaves the machine through the cache.** The cache adds no network access and no dependency.

## Consequences

- `docs/explain.md` and the manual describe the cache, the new command and the changed right; the table of commands in the tests gets `explain_ai.cache_clear`.
- The tab "AI explanation" of the settings has a new row, so its manual image is renewed in the next refresh of the screenshots (ADR 0166).
- Tests: a second send with the same text, level and language asks the provider once; `refresh`, another level, language or a changed text ask again; a switched-off explanation does not read the cache; the new command and the status refuse callers without the right.
- The security review looks at the cache file (what it holds, who can read it, bounds) and at the status right.
