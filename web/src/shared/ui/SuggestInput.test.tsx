import { fireEvent, render } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { SuggestInput } from "./SuggestInput";

const NAMES = ["feature/scaffold", "main", "release"];
const UNSORTED = ["release", "Main", "feature/scaffold"];

describe("SuggestInput", () => {
  it("offers all suggestions although the field already holds one of them", () => {
    const { getByRole, getAllByRole } = render(() => (
      <SuggestInput suggestions={NAMES} value="feature/scaffold" onPick={() => undefined} />
    ));
    fireEvent.click(getByRole("combobox"));
    expect(getAllByRole("option").map((entry) => entry.textContent)).toEqual(NAMES);
  });

  it("lists the suggestions alphabetically", () => {
    const { getByRole, getAllByRole } = render(() => (
      <SuggestInput suggestions={UNSORTED} onPick={() => undefined} />
    ));
    fireEvent.click(getByRole("combobox"));
    expect(getAllByRole("option").map((entry) => entry.textContent)).toEqual([
      "feature/scaffold",
      "Main",
      "release",
    ]);
  });

  it("hands a pick on and closes the list", () => {
    let picked = "";
    const { getByRole, getByText, queryAllByRole } = render(() => (
      <SuggestInput suggestions={NAMES} value="main" onPick={(value) => (picked = value)} />
    ));
    fireEvent.click(getByRole("combobox"));
    fireEvent.click(getByText("release"));
    expect(picked).toBe("release");
    expect(queryAllByRole("option")).toHaveLength(0);
  });

  it("opens with the arrow key", () => {
    const { getByRole, queryAllByRole } = render(() => (
      <SuggestInput suggestions={NAMES} onPick={() => undefined} />
    ));
    expect(queryAllByRole("option")).toHaveLength(0);
    fireEvent.keyDown(getByRole("combobox"), { key: "ArrowDown" });
    expect(queryAllByRole("option")).toHaveLength(NAMES.length);
  });
});
