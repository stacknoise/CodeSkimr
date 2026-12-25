import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, callsOf, useServerSession } from "../../tests/commands";
import { CODE, serveWithLevels, ITEM, OTHER } from "../../tests/reviewFixtures";
import { resetReview } from "./review";
import { ReviewTab } from "./ReviewTab";

useServerSession();

beforeEach(() => resetReview());

/** Opens the working mode of a review whose code answers as given. */
async function openWith(code: () => Response) {
  serveWithLevels([ITEM, OTHER], { "review.code_diff": code });
  render(() => <ReviewTab project={1} />);
  fireEvent.click(await screen.findByRole("button", { name: "Working mode" }));
}

describe("the code of the symbol in the working mode", () => {
  it("shows the old and the new line of a change and asks for the item of the review", async () => {
    await openWith(() => answer(CODE));
    expect(await screen.findByText("charge(total);")).toBeTruthy();
    expect(screen.getByText("charge(total, tax);")).toBeTruthy();
    expect(screen.getByText("log(total);")).toBeTruthy();
    expect(screen.getByText("Before: src/cart.ts:10")).toBeTruthy();
    expect(callsOf("review.code_diff")[0]).toMatchObject({
      project: 1,
      name: "Shop.Cart.Pay",
      kind: "method",
    });
  });

  it("says why the code is not shown for a project that is no Git project", async () => {
    await openWith(() => answer({ ...CODE, available: false, reason: "not_git", rows: [] }));
    expect(await screen.findByText(/for Git projects only/)).toBeTruthy();
  });

  it("says that the code could not be read, for example without the right to read source", async () => {
    await openWith(() => answer({ code: "AUTH-401" }, 401));
    expect(await screen.findByText(/could not be read/)).toBeTruthy();
    expect(screen.getByText("Breaks a layer rule")).toBeTruthy();
  });
});
