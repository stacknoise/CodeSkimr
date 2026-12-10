# 0173 – The pipeline under the percentage, the percentage per step

Status: accepted (request of Anton, 2026-12-03, thread "Scan-Pipeline unter der Prozentanzeige").

## Context

Since ADR 0155 the pipeline of the tab "Scan" sat in the folded section "Performance" at the end of the tab, and the big percentage was the share of the files that were parsed (at most 99 while the scan ran). Anton wants to follow a scan where the percentage is: the pipeline directly under it, the percentage always for the step that runs, and the parse times of the languages as part of the step "Parse".

## Decision

1. **Place.** The pipeline is the section "Pipeline" directly under the card with the percentage. It is a `FoldSection`: folded by default, open while a scan runs, and what the user chose stays. "Performance" keeps the table of the languages.
2. **Percentage per step.** The percentage and the bar of the card show the current step, the last stage that reported ("Step 3 of 6: Parse"). Each step starts at 0 and ends at 100, then the next starts at 0. A step that does not know how far it is shows 0; the step "Save" counts the steps of the write; a finished scan shows 100. The list of projects keeps its share of the files.
3. **Parse times as sub-steps.** Under the stage "Parse" every language with a recorded parse time is listed (slowest first) once the stage is over. The server keeps the times of the last full scan, so the list is headed "Parse time per language (last full scan)". The column of the table of languages stays.
4. **An arrow on every folded section.** The head of a `FoldSection` shows a triangle (right when folded, down when open). It is a rule of `docs/design.md`, section 5a.

## Consequences

- `web/src/features/scan`: `PipelineSection` in `Pipeline.tsx`, `stepPercent` and `currentStage` in `run.ts`, the arrow in `FoldSection`; new keys `scan-progress-step`, `scan-parse-languages` (de, en). No server change.
- `docs/ui.md` and `docs/design.md` describe the change. The pictures of the manual are renewed with the next refresh (ADR 0166).
