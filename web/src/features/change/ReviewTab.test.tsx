import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, callsOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { resetReview, reviewShown } from "./review";
import { ReviewTab } from "./ReviewTab";
import { ITEM, review } from "../../tests/reviewFixtures";

useServerSession();

/** An item that was checked and has changed since. */
const AGAIN = { ...ITEM, state: "checked", freshness: "content" };

/** Serves a review with that one item, and what else a test adds. */
function serveChecked(more: Record<string, () => Response>) {
  serve({
    "review.list": () => answer({ reviews: [review([AGAIN], 1)] }),
    "review.get": () => answer(review([AGAIN], 1)),
    ...more,
  });
}

beforeEach(() => resetReview());

describe("the view Review", () => {
  it("says so when there is no review and starts one with the name", async () => {
    serve({
      "review.list": () => answer({ reviews: [] }),
      "review.create": () => answer(review([ITEM])),
    });
    render(() => <ReviewTab project={1} />);
    expect(await screen.findByText(/No review of this change yet/)).toBeTruthy();
    const start = screen.getByRole("button", { name: "Start review" }) as HTMLButtonElement;
    expect(start.disabled).toBe(false);
    fireEvent.input(screen.getByLabelText("Name of the new review"), {
      target: { value: "Checkout rework" },
    });
    fireEvent.click(start);
    await waitFor(() => expect(callsOf("review.create")).toHaveLength(1));
    expect(callsOf("review.create")[0]).toMatchObject({ project: 1, name: "Checkout rework" });
  });

  it("lists the items, ticks one and asks the server to hold the state", async () => {
    serve({
      "review.list": () => answer({ reviews: [review([ITEM])] }),
      "review.get": () => answer(review([ITEM])),
      "review.set_state": () => answer({ review: 4, item: { ...ITEM, state: "checked" } }),
    });
    render(() => <ReviewTab project={1} />);
    expect(await screen.findByText("Shop.Cart.Pay")).toBeTruthy();
    fireEvent.click(screen.getByLabelText("Check Shop.Cart.Pay"));
    await waitFor(() => expect(callsOf("review.set_state")).toHaveLength(1));
    expect(callsOf("review.set_state")[0]).toMatchObject({
      project: 1,
      review: 4,
      state: "checked",
      name: "Shop.Cart.Pay",
    });
    expect(fetchMock).toHaveBeenCalled();
  });

  it("marks an item that changed again after it was checked", async () => {
    serveChecked({});
    render(() => <ReviewTab project={1} />);
    expect(await screen.findByText("changed again")).toBeTruthy();
    expect((screen.getByLabelText("Check Shop.Cart.Pay") as HTMLInputElement).checked).toBe(false);
  });

  it("sends checked again for an item that changed again, and not open", async () => {
    serveChecked({
      "review.set_state": () => answer({ review: 4, item: { ...AGAIN, freshness: "current" } }),
    });
    render(() => <ReviewTab project={1} />);
    fireEvent.click(await screen.findByLabelText("Check Shop.Cart.Pay"));
    await waitFor(() => expect(callsOf("review.set_state")).toHaveLength(1));
    expect(callsOf("review.set_state")[0]).toMatchObject({ state: "checked" });
  });

  it("drops the answer of a project that was left while it was read", async () => {
    let release: (value: Response) => void = () => undefined;
    const late = new Promise<Response>((resolve) => (release = resolve));
    fetchMock.mockImplementation((path: string) =>
      path.endsWith("review.list") ? late : Promise.resolve(answer({ code: "API-201" }, 404)),
    );
    render(() => <ReviewTab project={1} />);
    resetReview();
    release(answer({ reviews: [review([ITEM])] }));
    await waitFor(() => expect(fetchMock).toHaveBeenCalled());
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(reviewShown()).toBeNull();
  });

  it("starts a review since the last one with a name made of its name", async () => {
    serve({
      "review.list": () =>
        answer({ reviews: [{ ...review([ITEM]), name: "First pass", targets: [2] }] }),
      "review.get": () => answer(review([ITEM])),
      "review.create": () => answer(review([ITEM])),
      "scans.list": () => answer({ snapshots: [{ snapshot: 6 }, { snapshot: 2 }], keep: null }),
    });
    render(() => <ReviewTab project={1} />);
    expect(await screen.findByText("Everything since my last review")).toBeTruthy();
    const start = screen.getByRole("button", { name: "Start review" }) as HTMLButtonElement;
    await waitFor(() => expect(start.disabled).toBe(false));
    fireEvent.click(start);
    await waitFor(() => expect(callsOf("review.create")).toHaveLength(1));
    expect(callsOf("review.create")[0]).toMatchObject({ name: "Since First pass", base: 2 });
  });

  it("cuts the suggested name at the longest name a review may have", async () => {
    const long = "L".repeat(120);
    serve({
      "review.list": () => answer({ reviews: [{ ...review([ITEM]), name: long, targets: [2] }] }),
      "review.get": () => answer(review([ITEM])),
      "review.create": () => answer(review([ITEM])),
    });
    render(() => <ReviewTab project={1} />);
    await screen.findByText("Everything since my last review");
    const start = screen.getByRole("button", { name: "Start review" }) as HTMLButtonElement;
    await waitFor(() => expect(start.disabled).toBe(false));
    fireEvent.click(start);
    await waitFor(() => expect(callsOf("review.create")).toHaveLength(1));
    expect(String(callsOf("review.create")[0]?.name)).toHaveLength(80);
  });
});
