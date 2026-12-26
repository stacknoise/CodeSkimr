# 0299 – A module and the modules it holds are no ring

Status: accepted (Anton, 26 December 2026, decision card, option "Ja, nicht mehr zählen"; proposed on 2026-12-26). Label `blueprint-change`: it refines ADR 0108 (cycles between modules) and blueprint rule R-04.

## Context

Since ADR 0287 every `mod` of a Rust package is a namespace of its own (`pkg`, `pkg::parser`, `pkg::render`). The root file of a package uses its submodules, and a submodule uses what the root declares (`use super::Error`). The graph counts both edges, so every package with a few submodules is a ring. The scan of the self project with rc.8 showed 3 cycles after 0 before, all of the shape package plus its own submodules (issue #2366). The edges were not checked one by one.

## Options

1. Keep counting them. Every Rust package that has a root with items and submodules that use them is reported; the rule `cycles` cannot be switched on for Rust projects.
2. Edges between a module and a module inside it do not count for rings (chosen).
3. Only for Rust. It would need a language in the graph; the graph has names only.

## Decision

1. **An edge between a module and a module it holds does not take part in the search for rings.** `a` holds `b` if the name of `b` is the name of `a` followed by `::` and more. `pkg` and `pkg_extra` do not hold each other.
2. **A ring between modules that do not hold each other is still a cycle**, also if the edges of a parent are involved on the way (`pkg::a` to `other`, `other` to `pkg::a`).
3. **Only `find_cycles` changes.** Coupling, risks, layer edges and the graph itself keep all edges, so the numbers of incoming and outgoing references stay as they were.
4. The rule is read for every name with `::` (Rust, C++); names joined with `.` keep the old meaning (see consequences).

## Consequences

- The cycle count of Rust projects falls; the three cycles of the self scan are expected to go unless a ring between sibling modules is behind them. Measured after the next scan.
- A rule `cycles` in a project file reports fewer findings after the update; baselines keep working because only findings can vanish.
- No migration and no full scan: the cycles are computed on every read.
- Names joined with `.` (C#, Java, TypeScript) are not touched: a namespace `App` that uses `App.Views` and back stays a ring there, because those namespaces are separate declarations and not one unit.
- A ring that closes only through the edge between a module and the module it holds (`pkg::a` uses `other`, `other` uses `pkg`, `pkg` uses `pkg::a`) is no longer found, because that edge is left out. This is accepted: `pkg` and `pkg::a` are one unit, so the ring is the pair `pkg::a` and `other` through `pkg`, which stays visible when `other` also uses `pkg::a` or the reverse.
- C++ names use `::` too, so C++ projects are affected as well. The cycle count of a C++ project is checked after its next scan (follow-up of this ADR).
