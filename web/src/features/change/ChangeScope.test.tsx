import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { ITEM, review } from "../../tests/reviewFixtures";
import { resetReview } from "./review";
import { ReviewTab } from "./ReviewTab";

useServerSession();

beforeEach(() => resetReview());

/** Serves a review whose scope can be changed. */
function serveScope(more: Record<string, () => Response> = {}) {
  serve({
    "review.list": () => answer({ reviews: [review([ITEM], 1)] }),
    "review.get": () => answer(review([ITEM], 1)),
    "review.change_scope": () => answer(review([ITEM], 1)),
    ...more,
  });
}

/** Opens the panel to change the scope of the shown review. */
async function openPanel() {
  render(() => <ReviewTab project={1} />);
  fireEvent.click(await screen.findByRole("button", { name: "Change scope" }));
}

describe("changing what a review covers", () => {
  it("asks the server for the chosen scope of this review and closes the panel", async () => {
    serveScope();
    await openPanel();
    expect(await screen.findByText(/Ticks and notes stay/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Apply scope" }));
    await waitFor(() => expect(callsOf("review.change_scope")).toHaveLength(1));
    expect(callsOf("review.change_scope")[0]).toMatchObject({ project: 1, review: 4 });
    await waitFor(() => expect(screen.queryByText(/Ticks and notes stay/)).toBeNull());
  });

  it("keeps the panel open and shows why when the server refuses the scope", async () => {
    serveScope({ "review.change_scope": () => answer({ code: "CMP-101" }, 400) });
    await openPanel();
    fireEvent.click(await screen.findByRole("button", { name: "Apply scope" }));
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByText(/Ticks and notes stay/)).toBeTruthy();
  });

  it("closes the panel with Cancel and asks for nothing", async () => {
    serveScope();
    await openPanel();
    fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(screen.queryByText(/Ticks and notes stay/)).toBeNull();
    expect(callsOf("review.change_scope")).toHaveLength(0);
  });
});
