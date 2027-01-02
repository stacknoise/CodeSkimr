import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { resetReview } from "./review";
import { ReviewTab } from "./ReviewTab";
import { bodiesOf, page, serveBodies, TASK } from "../../tests/annotations";
import { ITEM, LEVELS, OTHER, review, serveWithLevels } from "../../tests/reviewFixtures";

useServerSession();

beforeEach(() => resetReview());

/** Serves a review with levels and opens its working mode at the first symbol. */
async function openWorkingMode() {
  serveWithLevels();
  render(() => <ReviewTab project={1} />);
  fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
  await screen.findByText("Breaks a layer rule");
}

describe("the levels and the working mode of the view Review", () => {
  it("shows the level of each item in the list and the progress per level", async () => {
    serveWithLevels();
    render(() => <ReviewTab project={1} />);
    // Each level is named twice: on the pill of its row and as a figure of the progress.
    expect(await screen.findAllByText("High")).toHaveLength(2);
    expect(screen.getAllByText("Routine")).toHaveLength(2);
    expect(screen.getAllByText("0 of 1")).toHaveLength(2);
  });

  it("shows the reasons of the first symbol in the working mode and checks it with Enter", async () => {
    serveWithLevels();
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
    expect(await screen.findByText("Breaks a layer rule")).toBeTruthy();
    expect(screen.getByText("hard")).toBeTruthy();
    fireEvent.keyDown(window, { key: "Enter" });
    await waitFor(() => expect(callsOf("review.set_state")).toHaveLength(1));
    expect(callsOf("review.set_state")[0]).toMatchObject({
      state: "checked",
      name: "Shop.Cart.Pay",
    });
  });

  it("walks the queue with J and K and says when a level may be too low", async () => {
    await openWorkingMode();
    fireEvent.keyDown(window, { key: "j" });
    expect(await screen.findByText(/may be too low/)).toBeTruthy();
    fireEvent.keyDown(window, { key: "k" });
    expect(await screen.findByText("Breaks a layer rule")).toBeTruthy();
  });

  it("leaves the keys to a button, a field and a key with a modifier, and takes J in capitals", async () => {
    await openWorkingMode();
    const entry = screen.getAllByRole("button", { name: /Shop\.Cart\.Total/ })[0] as HTMLElement;
    fireEvent.keyDown(entry, { key: "Enter" });
    fireEvent.keyDown(window, { key: "Enter", ctrlKey: true });
    fireEvent.keyDown(window, { key: "Enter", repeat: true });
    expect(callsOf("review.set_state")).toHaveLength(0);
    fireEvent.keyDown(window, { key: "J" });
    expect(await screen.findByText(/may be too low/)).toBeTruthy();
  });

  it("goes on to the next symbol after Later and says which one of the queue is current", async () => {
    serveWithLevels();
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
    await screen.findByText("1 of 2");
    expect(screen.getAllByRole("button", { current: true })).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "Later" }));
    await waitFor(() => expect(callsOf("review.set_state")).toHaveLength(1));
    expect(callsOf("review.set_state")[0]).toMatchObject({ state: "later" });
    expect(await screen.findByText("2 of 2")).toBeTruthy();
  });

  it("groups the queue by level, with the objected ones last under their own heading", async () => {
    serveWithLevels([
      { ...OTHER, objection: { kind: "missing_test", reason: "No test", improved: false } },
      ITEM,
    ]);
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
    await screen.findByRole("heading", { name: "Look at first" });
    const headings = screen.getAllByRole("heading", { level: 3 }).map((each) => each.textContent);
    expect(headings.indexOf("Look at first")).toBeLessThan(
      headings.indexOf("Objected, waits for the agent"),
    );
    const names = screen.getAllByRole("button", { name: /Shop\.Cart\./ }).map((b) => b.textContent);
    expect(names[0]).toContain("Shop.Cart.Pay");
  });

  it("puts an item without a level after the levels and before the objected ones", async () => {
    serveWithLevels([
      { ...OTHER, objection: { kind: "missing_test", reason: "No test", improved: false } },
      { ...ITEM, item: "file", name: "src/cart.ts", kind: null },
      ITEM,
    ]);
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
    await screen.findByRole("heading", { name: "Look at first" });
    const queue = within(screen.getByRole("list", { name: "Queue of the review" }));
    const names = queue.getAllByRole("button").map((each) => each.textContent ?? "");
    expect(names.findIndex((each) => each.includes("Shop.Cart.Pay"))).toBe(0);
    expect(names.findIndex((each) => each.includes("src/cart.ts"))).toBeLessThan(
      names.findIndex((each) => each.includes("Shop.Cart.Total")),
    );
  });

  it("goes back to the overview and says so when everything is checked", async () => {
    serveWithLevels([
      { ...ITEM, state: "checked" },
      { ...OTHER, state: "checked" },
    ]);
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
    expect(await screen.findByText("Everything in this review is checked.")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Overview" }));
    expect(await screen.findByLabelText("Items of the review")).toBeTruthy();
  });

  it("makes a task for the agent of the symbol with the reasons, with the origin user", async () => {
    serveBodies({
      "review.list": () => answer({ reviews: [review([ITEM, OTHER])] }),
      "review.get": () => answer(review([ITEM, OTHER])),
      "review.levels": () => answer(LEVELS),
      "annotations.add_task": () => answer(TASK),
      "annotations.summary": () => answer(page([])),
      "annotations.list": () => answer(page([])),
    });
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
    await screen.findByText("Breaks a layer rule");
    fireEvent.click(screen.getByRole("button", { name: "Task for the agent" }));
    expect((screen.getByLabelText("Title") as HTMLInputElement).value).toBe(
      "Check Shop.Cart.Pay again",
    );
    expect(screen.queryByText("AI code review")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Add task" }));
    await waitFor(() => expect(bodiesOf("annotations.add_task")).toHaveLength(1));
    const [body] = bodiesOf("annotations.add_task");
    expect(body).toMatchObject({ origin: "user", target: { name: "Shop.Cart.Pay" } });
    expect(String(body?.text)).toContain("layer");
  });

  it("keeps the levels after an item was ticked", async () => {
    await openWorkingMode();
    fireEvent.keyDown(window, { key: "Enter" });
    await waitFor(() => expect(callsOf("review.set_state")).toHaveLength(1));
    fireEvent.click(await screen.findByRole("button", { name: "Overview" }));
    expect((await screen.findAllByText("High")).length).toBeGreaterThan(0);
  });

  it("keeps the list when the levels cannot be read", async () => {
    serve({
      "review.list": () => answer({ reviews: [review([ITEM])] }),
      "review.get": () => answer(review([ITEM])),
    });
    render(() => <ReviewTab project={1} />);
    expect(await screen.findByText("Shop.Cart.Pay")).toBeTruthy();
    expect(screen.queryByText("High")).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
