import { cleanup, fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve } from "../../tests/commands";
import { AI_COMMAND, COMMAND as EXPLAIN_COMMAND, PART } from "../explain/consts";
import { showPart } from "../explain/explain";
import { CodeParts } from "../explain/ExplainView";
import { useExplainSession } from "../explain/explainSession";
import { READY_AI_STATUS } from "../../tests/aiStatus";
import type { AiStatus } from "../explain/aiSetup";
import { REVIEW_COMMAND } from "./consts";
import { openReviewTab } from "./open";
import { resetReview } from "./review";
import type { ReviewPreview, ReviewResult } from "./types";

// The type goes through an alias: the TSX grammar cannot parse `import(...)` inside the type
// arguments of a call and would report a syntax error.
type Consts = typeof import("./consts");

vi.mock("./consts", async (original) => ({
  ...(await original<Consts>()),
  REVIEW_POLL_MS: 30,
}));

useExplainSession();

afterEach(() => {
  resetReview();
  cleanup();
});

const STATUS = READY_AI_STATUS;

const CODE = [
  { line: 10, text: "decimal Total()" },
  { line: 11, text: "{" },
  { line: 12, text: "  return Math.Max(sum, 0m);" },
  { line: 13, text: "}" },
];

const PREVIEW: ReviewPreview = {
  symbol: 4,
  name: "Total",
  kind: "method",
  language: "csharp",
  provider: "anthropic",
  model: "claude-sonnet-5-5",
  lines: 4,
  chars: 60,
  tokens_estimate: 15,
  max_chars: 400000,
  key_check: "clean",
  instruction: "Review this code and name every finding.",
  code: CODE,
  digest: "d1g3st",
  running_id: null,
};

const RESULT: ReviewResult = {
  id: 1,
  symbol: 4,
  state: "done",
  started_ms: 1000,
  finished_ms: 15000,
  provider: "anthropic",
  model: "claude-sonnet-5-5",
  tokens: 1240,
  code: CODE,
  findings: [
    {
      severity: "medium",
      title: "Clamped silently",
      text: "Max hides it.",
      file: null,
      first_line: 11,
      last_line: 12,
    },
    {
      severity: "note",
      title: "No line",
      text: "Outside the text.",
      file: null,
      first_line: 90,
      last_line: 99,
    },
  ],
};

function calls(command: string): Record<string, unknown>[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(command))
    .map(([, init]) => JSON.parse(((init as RequestInit).body as string | undefined) ?? "{}"));
}

/** Shows the symbol with the server answering as `handlers` say, and selects the tab. */
async function openWith(
  handlers: Record<string, () => Response>,
  select: () => void = () => showPart(PART.review),
  target?: { kind: string; name: string },
) {
  openProject(1);
  serve({ [AI_COMMAND.status]: () => answer(STATUS), ...handlers });
  render(() => <CodeParts symbol={4} kind="method" target={target} source={<p>the source</p>} />);
  await waitFor(() => expect(calls(AI_COMMAND.status).length).toBeGreaterThan(0));
  select();
}

/** Opens the tab; `get` answers the look at the running review. */
function openReview(status: AiStatus = STATUS, get: () => Response = () => answer(RESULT)) {
  return openWith({
    [AI_COMMAND.status]: () => answer(status),
    [REVIEW_COMMAND.preview]: () => answer(PREVIEW),
    [REVIEW_COMMAND.start]: () => answer({ id: 1 }),
    [REVIEW_COMMAND.get]: get,
    [REVIEW_COMMAND.cancel]: () => answer({}),
    [EXPLAIN_COMMAND.explain]: () => answer({}, 500),
  });
}

