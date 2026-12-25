import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ITEM, review } from "../../tests/reviewFixtures";
import { CopyReview } from "./CopyReview";
import type { ReviewAnswer } from "./reviewTypes";

afterEach(() => vi.unstubAllGlobals());

describe("the button that copies a review as Markdown", () => {
  it("puts the text on the clipboard and says so", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    render(() => <CopyReview review={review([ITEM]) as ReviewAnswer} />);
    fireEvent.click(screen.getByRole("button", { name: "Copy as Markdown" }));
    await waitFor(() => expect(writeText).toHaveBeenCalledTimes(1));
    expect(String((writeText.mock.calls as unknown[][])[0]?.[0])).toContain("`Shop.Cart.Pay`");
    expect(await screen.findByText("Copied")).toBeTruthy();
  });

  it("says when nothing was copied", async () => {
    vi.stubGlobal("navigator", {});
    render(() => <CopyReview review={review([ITEM]) as ReviewAnswer} />);
    fireEvent.click(screen.getByRole("button", { name: "Copy as Markdown" }));
    expect(await screen.findByText("Not copied")).toBeTruthy();
  });
});
