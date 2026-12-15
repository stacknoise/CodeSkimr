# 0239 – The usage of the MCP tools is measured from the log

Status: accepted (concept `agenten-optimum-konzept.md`, idea 7, wave C; the product owner chose on 2026-12-15 "log evaluation and A/B test" and asked for the four waves one after the other). Label `blueprint-change` (a new command and a new script folder).

## Context

Without a measurement every statement of the kind "agents save work with CodeSkimr" is a guess. The MCP log (ADR 0131) already holds, per call, the client, the tool, the project, the duration, the size of the answer, the main count and the code of a failure. It holds no session, no sum and no comparison with an agent that works without CodeSkimr.

## Options

1. **Read the log by hand** (export and a spreadsheet). No work now, but nobody does it twice.
2. **Add up the log in the program** into sessions and figures, and measure the benefit with a separate A/B script (chosen).
3. **Only the A/B script.** It says whether agents are better off, but not how they use the tools in daily work.

## Decision (option 2)

1. **Sessions.** The calls of one client for one project belong to one session as long as no pause between two calls is longer than 5 minutes (`MCP_SESSION_GAP_MS`, fixed). The order of the rows does not matter. The code is the pure module `mcp_usage` of the application layer; it reads rows and stores nothing.
2. **Figures.** Calls, errors and their share in thousandths, bytes of all answers and a rough token count (4 bytes per token, `MCP_BYTES_PER_TOKEN`; it is a guide, never a bill), the median number of calls per session, and per tool: calls, errors, median and 95th percentile of the size, median duration. The tools of the server that nobody called are named. The size of the answer of `tools/list` (bytes and rough tokens) is part of the report, because every client reads it once per session before it asks anything.
3. **Command `mcp_log.stats`** (right `read`, REST and registry), input client, project, tool, errors only and since, but no search (a search over symbols and parameters would make the counts an oracle for what the right to read source text protects), no sort and no limit. It answers counts and sizes only: no parameter, no symbol and no answer text leave the log through it, so it needs no right to read source text. The newest 50 sessions are listed (`MCP_STATS_SESSIONS_MAX`); `sessions_total` says how many exist.
4. **Not yet measured:** the share of `preliminary` and of `stale` answers. The log has no column for them; adding one needs a migration of the catalog and a change of the recorder, and is a follow-up package (`mcp_log` flags).
5. **A/B test** (`tools/agent-bench/`, a script and an evaluation, not part of the program and no required CI job): fixed tasks on a public corpus, each run once with and once without the MCP server, measured in tokens, tool calls, time and correctness against a model solution. It runs in a cloud session. Results go to `docs/benchmarks.md` without names of private projects.
6. **No new error code.** An unknown sort column is `API-101` as in the list.

## Consequences

- The numbers for the next steps of wave C (compact answers, tool profiles) come from the log of real use.
- The console command `codeskimr mcp-stats` and the tab in the MCP log show the same answer as the command (follow-up of this package).
- The answer is only as good as the log: it keeps 7 days and 10 000 calls (ADR 0131), and a call is missing if the log was off.
