import { render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { ITEM, OTHER, review } from "../../tests/reviewFixtures";
import { resetReview } from "./review";
import { ReviewTab } from "./ReviewTab";

useServerSession();

beforeEach(() => resetReview());

/** Three reviews: one with something changed again, a finished one and an untouched one. */
function threeReviews() {
  const again = review([ITEM, OTHER], 1);
  again.progress.changed_again = 1;
  const reviews = [
    { ...again, id: 3, name: "Cart rework" },
    { ...review([ITEM], 1), id: 2, name: "Payment pass" },
    { ...review([ITEM, OTHER]), id: 1, name: "First look" },
  ];
  serve({
    "review.list": () => answer({ reviews }),
    "review.get": () => answer(reviews[0]),
  });
}

describe("the table My reviews", () => {
  it("lists every review with its size, its progress and how far it is", async () => {
    threeReviews();
    render(() => <ReviewTab project={1} />);
    const table = await screen.findByRole("table", { name: "My reviews" });
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(4);
    expect(within(rows[1] as HTMLElement).getByText("1 changed again")).toBeTruthy();
    expect(within(rows[2] as HTMLElement).getByText("completed")).toBeTruthy();
    expect(within(rows[3] as HTMLElement).getByText("open")).toBeTruthy();
    expect(within(rows[3] as HTMLElement).getByText("2")).toBeTruthy();
  });

  it("marks the first way to start a review as recommended", async () => {
    threeReviews();
    render(() => <ReviewTab project={1} />);
    expect(await screen.findAllByText("recommended")).toHaveLength(1);
  });
});
