# 0200 – The explanation of the AI arrives in parts

Status: accepted (Anton, 7 December 2026). Labels `security-sensitive` (the program reads a long answer from a connection that it does not control, and a new library, `tokio`, comes into the adapter) and `new-dependency` (`tokio` is already in the workspace, but not in this crate). It adds to ADR 0187 and ADR 0199 and changes none of their rules.

## Context

A large local model needs minutes for one explanation (ADR 0199). With one answer at the end the screen only counts seconds, and the wait must be set to the longest possible total time, so a connection that stalls after a minute is noticed only at the end. Anton asked for the text to show as it is written and for a wait that counts the time without data, not the whole time.

## Decision

1. **The provider is asked for parts.** The request carries `stream: true`. Anthropic answers with server-sent events (`message_start`, `content_block_delta`, `message_delta`, `message_stop`, `error`), a local model in the chat form of the `OpenAI` API (`data: {…}` lines, ended by `finish_reason` or `data: [DONE]`). Nothing else is sent: the code that is sent and the checks before it (ADR 0187) are unchanged.
2. **The wait is the time without data.** `explain.ai.timeout_seconds` (and its value in the tab, ADR 0199) is the longest time without any data. Every part starts it again. A connection that ends before the provider said it is done is `XPL-601`, like a silence. The program reads the parts with `tokio` on a small runtime of its own inside the adapter (a blocking client cannot time out a read), so a request that is given up is closed at once by dropping it.
3. **Three limits per answer.** The time without data (point 2), the size (no more than 4 MiB of data are read) and the total time (one hour). The last two end the reading with the text that is there, marked `cut_off` (ADR 0187, #1477), or with `XPL-601` if there is none.
4. **A server that does not stream is read as before.** If the answer is not `text/event-stream`, the body is read in one piece (up to 1 MiB) and parsed as JSON; the wait is then the time until the data come, as in ADR 0199.
5. **The text so far reaches the screen by the running request.** The port `AiExplainer` gets `explain_in_parts` (its default calls `explain` and hands over the whole text once). The command writes the text so far into the list of the running requests (ADR 0199), cut at 256 KiB. `symbols.explain_ai` answers the preview of a running request with `partial_text`. The page that sent the request looks at the preview every second and shows `partial_text`; a page that is opened later sees it the same way. The call that sends still answers once, with the complete explanation.
6. **Only a complete answer is kept.** A part is never put into the cache, never shown as kept, and gone when the request ends. A cut-off answer is not kept either (#1477).
7. **No new right.** Reading `partial_text` needs the right and the proof of the UI of the call that asks for the preview (ADR 0187), as before.

## Consequences

- The text appears about every second (the page looks at the running request that often, it is not pushed), and a stalled provider is given up after the wait without data, not after the whole time.
- `tokio` joins the crate; the dependency direction (blueprint 4.2) is unchanged because it is no workspace crate.
- Tests: a stub that sends parts (shown part by part, Anthropic and local), one that goes silent, one that ends early, one that never ends (size limit), and the old stubs with plain JSON (the fall back).
