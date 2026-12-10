import { fireEvent, render, screen } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { FoldSection } from "./FoldSection";

function shown() {
  const [wanted, setWanted] = createSignal(false);
  render(() => (
    <FoldSection title="Part" wanted={wanted()}>
      inside
    </FoldSection>
  ));
  return { setWanted, group: () => screen.getByRole("group", { name: "Part" }) };
}

/** Sets `open` and fires the event the browser fires after it. */
function toggle(group: HTMLElement, open: boolean) {
  (group as HTMLDetailsElement).open = open;
  fireEvent(group, new Event("toggle"));
}

describe("the folded section", () => {
  it("opens while wanted and folds again when it is no longer wanted", () => {
    const { setWanted, group } = shown();
    expect(group()).not.toHaveAttribute("open");
    setWanted(true);
    toggle(group(), true);
    expect(group()).toHaveAttribute("open");
    setWanted(false);
    expect(group()).not.toHaveAttribute("open");
  });

  it("keeps what the user chose", () => {
    const { setWanted, group } = shown();
    toggle(group(), true);
    setWanted(true);
    setWanted(false);
    expect(group()).toHaveAttribute("open");
  });
});

describe("the arrow of the folded section", () => {
  it("is in the head and hidden from assistive technology", () => {
    render(() => (
      <FoldSection title="Part" wanted={false}>
        inside
      </FoldSection>
    ));
    const arrow = screen.getByRole("group", { name: "Part" }).querySelector("summary > span");
    expect(arrow).toHaveAttribute("aria-hidden", "true");
  });
});
