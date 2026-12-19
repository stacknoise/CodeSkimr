import { cleanup, fireEvent, render, screen, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { useExplainSession } from "../explain/explainSession";
import { ReviewResultView, resultText } from "./ReviewResult";
import type { ReviewResult } from "./types";

useExplainSession();

afterEach(cleanup);

const RESULT: ReviewResult = {
  id: 1,
  symbol: 7,
  state: "done",
  started_ms: 1000,
  finished_ms: 9000,
  provider: "anthropic",
  model: "claude-sonnet-5-5",
  tokens: null,
  code: [],
  files: [
    { id: 1, path: "src/Order.cs", code: [{ line: 1, text: "class Order {}" }] },
    {
      id: 2,
      path: "src/Customer.cs",
      code: [
        { line: 1, text: "class Customer {" },
        { line: 2, text: "  string name;" },
        { line: 3, text: "}" },
      ],
    },
  ],
  findings: [
    {
      severity: "medium",
      title: "Name is never set",
      text: "The field stays empty.",
      file: "src/Customer.cs",
      first_line: 2,
      last_line: 2,
    },
    {
      severity: "note",
      title: "Unknown file",
      text: "The model named a file that was not sent.",
      file: "src/Other.cs",
      first_line: 1,
      last_line: 1,
    },
  ],
};

describe("the result of the review of a unit", () => {
  it("shows the first file and opens the file of a finding that is picked", () => {
    render(() => <ReviewResultView result={RESULT} onAgain={() => undefined} />);
    expect(screen.getByText("class Order {}")).toBeVisible();
    const card = screen.getByText("Name is never set").closest("article") as HTMLElement;
    expect(within(card).getByText("src/Customer.cs")).toBeVisible();
    fireEvent.click(within(card).getByRole("button", { name: "Show lines" }));
    expect(screen.getByText("string name;")).toBeVisible();
    expect(screen.queryByText("class Order {}")).toBeNull();
    expect(card).toHaveAttribute("aria-current", "true");
  });

  it("gives a finding that names a file that was not sent no link", () => {
    render(() => <ReviewResultView result={RESULT} onAgain={() => undefined} />);
    const card = screen.getByText("Unknown file").closest("article") as HTMLElement;
    expect(within(card).queryByRole("button", { name: "Show lines" })).toBeNull();
  });

  it("names the file of a finding in the copied text", () => {
    expect(resultText(RESULT)).toContain("Name is never set · src/Customer.cs (lines 2)");
  });
});
