import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve } from "../../tests/commands";
import type { AiAnswer } from "./aiExplain";
import type { AiStatus } from "./aiSetup";
import { AI_COMMAND, COMMAND, PART, VIEW } from "./consts";
import { chooseView, setChoosingView, showPart } from "./explain";
import { CodeParts } from "./ExplainView";
import { useExplainSession } from "./explainSession";
import type { ExplainAnswer } from "./types";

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
  symbol: 4,
  name: "Total",
  language: "csharp",
  provider: "anthropic",
  lines: 2,
  chars: 40,
  digest: "d1g3st",
  sent: false,
  cached: false,
  running_since_ms: null,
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
async function openAiView(status: AiStatus, reply: AiAnswer = SENT) {
  openProject(1);
  serve({
    [COMMAND.explain]: () => answer(FLOW),
    [AI_COMMAND.status]: () => answer(status),
    [COMMAND.explainAi]: () => answer(bodies().at(-1)?.send === true ? reply : PREVIEW),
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
    expect(screen.getByText("Source text of this method (2 lines) is sent")).toBeInTheDocument();
    expect(screen.getByText("AI · may contain mistakes")).toBeInTheDocument();
    expect(bodies().every((body) => body.send === false)).toBe(true);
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
    openProject(1);
    const kept = { ...SENT, sent: false, cached: true };
    serve({
      [COMMAND.explain]: () => answer(FLOW),
      [AI_COMMAND.status]: () => answer(STATUS),
      [COMMAND.explainAi]: () => answer(kept),
    });
    render(() => <CodeParts symbol={4} kind="method" source={<p>the source</p>} />);
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findAllByText("return sum;");
    chooseView(VIEW.ai);
    expect(await screen.findByText("It adds up the sum.")).toBeInTheDocument();
    expect(bodies().every((body) => body.send === false)).toBe(true);
  });

  it("counts the time of a request that runs and does not allow a second one", async () => {
    openProject(1);
    serve({
      [COMMAND.explain]: () => answer(FLOW),
      [AI_COMMAND.status]: () => answer(STATUS),
      [COMMAND.explainAi]: () => answer({ ...PREVIEW, running_since_ms: Date.now() - 7000 }),
    });
    render(() => <CodeParts symbol={4} kind="method" source={<p>the source</p>} />);
    fireEvent.click(screen.getByRole("tab", { name: "Explanation" }));
    await screen.findAllByText("return sum;");
    chooseView(VIEW.ai);
    expect(await screen.findByText(/for [789] s \(waits at most 60 s\)/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
  });

  it("does not leave the computer while the AI is not set up", async () => {
    await openAiView({ ...STATUS, ready: false, enabled: false });
    expect(await screen.findByText("Control flow")).toBeInTheDocument();
    expect(screen.queryByText("AI · may contain mistakes")).toBeNull();
    expect(bodies().some((body) => body.send === true)).toBe(false);
    fireEvent.click(screen.getByRole("button", { name: /Choose view/ }));
    const option = screen.getByRole("radio", { name: /AI explanation/ });
    expect(option).toHaveAttribute("aria-disabled", "true");
    await waitFor(() => expect(screen.getByRole("button", { name: "Set up AI …" })).toBeTruthy());
  });
});
