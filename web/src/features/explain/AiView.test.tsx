import { cleanup, fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve } from "../../tests/commands";
import type { AiAnswer } from "./aiExplain";
import type { AiStatus } from "./aiSetup";
import { setAiOutput } from "./aiExplain";
import { loadAiStatus } from "./aiSetup";
import { AI_COMMAND, AI_OUTPUT, COMMAND, PART, VIEW } from "./consts";
import { chooseView, setChoosingView, showPart } from "./explain";
import { CodeParts } from "./ExplainView";
import { useExplainSession } from "./explainSession";
import type { ExplainAnswer } from "./types";

// The type goes through an alias: the TSX grammar (tree-sitter-typescript 0.23) cannot parse
// `import(...)` inside the type arguments of a call and would report a syntax error.
type Consts = typeof import("./consts");

vi.mock("./consts", async (original) => ({
  ...(await original<Consts>()),
  AI_POLL_MS: 30,
}));

useExplainSession();

const FLOW: ExplainAnswer = {
  mode: "flow",
  symbol: 4,
  name: "Total",
  kind: "method",
  language: "csharp",
  stale: false,
  path: "src/Order.cs",
  first_line: 10,
  last_line: 11,
  lines: ["decimal Total()", "return sum;"],
  truncated: false,
  tokens: [],
  flow: { nodes: [], edges: [], max_nodes: 60 },
};

const STATUS: AiStatus = {
  enabled: true,
  provider: "anthropic",
  anthropic_model: "claude-sonnet-5-5",
  local_endpoint: "http://127.0.0.1:11434",
  local_model: "llama3.2",
  key_stored: true,
  ready: true,
  max_chars: 20000,
  cached_answers: 0,
  timeout_seconds: 60,
  max_output_tokens: 4096,
};

const PREVIEW: AiAnswer = {
  output: "explanation",
  pseudocode: null,
  symbol: 4,
  name: "Total",
  language: "csharp",
  provider: "anthropic",
  lines: 2,
  chars: 40,
  digest: "d1g3st",
  sent: false,
  cached: false,
  text_form: "whole",
  children: null,
  cut_off: false,
  running_since_ms: null,
  partial_text: null,
  text: null,
  model: null,
};

function bodies(): Record<string, unknown>[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(COMMAND.explainAi))
    .map(([, init]) => JSON.parse((init as RequestInit).body as string));
}

const SENT: AiAnswer = {
  ...PREVIEW,
  sent: true,
  text: "It adds up the sum.",
  model: "claude-sonnet-5-5",
};

/** Opens the view; the server answers `reply` once the text is sent, the preview before. */
async function openAiView(
  status: AiStatus,
  reply: AiAnswer = SENT,
  always?: AiAnswer,
  flow: ExplainAnswer = FLOW,
) {
  openProject(1);
  serve({
    [COMMAND.explain]: () => answer(flow),
    [AI_COMMAND.status]: () => answer(status),
    [COMMAND.explainAi]: () => answer(always ?? (bodies().at(-1)?.send === true ? reply : PREVIEW)),
  });
  render(() => <CodeParts symbol={4} kind="method" source={<p>the source</p>} />);
  fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
  await screen.findAllByText("return sum;");
  chooseView(VIEW.ai);
}

