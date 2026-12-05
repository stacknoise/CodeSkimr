import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { AiAnswer } from "./aiExplain";
import type { AiStatus } from "./aiSetup";
import { AI_COMMAND, COMMAND, PART, VIEW } from "./consts";
import { chooseView, setChoosingView, showPart } from "./explain";
import { CodeParts } from "./ExplainView";
import type { ExplainAnswer } from "./types";

useServerSession();
afterEach(() => {
  showPart(PART.source);
  setChoosingView(false);
  chooseView(VIEW.flow);
});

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
  text: null,
  model: null,
};

function bodies(): Record<string, unknown>[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(COMMAND.explainAi))
    .map(([, init]) => JSON.parse((init as RequestInit).body as string));
}

async function openAiView(status: AiStatus) {
  openProject(1);
  serve({
    [COMMAND.explain]: () => answer(FLOW),
    [AI_COMMAND.status]: () => answer(status),
    [COMMAND.explainAi]: () =>
      answer(
        bodies().at(-1)?.send === true
          ? { ...PREVIEW, sent: true, text: "It adds up the sum.", model: "claude-sonnet-5-5" }
          : PREVIEW,
      ),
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
