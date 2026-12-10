# 0199 – The wait, the running request and the job of the AI explanation

Status: accepted (Anton, 7 December 2026). Label `security-sensitive` (the setting changes how long source text is on its way, and a list of running requests is new). It adds to ADR 0187 and ADR 0190 and changes none of their rules.

## Context

The first hand test of the AI explanation with a large local model (a 27B model on a computer without a strong graphics card) ran into the fixed wait of 60 seconds (`explain.ai.timeout_seconds`). That key could only be changed in the configuration file, because ADR 0187 keeps every key of `explain.ai` out of the dialog "Parameter". Besides, the page gave no sign how long the request had run, a request went on in the program when the user left the symbol, and a user who came back and pressed "Send" started the same request again.

## Decision

1. **The wait is a choice of the screen.** `explain_ai.save` takes one more number, `timeout_seconds`, from 5 to 3600. It lives in `explain-ai.json` like the other choices, is optional there (a file of an older version stays valid and the configuration counts), and wins over `explain.ai.timeout_seconds` of the configuration. The key stays in `UI_EDIT_LOCKED_KEYS` of the dialog "Parameter": only the command of the tab, with the right `explain_ai` and the proof of the UI, can change it, and the project file is still never read for `explain.ai`. The status carries the value that counts.
2. **One request per text.** The program holds the requests that run under the key of the kept answer (ADR 0190: text, provider, model, level, language, symbol). `symbols.explain_ai` that would start a request whose key runs already starts none and answers with `running_since_ms`. The entry goes when the request ends, however it ends (a guard value). Nothing is stored; a restart of the program empties the list.
3. **The preview shows what is known.** The preview carries `running_since_ms` if a request for the text runs, and the kept answer if there is one (`cached: true`, `sent: false`). Nothing is sent by that, the checks of ADR 0187 point 8 still come first, and the confirmed digest is still needed to send.
4. **The page.** While it waits it counts the seconds since the request started (the time that the program names, so also after a return to the symbol) next to the longest wait. A page that finds a running request asks for the preview every two seconds until the answer is there; "Send" is greyed out meanwhile.
5. **A job.** A request that is sent is a job of the kind `ai_explain` in the list of the panel "Background processes" (ADR 0123), with the project, the start and the outcome. It cannot be stopped from there: the request is a blocking call that has no place to look at a stop, and a request that is under way cannot be taken back.

## Consequences

- A large local model can be given the time it needs without touching a file; the program never waits longer than the saved value.
- The same text is never asked twice at the same time, which saves the cost with Anthropic and the load of a local model.
- Streaming of the answer (a wait for silence instead of the whole time) is a separate decision and package.
- Docs: `docs/explain.md` and the manual describe the field, the counter and the job. Tests: the range of the wait, a file of an older version, a second request while the first runs, the preview with a kept answer, the job in the list, and the page (counter, no second send, kept answer at once).

**Addendum (7 December 2026, issue #1480).** The tab takes a second number in the same way: `max_output_tokens`, from 256 to 32000, optional in the file, over `explain.ai.max_output_tokens`, locked in the dialog "Parameter", with the right `explain_ai` and the proof of the UI. The default of the configuration rises from 1024 to 4096, because models that think first used their budget on thoughts (XPL-603). A provider can only write what its own limit allows; the value is a request, not a promise.

**Addendum (7 December 2026, review of #1478).** A request holds a worker of the server for as long as it waits (up to an hour). So no more than two requests to the provider run at the same time; a third is refused with the new code `XPL-604` (retryable). The same request for the same text is still not a new one (point 2). A part that was cut off at the token limit is never kept (ADR 0187, #1477), so a preview never shows it as kept.
