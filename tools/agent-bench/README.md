# agent-bench: does an agent do better with CodeSkimr?

A/B test of ADR 0239. The same agent (the `claude` CLI in print mode) gets the same four tasks on a public corpus, once with only the built-in tools `Read`, `Grep` and `Glob` (arm `without`) and once with these three plus the MCP server of CodeSkimr (arm `with`). Nothing else differs: same model, same prompt, same turn limit, a fresh copy of the code for every run.

It is a script and no part of the program, and no CI job. It runs by hand, in a cloud session or on any machine where `claude` is signed in (or `ANTHROPIC_API_KEY` is set). The results are written to `docs/benchmarks.md`.

## Tasks

`tasks.json` holds the corpus (`google/gson` at the pinned commit, only `gson/src/main/java`), the answer rule and four tasks. Each task asks for a JSON object on the last line of the reply and has a model solution:

| Id | Question | Scored by |
|---|---|---|
| `rename` | Which files change if `JsonReader.nextLong()` is renamed (declaration, override, calls)? | F1 of the file list |
| `impact` | Which files use the class `ConstructorConstructor`? | F1 of the file list |
| `duplicate` | Is there already a method that turns `int.class` into `Integer.class`? | file and method name |
| `verify` | After an unfinished rename of `JsonReader.isLenient()` in one file: which files still call the old name? (`JsonWriter.isLenient()` is a trap.) | F1 of the file list |

The model solutions were taken from the code and checked against the usages that CodeSkimr lists for the same symbols. For `verify` the script applies the change to the copy after the first scan, so the arm `with` has to notice the changed folder (`stale`, `refresh`, `verify_change`).

## Run

```sh
cargo build --release -p codeskimr
node tools/agent-bench/run.mjs --binary target/release/codeskimr --runs 3 --model sonnet
```

Options: `--runs <n>` (default 3; the arm that goes first alternates), `--model`, `--max-turns` (default 40), `--tasks rename,verify`, `--corpus <folder>` (an existing clone of the corpus; otherwise it is cloned into the output folder), `--out <folder>` (default `tools/agent-bench/out`, not committed), `--hint` (adds one sentence to the system prompt of the arm `with` that names the server; off by default, so the test shows what an agent does on its own).

Per run the script scans a fresh copy (setup, not measured), starts `claude -p ... --output-format stream-json`, and reads tokens (input, cache reads and writes, output), tool calls (all, and those of the server), turns, cost, seconds and the score from the stream. It also measures the size of the answer to `tools/list`. It writes `results.jsonl` (one line per run), `tools-list.json` and `summary.md` (medians per task and arm, mean F1).

`node --test tools/agent-bench/lib.test.mjs` checks the reading of the stream and the scoring without a model.

## Limits

- Three runs per cell show a direction, not a significance. A model answers differently each time; use `--runs 5` or more before a decision.
- One small Java corpus, four tasks. Larger projects favour the index more, a project the agent knows by heart favours it less.
- The run reads the corpus only; the answers of private projects are never part of a report.