describe("the view AI explanation", () => {
  it("asks for the preview first and sends nothing", async () => {
    await openAiView(STATUS);
    expect(await screen.findByText(/Nothing sent yet/)).toBeInTheDocument();
    expect(screen.getByText("Source text of this symbol (2 lines) is sent")).toBeInTheDocument();
    expect(screen.getByText("AI · may contain mistakes")).toBeInTheDocument();
    expect(bodies().every((body) => body.send === false)).toBe(true);
  });

  it("explains a long type from an outline and offers no pseudocode for it", async () => {
    openProject(1);
    serve({
      [COMMAND.explain]: () => answer({ ...FLOW, mode: "code", kind: "class" }),
      [AI_COMMAND.status]: () => answer(STATUS),
      [COMMAND.explainAi]: () => answer({ ...PREVIEW, text_form: "outline" }),
    });
    render(() => <CodeParts symbol={4} kind="class" source={<p>the source</p>} />);
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findAllByText("return sum;");
    chooseView(VIEW.ai);
    expect(
      await screen.findByText(/only its first line and the first line of each member/),
    ).toBeVisible();
    const pseudocode = screen.getByRole("option", { name: "Pseudocode" });
    expect(pseudocode).toBeDisabled();
  });

  it("says that only an overview of the children of a module goes out, and what was left out", async () => {
    openProject(1);
    serve({
      [COMMAND.explain]: () => answer({ ...FLOW, mode: "code", kind: "namespace", lines: [] }),
      [AI_COMMAND.status]: () => answer(STATUS),
      [COMMAND.explainAi]: () =>
        answer({
          ...PREVIEW,
          text_form: "overview",
          children: { shown: 2, total: 3, left_out: 1, capped: true },
        }),
    });
    render(() => <CodeParts symbol={4} kind="namespace" source={<p>the source</p>} />);
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    chooseView(VIEW.ai);
    expect(await screen.findByText(/only an overview of its direct children/)).toBeVisible();
    expect(screen.getByText(/2 of 3 children/)).toBeVisible();
    expect(screen.getByText(/1 children are left out/)).toBeVisible();
    expect(screen.getByText(/can be too small/)).toBeVisible();
    expect(screen.getByRole("option", { name: "Pseudocode" })).toBeDisabled();
  });

  it("warns when the file changed since the scan, and only then", async () => {
    await openAiView(STATUS, SENT, undefined, { ...FLOW, stale: true });
    expect(await screen.findByText(/belongs to the source text of the last scan/)).toBeVisible();
    cleanup();
    await openAiView(STATUS);
    await screen.findByText(/Nothing sent yet/);
    expect(screen.queryByText(/belongs to the source text of the last scan/)).toBeNull();
  });

  it("sends the text only after the click and names the digest of the preview", async () => {
    await openAiView(STATUS);
    await screen.findByText(/Nothing sent yet/);
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(await screen.findByText("It adds up the sum.")).toBeInTheDocument();
    expect(bodies().at(-1)).toMatchObject({ send: true, confirm: "d1g3st", level: "simple" });
    expect(screen.getByText(/may contain mistakes. Check it against the code/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Explain again" })).toBeInTheDocument();
  });

  it("keeps the answer of a send when the status is read anew meanwhile", async () => {
    await openAiView(STATUS);
    await screen.findByText(/Nothing sent yet/);
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    await loadAiStatus();
    expect(await screen.findByText("It adds up the sum.")).toBeInTheDocument();
    expect(bodies().filter((body) => body.send === false)).toHaveLength(1);
  });

  it("shows a kept explanation as such and asks again only on the button", async () => {
    await openAiView(STATUS);
    await screen.findByText(/Nothing sent yet/);
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    await screen.findByText("It adds up the sum.");
    expect(bodies().at(-1)).toMatchObject({ send: true, refresh: false });
    fireEvent.click(screen.getByRole("button", { name: "Explain again" }));
    await waitFor(() => expect(bodies().at(-1)).toMatchObject({ send: true, refresh: true }));
  });

  it("says that a kept explanation was not sent again", async () => {
    await openAiView(STATUS, { ...SENT, sent: false, cached: true });
    await screen.findByText(/Nothing sent yet/);
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(await screen.findByText("Kept explanation, nothing was sent")).toBeInTheDocument();
  });

  it("shows a kept explanation at once, before anything is asked", async () => {
    await openAiView(STATUS, SENT, { ...SENT, sent: false, cached: true });
    expect(await screen.findByText("It adds up the sum.")).toBeInTheDocument();
    expect(bodies().every((body) => body.send === false)).toBe(true);
  });

  it("counts the time of a request that runs and does not allow a second one", async () => {
    await openAiView(STATUS, SENT, { ...PREVIEW, running_since_ms: Date.now() - 7000 });
    expect(
      await screen.findByText(/for [789] s \(gives up after 60 s without data\)/),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
  });

  it("shows the text that the AI has written so far while it works", async () => {
    await openAiView(STATUS, SENT, {
      ...PREVIEW,
      running_since_ms: Date.now() - 3000,
      partial_text: "It adds up",
    });
    expect(await screen.findByText("It adds up")).toBeInTheDocument();
    expect(screen.getByRole("timer")).toBeInTheDocument();
  });

  it("shows the text so far of the request that this page has just sent", async () => {
    await openAiView(STATUS);
    await screen.findByText(/Nothing sent yet/);
    const writing = { ...PREVIEW, running_since_ms: Date.now(), partial_text: "It adds" };
    fetchMock.mockImplementation((_path: string, init: RequestInit) =>
      JSON.parse(init.body as string).send === true
        ? new Promise<Response>(() => undefined)
        : Promise.resolve(answer(writing)),
    );
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(await screen.findByText("It adds")).toBeInTheDocument();
  });

  it("says that an explanation stops at the token limit", async () => {
    await openAiView(STATUS, { ...SENT, cut_off: true });
    await screen.findByText(/Nothing sent yet/);
    fireEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(await screen.findByText(/reached its token limit/)).toBeInTheDocument();
  });

  it("does not leave the computer while the AI is not set up", async () => {
    await openAiView({ ...STATUS, ready: false, enabled: false });
    expect(await screen.findByText("Control flow")).toBeInTheDocument();
    expect(screen.queryByText("AI · may contain mistakes")).toBeNull();
    expect(bodies().some((body) => body.send === true)).toBe(false);
    fireEvent.click(screen.getByRole("button", { name: /Choose view/ }));
    const option = screen.getByRole("radio", { name: /AI explanation/ });
    expect(option).toHaveAttribute("aria-disabled", "true");
    await waitFor(() => expect(screen.getByRole("button", { name: "Set up AI" })).toBeTruthy());
  });

  it("looks again while a request runs, and stops when the view is left", async () => {
    await openAiView(STATUS, SENT, { ...PREVIEW, running_since_ms: Date.now() - 1000 });
    await waitFor(() => expect(bodies().length).toBeGreaterThan(2));
    cleanup();
    const left = bodies().length;
    await new Promise((resolve) => setTimeout(resolve, 150));
    expect(bodies().length).toBeLessThanOrEqual(left + 1);
    const after = bodies().length;
    await new Promise((resolve) => setTimeout(resolve, 150));
    expect(bodies().length).toBe(after);
  });

  it("does not look again after a look that failed", async () => {
    await openAiView(STATUS, SENT, { ...PREVIEW, running_since_ms: Date.now() - 1000 });
    await waitFor(() => expect(bodies().length).toBeGreaterThan(1));
    serve({
      [COMMAND.explain]: () => answer(FLOW),
      [AI_COMMAND.status]: () => answer(STATUS),
      [COMMAND.explainAi]: () => answer({ code: "XPL-601", message: "down" }, 502),
    });
    await screen.findByRole("alert");
    const failedAt = bodies().length;
    await new Promise((resolve) => setTimeout(resolve, 200));
    expect(bodies().length).toBe(failedAt);
  });

  describe("with the output pseudocode", () => {
    const PSEUDO: AiAnswer = {
      ...SENT,
      output: "pseudocode",
      text: "[]",
      pseudocode: [
        { first_line: 11, last_line: 11, text: "return the sum" },
        { first_line: null, last_line: null, text: "a line that is not there" },
      ],
    };

    afterEach(() => setAiOutput(AI_OUTPUT.explanation));

    async function openPseudocode() {
      await openAiView(STATUS, PSEUDO, PSEUDO);
      await screen.findByRole("button", { name: "Explain again" });
      fireEvent.change(screen.getByRole("combobox", { name: "Output" }), {
        target: { value: AI_OUTPUT.pseudocode },
      });
    }

    it("asks for the output and shows the pseudocode as a block of code", async () => {
      await openPseudocode();
      expect(await screen.findByText("a line that is not there")).toBeInTheDocument();
      expect(bodies().at(-1)).toMatchObject({ output: "pseudocode" });
      expect(screen.getByRole("group", { name: "The AI pseudocode of Total" })).toBeVisible();
    });

    it("marks the lines of the code that a click on a line of the pseudocode names", async () => {
      await openPseudocode();
      fireEvent.click(await screen.findByText(/the sum/));
      await waitFor(() =>
        expect(document.querySelector("[data-line='11'][class*='lineOn']")).not.toBeNull(),
      );
      expect(document.querySelector("[data-line='10'][class*='lineOn']")).toBeNull();
    });

    it("marks the line of the pseudocode that a click on a line of the code names", async () => {
      await openPseudocode();
      await screen.findByText(/the sum/);
      fireEvent.click(document.querySelector("[data-line='11']") as Element);
      await waitFor(() =>
        expect(document.querySelectorAll("[class*='lineOn']").length).toBeGreaterThan(1),
      );
    });

    it("gives a line without a link no mark and says why", async () => {
      await openPseudocode();
      const line = (await screen.findByText("a line that is not there")).closest("[title]");
      expect(line).toHaveAttribute("title", expect.stringContaining("no link"));
      fireEvent.click(line as Element);
      expect(document.querySelector("[class*='lineOn']")).toBeNull();
    });
  });
});