describe("the tab AI code review", () => {
  it("is greyed out with its reason while no AI is set up", async () => {
    await openReview({ ...STATUS, ready: false, enabled: false });
    const tab = await screen.findByRole("tab", { name: "AI code review" });
    await waitFor(() => expect(tab).toHaveAttribute("aria-disabled", "true"));
    expect(tab).toHaveAttribute("title", expect.stringContaining("No AI set up"));
    fireEvent.click(tab);
    expect(calls(REVIEW_COMMAND.preview)).toHaveLength(0);
  });

  it("shows what is sent first and sends nothing", async () => {
    await openReview();
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    expect(await screen.findByText("Review this code and name every finding.")).toBeVisible();
    expect(screen.getByText(/4 lines · 60 characters · about 15 tokens/)).toBeVisible();
    expect(screen.getByText("The path is not sent")).toBeVisible();
    expect(screen.getByText("no keys found")).toBeVisible();
    expect(screen.getByText("return Math.Max(sum, 0m);")).toBeVisible();
    expect(calls(REVIEW_COMMAND.start)).toHaveLength(0);
  });

  it("starts with the digest of the preview and shows the result of the run", async () => {
    let looks = 0;
    await openReview(STATUS, () => {
      looks += 1;
      return answer(looks < 2 ? { ...RESULT, state: "running" } : RESULT);
    });
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Start review" }));
    expect(await screen.findByText("AI code review is running")).toBeVisible();
    expect(calls(REVIEW_COMMAND.start)[0]).toMatchObject({
      project: 1,
      symbol: 4,
      focus: "general",
      digest: "d1g3st",
    });
    expect(await screen.findByText("Clamped silently")).toBeVisible();
    expect(screen.getByText("Shown only, not stored")).toBeVisible();
    expect(screen.getByText(/14 s · 1,240 tokens · 2 findings/)).toBeVisible();
  });

  it("marks the lines of a finding and gives one outside the text no link", async () => {
    await openReview();
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Start review" }));
    const first = (await screen.findByText("Clamped silently")).closest("article") as HTMLElement;
    expect(within(first).getByRole("button", { name: "Show lines" })).toBeVisible();
    const second = screen.getByText("No line").closest("article") as HTMLElement;
    expect(within(second).queryByRole("button", { name: "Show lines" })).toBeNull();
    fireEvent.click(within(first).getByRole("button", { name: "Show lines" }));
    expect(first).toHaveAttribute("aria-current", "true");
    fireEvent.click(second);
    expect(second).not.toHaveAttribute("aria-current");
  });

  it("goes back to the preview on run again and keeps the result behind it", async () => {
    await openReview();
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Start review" }));
    await screen.findByText("Clamped silently");
    fireEvent.click(screen.getByRole("button", { name: "Run again" }));
    expect(await screen.findByRole("button", { name: "Start review" })).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Back to the last result" }));
    expect(await screen.findByText("Clamped silently")).toBeVisible();
  });

  it("ends the request on cancel", async () => {
    await openReview(STATUS, () => answer({ ...RESULT, state: "running" }));
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Start review" }));
    const cancel = await screen.findByRole("button", { name: "Cancel" });
    await waitFor(() => expect(cancel).toBeEnabled());
    fireEvent.click(cancel);
    await waitFor(() =>
      expect(calls(REVIEW_COMMAND.cancel)[0]).toMatchObject({ project: 1, id: 1 }),
    );
    expect(await screen.findByRole("button", { name: "Start review" })).toBeVisible();
  });

  it("takes up a review that runs from before", async () => {
    await openWith({
      [REVIEW_COMMAND.preview]: () => answer({ ...PREVIEW, running_id: 1 }),
      [REVIEW_COMMAND.get]: () => answer({ ...RESULT, state: "running" }),
    });
    expect(await screen.findByText("AI code review is running")).toBeVisible();
  });

  it("names the failure of the preview by its code", async () => {
    await openWith({
      [REVIEW_COMMAND.preview]: () => answer({ code: "XPL-503" }, 400),
    });
    expect(await screen.findByRole("alert")).toBeVisible();
  });

  it("copies the findings as plain text", async () => {
    const write = vi.fn((_text: string) => Promise.resolve());
    vi.stubGlobal("navigator", { clipboard: { writeText: write } });
    await openReview();
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Start review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Copy as text" }));
    await waitFor(() => expect(write).toHaveBeenCalled());
    expect(write.mock.calls[0]?.[0]).toBe(
      "[medium] Clamped silently (lines 11–12)\nMax hides it.\n\n[note] No line\nOutside the text.",
    );
  });

  it("opens the result of a review by its id for the jump of the message panel", async () => {
    await openWith(
      {
        [REVIEW_COMMAND.preview]: () => answer(PREVIEW),
        [REVIEW_COMMAND.get]: () => answer(RESULT),
      },
      () => openReviewTab(1, 1),
    );
    expect(await screen.findByText("Clamped silently")).toBeVisible();
    expect(calls(REVIEW_COMMAND.get)[0]).toMatchObject({ project: 1, id: 1 });
  });

  it("makes a task of a finding in the dialog of the annotations", async () => {
    await openWith(
      {
        [REVIEW_COMMAND.preview]: () => answer(PREVIEW),
        [REVIEW_COMMAND.start]: () => answer({ id: 1 }),
        [REVIEW_COMMAND.get]: () => answer(RESULT),
      },
      () => showPart(PART.review),
      { kind: "method", name: "Shop.Order.Total" },
    );
    fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
    fireEvent.click(await screen.findByRole("button", { name: "Start review" }));
    const card = (await screen.findByText("Clamped silently")).closest("article") as HTMLElement;
    fireEvent.click(within(card).getByRole("button", { name: "Create task" }));
    expect(await screen.findByRole("heading", { name: "Add task" })).toBeVisible();
    expect(screen.getByDisplayValue("Clamped silently")).toBeVisible();
  });
});
