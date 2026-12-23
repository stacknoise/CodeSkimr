import { createSignal } from "solid-js";
import { fireEvent, render } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { movedTo, SuggestInput } from "./SuggestInput";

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

  it("marks an entry with the arrows, picks it with Enter and closes with Esc", () => {
    let picked = "";
    const { getByRole, queryAllByRole } = render(() => (
      <SuggestInput suggestions={NAMES} onPick={(value) => (picked = value)} />
    ));
    const field = getByRole("combobox");
    fireEvent.keyDown(field, { key: "ArrowDown" });
    fireEvent.keyDown(field, { key: "ArrowDown" });
    fireEvent.keyDown(field, { key: "ArrowDown" });
    fireEvent.keyDown(field, { key: "ArrowUp" });
    const marked = queryAllByRole("option").find((entry) => entry.ariaSelected === "true");
    expect(marked?.textContent).toBe("main");
    expect(field.getAttribute("aria-activedescendant")).toBe(marked?.id);
    fireEvent.keyDown(field, { key: "Enter" });
    expect(picked).toBe("main");
    expect(queryAllByRole("option")).toHaveLength(0);
    fireEvent.keyDown(field, { key: "ArrowDown" });
    expect(queryAllByRole("option")).toHaveLength(NAMES.length);
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(queryAllByRole("option")).toHaveLength(0);
  });

  it("leaves Enter alone while no entry is marked", () => {
    const { getByRole } = render(() => (
      <SuggestInput suggestions={NAMES} onPick={() => undefined} />
    ));
    const field = getByRole("combobox");
    fireEvent.click(field);
    expect(fireEvent.keyDown(field, { key: "Enter" })).toBe(true);
  });

  it("keeps the marked position inside the list", () => {
    expect(movedTo(-1, "ArrowDown", 3)).toBe(0);
    expect(movedTo(2, "ArrowDown", 3)).toBe(2);
    expect(movedTo(0, "ArrowUp", 3)).toBe(0);
  });

  it("forgets the marked entry when the user types on, so Enter keeps the typed text", () => {
    let picked = "";
    const { getByRole } = render(() => (
      <SuggestInput suggestions={NAMES} onPick={(value) => (picked = value)} />
    ));
    const field = getByRole("combobox");
    fireEvent.keyDown(field, { key: "ArrowDown" });
    fireEvent.input(field, { target: { value: "ma" } });
    fireEvent.keyDown(field, { key: "Enter" });
    expect(picked).toBe("");
  });

  it("marks nothing when the list gets shorter than the marked position", () => {
    const [names, setNames] = createSignal(NAMES);
    const { getByRole, getAllByRole } = render(() => (
      <SuggestInput suggestions={names()} onPick={() => undefined} />
    ));
    const field = getByRole("combobox");
    for (let step = 0; step < NAMES.length; step++) fireEvent.keyDown(field, { key: "ArrowDown" });
    setNames(["main"]);
    expect(getAllByRole("option").every((entry) => entry.ariaSelected === "false")).toBe(true);
  });
});
