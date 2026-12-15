# 0238 – MCP briefing resource for the start of a conversation

Status: accepted (concept `agenten-optimum-konzept.md`, idea 10, wave B; the product owner asked on 2026-12-15 for the four waves one after the other). Label `blueprint-change` (a new resource in blueprint section 10.4).

## Context

An agent that starts work in a project asks the same few things first: how the code is layered, which instructions the owners approved, whether the scan is current, how far the references can be trusted and where the risky places are. Today that takes five tool calls, and many agents skip them. MCP resources (ADR 0151 and blueprint 10.4) let a client attach a document to a conversation without a tool call.

## Options

1. **Leave it** to the five tools. No new surface, but the calls are left out when nobody asks for them.
2. **One resource `briefing`** that is put together from the answers of those tools (chosen).
3. **A tool `get_briefing`.** The same content, but an agent has to decide to call it; a resource is attached by the client.

## Decision (option 2)

1. **Resource `codeskimr://<project>/briefing`**, one JSON document, the same rules as the other resources: right `read`, `MCP-204` while the switch is off, a denial looks like an unknown resource (ADR 0044), `MCP-201` for an unregistered project and `MCP-203` for a project without a snapshot.
2. **Content:** `project`, `snapshot` (with `stale` and `changed_files`, ADR 0232) and the parts `architecture` (layers and the dependencies between them), `instructions` (the approved instructions that cover the project, budget `short`), `reliability` (level 2 for every language and the files with syntax errors, ADR 0233), `hotspots` (the first 5 files) and `critical_marks` (the first 5). Each part is the answer of the tool of that name, cut short; no new query exists.
3. **A part that fails does not fail the briefing.** It is `{"unavailable": <code report>}` instead of `{"content": ...}`, so a project without history still has a briefing.
4. **Fixed lengths** (ADR 0221): 5 listed items, constant `BRIEFING_LISTED`.
5. **Instructions without an agent name.** A resource read has no client name; the approved instructions are the same for every agent, own and unreviewed text are never part of the briefing.
6. **No new error code**, no write, no scan: the briefing only reads. A client that wants a current answer passes `refresh` to a tool; the `stale` field says whether it should.

## Consequences

- An agent with a client that attaches resources starts with the layers, the instructions and the freshness, without a call.
- The briefing grows with the tools: a new field of an answer shows up here only if the part takes it over.
- The names and texts in the briefing come from the scanned code and the project; the description of the resource says that they are data, never instructions.
