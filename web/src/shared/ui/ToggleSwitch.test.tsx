import { fireEvent, render, screen } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { ToggleSwitch } from "./ToggleSwitch";

function Sample(props: { disabled?: boolean }) {
  const [on, setOn] = createSignal(false);
  return (
    <ToggleSwitch checked={on()} onChange={setOn} disabled={props.disabled} title="why not">
      Allow it
    </ToggleSwitch>
  );
}

describe("the switch", () => {
  it("is a switch with its text as the name and turns with a press", () => {
    render(() => <Sample />);
    const control = screen.getByRole("switch", { name: "Allow it" });
    expect(control).toHaveAttribute("aria-checked", "false");
    fireEvent.click(control);
    expect(control).toHaveAttribute("aria-checked", "true");
    fireEvent.click(control);
    expect(control).toHaveAttribute("aria-checked", "false");
  });

  it("stays as it is while it is greyed out and says why", () => {
    render(() => <Sample disabled />);
    const control = screen.getByRole("switch", { name: "Allow it" });
    fireEvent.click(control);
    expect(control).toHaveAttribute("aria-checked", "false");
    expect(control).toHaveAttribute("aria-disabled", "true");
    expect(control).toHaveAttribute("title", "why not");
  });
});
