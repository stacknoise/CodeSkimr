import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { BareButton, Button, DangerButton, PrimaryButton } from "./Button";
import { Select } from "./Select";
import styles from "./Controls.module.css";

describe("Button", () => {
  it("is a button that does not submit and looks secondary by default", () => {
    render(() => <Button>Close</Button>);
    const button = screen.getByRole("button", { name: "Close" });
    expect(button).toHaveAttribute("type", "button");
    expect(button).toHaveClass(styles.button ?? "");
    expect(button).not.toHaveClass(styles.primary ?? "primary");
  });

  it("takes the variant, the size and the place of a screen", () => {
    render(() => (
      <PrimaryButton small class="place" disabled>
        Save
      </PrimaryButton>
    ));
    const button = screen.getByRole("button", { name: "Save" });
    expect(button).toHaveClass(styles.primary ?? "", styles.small ?? "", "place");
    expect(button).toBeDisabled();
  });

  it("has a named button for each look, and a bare one that draws nothing", () => {
    render(() => (
      <>
        <DangerButton>Delete</DangerButton>
        <BareButton>Tab</BareButton>
      </>
    ));
    expect(screen.getByRole("button", { name: "Delete" })).toHaveClass(styles.danger ?? "");
    expect(screen.getByRole("button", { name: "Tab" })).not.toHaveClass(styles.button ?? "");
  });

  it("passes clicks and the element reference on", () => {
    const onClick = vi.fn();
    let element: HTMLButtonElement | undefined;
    render(() => (
      <Button onClick={onClick} ref={(el) => (element = el)}>
        Go
      </Button>
    ));
    screen.getByRole("button", { name: "Go" }).click();
    expect(onClick).toHaveBeenCalledOnce();
    expect(element).toBe(screen.getByRole("button", { name: "Go" }));
  });
});

describe("Select", () => {
  it("is a dropdown with the options it is given", () => {
    render(() => (
      <Select aria-label="Pick" small class="place">
        <option value="a">A</option>
      </Select>
    ));
    const select = screen.getByRole("combobox", { name: "Pick" });
    expect(select).toHaveClass(styles.select ?? "", styles.small ?? "", "place");
    expect(select).toHaveDisplayValue("A");
  });
});
