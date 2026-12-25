import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { bodiesOf, page, serveBodies, TASK } from "../../tests/annotations";
import { answer, useServerSession } from "../../tests/commands";
import { TaskMeta } from "./Cards";
import { forgetMe } from "./me";
import { RichText } from "./RichText";
import {
  descriptionOf,
  linesText,
  ReviewTaskDialog,
  sourceLine,
  type ReviewFinding,
} from "./ReviewTaskDialog";
import { forgetAnnotations } from "./store";

useServerSession();

const TARGET = { kind: "method", name: "Shop.Domain.Order.Total" };
const FINDING: ReviewFinding = {
  title: "Discount larger than the sum is clamped silently",
  text: "Math.Max returns 0 without a hint.",
  first_line: 15,
  last_line: 16,
};

beforeEach(() => {
  openProject(1);
  forgetMe();
});
afterEach(() => forgetAnnotations());

describe("the words of a finding", () => {
  it("name the lines as one line, a range, or not at all", () => {
    expect(linesText(FINDING)).toBe("Lines 15–16");
    expect(linesText({ ...FINDING, last_line: 15 })).toBe("Line 15");
    expect(linesText({ ...FINDING, last_line: null })).toBe("Line 15");
    expect(linesText({ ...FINDING, first_line: null, last_line: null })).toBeNull();
  });

  it("end the description with the source line, with and without lines", () => {
    const now = Date.UTC(2026, 11, 18) / 1000;
    expect(sourceLine(FINDING, now)).toMatch(/^Lines 15–16 · Source: AI code review, /);
    const plain = { ...FINDING, first_line: null, last_line: null };
    expect(sourceLine(plain, now)).toMatch(/^Source: AI code review, /);
    expect(descriptionOf(FINDING, now)).toMatch(/^Math\.Max returns 0 without a hint\.\nLines/);
  });
});

/** Serves `add_task` with `reply`, shows the dialog and returns its `onClose`. */
function openDialog(reply: () => Response) {
  serveBodies({
    "annotations.add_task": reply,
    "annotations.summary": () => answer(page([])),
    "annotations.list": () => answer(page([])),
  });
  const onClose = vi.fn();
  render(() => (
    <ReviewTaskDialog project={1} target={TARGET} finding={FINDING} onClose={onClose} />
  ));
  return onClose;
}

describe("the dialog that makes a task of a finding", () => {
  it("fills title and description and saves a task with the origin ai_review, nothing else", async () => {
    const onClose = openDialog(() => answer({ ...TASK, origin: "ai_review" }));
    const title = screen.getByLabelText("Title") as HTMLInputElement;
    expect(title.value).toBe(FINDING.title);
    fireEvent.input(title, { target: { value: "  Clamp is silent  " } });
    fireEvent.click(screen.getByRole("button", { name: "Add task" }));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    const [body] = bodiesOf("annotations.add_task");
    expect(body).toMatchObject({
      project: 1,
      target: TARGET,
      title: "Clamp is silent",
      origin: "ai_review",
    });
    expect(String(body?.text)).toContain("Math.Max returns 0 without a hint.");
    expect(Object.keys(body ?? {}).sort()).toEqual([
      "origin",
      "project",
      "target",
      "text",
      "title",
    ]);
  });

  it("uses the text as given and shows no AI hint for a task of the user", async () => {
    serveBodies({
      "annotations.add_task": () => answer({ ...TASK, origin: "user" }),
      "annotations.summary": () => answer(page([])),
      "annotations.list": () => answer(page([])),
    });
    render(() => (
      <ReviewTaskDialog
        project={1}
        target={TARGET}
        finding={FINDING}
        origin="user"
        onClose={vi.fn()}
      />
    ));
    expect((screen.getByLabelText("Description") as HTMLTextAreaElement).value).toBe(FINDING.text);
    expect(screen.queryByText(/Source: AI code review/)).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Add task" }));
    await waitFor(() => expect(bodiesOf("annotations.add_task")).toHaveLength(1));
    expect(bodiesOf("annotations.add_task")[0]).toMatchObject({ origin: "user" });
  });

  it("stays open and shows the code when the server refuses", async () => {
    const onClose = openDialog(() => answer({ code: "ANN-102" }, 400));
    fireEvent.click(screen.getByRole("button", { name: "Add task" }));
    expect(await screen.findByText("ANN-102")).toBeTruthy();
    expect(onClose).not.toHaveBeenCalled();
  });

  it("cannot save without a title and closes with Cancel", () => {
    const onClose = vi.fn();
    render(() => (
      <ReviewTaskDialog
        project={1}
        target={TARGET}
        finding={{ ...FINDING, title: "" }}
        onClose={onClose}
      />
    ));
    const create = screen.getByRole("button", { name: "Add task" }) as HTMLButtonElement;
    expect(create.disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onClose).toHaveBeenCalled();
  });
});

describe("the text of a task from the review", () => {
  const TEXT = "See **this** and https://example.org";

  it("is plain text: no bold, no link", () => {
    const { container } = render(() => <RichText text={TEXT} origin="ai_review" />);
    expect(container.querySelector("strong")).toBeNull();
    expect(container.querySelector("a")).toBeNull();
    expect(container.textContent).toBe(TEXT);
  });

  it("stays in the markup of a person for any other origin", () => {
    const { container } = render(() => <RichText text={TEXT} origin="user" />);
    expect(container.querySelector("strong")?.textContent).toBe("this");
    expect(container.querySelector("a")).not.toBeNull();
  });
});

describe("the chip of a task from the review", () => {
  it("is shown for the origin ai_review and for no other", () => {
    const { container, unmount } = render(() => (
      <TaskMeta task={{ ...TASK, origin: "ai_review" }} />
    ));
    expect(container.textContent).toContain("From AI code review");
    unmount();
    const plain = render(() => <TaskMeta task={{ ...TASK, origin: "user" }} />);
    expect(plain.container.textContent).not.toContain("From AI code review");
  });
});
