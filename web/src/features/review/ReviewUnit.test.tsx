import { cleanup, fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock } from "../../tests/commands";
import { AI_COMMAND } from "../explain/consts";
import { showPart } from "../explain/explain";
import { PART } from "../explain/consts";
import { TypeParts } from "../explain/ExplainView";
import { useExplainSession } from "../explain/explainSession";
import type { AiStatus } from "../explain/aiSetup";
import { REVIEW_COMMAND } from "./consts";
import { resetReview } from "./review";
import type { ReviewFile, ReviewPreview } from "./types";

useExplainSession();

afterEach(() => {
  resetReview();
  cleanup();
});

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

const FILES: ReviewFile[] = [
  {
    id: 1,
    path: "src/Order.cs",
    lines: 214,
    chars: 6000,
    status: "included",
    reason: null,
    selected: true,
  },
  {
    id: 2,
    path: "src/Customer.cs",
    lines: 341,
    chars: 9000,
    status: "included",
    reason: null,
    selected: true,
  },
  {
    id: 3,
    path: "src/Orders.g.cs",
    lines: 5200,
    chars: 90000,
    status: "generated",
    reason: null,
    selected: false,
  },
  {
    id: 4,
    path: "src/.env",
    lines: 3,
    chars: 40,
    status: "left_out",
    reason: "name",
    selected: false,
  },
];

function previewFor(files: number[], chars = 15000): ReviewPreview {
  return {
    symbol: 7,
    name: "Shop.Domain",
    kind: "namespace",
    language: "csharp",
    provider: "anthropic",
    model: "claude-sonnet-5-5",
    unit: true,
    lines: 555,
    chars,
    tokens_estimate: Math.round(chars / 4),
    max_chars: 400000,
    key_check: "clean",
    instruction: "Review these files.",
    code: [],
    files: FILES.map((file) => ({ ...file, selected: files.includes(file.id) })),
    confirm_needed_files: files.length,
    digest: `digest-${files.join("-")}`,
    running_id: null,
  };
}

function bodies(command: string): Record<string, unknown>[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(command))
    .map(([, init]) => JSON.parse(((init as RequestInit).body as string | undefined) ?? "{}"));
}

/** Opens the tab of a namespace; the preview follows the files the call names. */
async function openUnit(chars = 15000) {
  openProject(1);
  fetchMock.mockImplementation((path: string, init: RequestInit) => {
    const id = path.replace("/api/v1/commands/", "");
    const body = JSON.parse((init.body as string | undefined) ?? "{}") as {
      files?: number[];
      view_file?: number;
    };
    if (id === AI_COMMAND.status) {
      return Promise.resolve(answer(STATUS));
    }
    if (id === REVIEW_COMMAND.preview) {
      const read = previewFor(body.files ?? [1, 2], chars);
      const viewed =
        body.view_file === undefined ? {} : { file_text: [{ line: 1, text: "class Order {}" }] };
      return Promise.resolve(answer({ ...read, ...viewed }));
    }
    if (id === REVIEW_COMMAND.start) {
      return Promise.resolve(answer({ id: 1 }));
    }
    return Promise.resolve(answer({}, 500));
  });
  render(() => <TypeParts symbol={7} kind="namespace" overview={<p>the overview</p>} />);
  await waitFor(() => expect(bodies(AI_COMMAND.status).length).toBeGreaterThan(0));
  showPart(PART.review);
  fireEvent.click(await screen.findByRole("tab", { name: "AI code review" }));
}

describe("the review of a namespace", () => {
  it("offers the tab and lists the files with the default choice", async () => {
    await openUnit();
    expect(await screen.findByText("src/Order.cs")).toBeVisible();
    expect(screen.getByRole("checkbox", { name: "src/Order.cs" })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: "src/Orders.g.cs" })).not.toBeChecked();
    expect(screen.getByText("generated")).toBeVisible();
    expect(screen.getByRole("checkbox", { name: "src/.env" })).toBeDisabled();
    expect(screen.getByText("left out: sensitive name")).toBeVisible();
    expect(bodies(REVIEW_COMMAND.start)).toHaveLength(0);
  });

  it("does not start before the confirmation and names the files when it does", async () => {
    await openUnit();
    const start = await screen.findByRole("button", { name: "Send all code and start review" });
    await waitFor(() => expect(start).toBeDisabled());
    fireEvent.click(
      screen.getByRole("checkbox", { name: /I confirm that the code of these 2 files/ }),
    );
    await waitFor(() => expect(start).toBeEnabled());
    fireEvent.click(start);
    await waitFor(() => expect(bodies(REVIEW_COMMAND.start)).toHaveLength(1));
    expect(bodies(REVIEW_COMMAND.start)[0]).toMatchObject({
      symbol: 7,
      files: [1, 2],
      confirm_files: 2,
      digest: "digest-1-2",
    });
  });

  it("asks for a new preview and takes back the confirmation when a file is unticked", async () => {
    await openUnit();
    const confirm = await screen.findByRole("checkbox", { name: /I confirm/ });
    fireEvent.click(confirm);
    fireEvent.click(screen.getByRole("checkbox", { name: "src/Customer.cs" }));
    await waitFor(() =>
      expect(bodies(REVIEW_COMMAND.preview).some((body) => body.files?.toString() === "1")).toBe(
        true,
      ),
    );
    expect(await screen.findByRole("checkbox", { name: /these 1 files/ })).not.toBeChecked();
    fireEvent.click(screen.getByRole("checkbox", { name: /I confirm/ }));
    fireEvent.click(screen.getByRole("button", { name: "Send all code and start review" }));
    await waitFor(() =>
      expect(bodies(REVIEW_COMMAND.start)[0]).toMatchObject({ files: [1], digest: "digest-1" }),
    );
  });

  it("refuses to start above the limit and says nothing is cut", async () => {
    await openUnit(500000);
    expect(await screen.findByText(/more than the limit of 400,000/)).toBeVisible();
    fireEvent.click(await screen.findByRole("checkbox", { name: /I confirm/ }));
    expect(screen.getByRole("button", { name: "Send all code and start review" })).toBeDisabled();
  });

  it("shows the exact text of one file", async () => {
    await openUnit();
    fireEvent.click(
      (await screen.findAllByRole("button", { name: "View text" }))[0] as HTMLElement,
    );
    expect(await screen.findByText("class Order {}")).toBeVisible();
    expect(bodies(REVIEW_COMMAND.preview).some((body) => body.view_file !== undefined)).toBe(true);
    expect(vi.isMockFunction(fetchMock)).toBe(true);
  });
});
