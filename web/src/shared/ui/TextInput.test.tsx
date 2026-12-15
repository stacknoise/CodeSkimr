import { fireEvent, render } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { TextInput } from "./TextInput";

describe("TextInput", () => {
  it("is a text input without autofill", () => {
    const { container } = render(() => <TextInput aria-label="name" />);
    const input = container.querySelector("input");
    expect(input?.getAttribute("type")).toBe("text");
    expect(input?.getAttribute("autocomplete")).toBe("off");
  });

  it("keeps the type and the attributes of the screen", () => {
    const { container } = render(() => <TextInput type="search" value="abc" mono />);
    const input = container.querySelector("input");
    expect(input?.getAttribute("type")).toBe("search");
    expect(input?.value).toBe("abc");
  });

  it("hands the element to a ref function", () => {
    let seen: HTMLInputElement | undefined;
    render(() => <TextInput ref={(element) => (seen = element)} />);
    expect(seen?.tagName).toBe("INPUT");
  });

  it("carries an icon button inside the field that acts on a press", () => {
    let pressed = 0;
    const { container, getByRole } = render(() => (
      <TextInput
        type="search"
        aria-label="name"
        action={{ icon: "search", label: "Pick", title: "Pick one", onClick: () => (pressed += 1) }}
      />
    ));
    const button = getByRole("button", { name: "Pick" });
    expect(button.getAttribute("title")).toBe("Pick one");
    expect(container.querySelector("span input")).not.toBeNull();
    fireEvent.click(button);
    expect(pressed).toBe(1);
  });

  it("greys the button of the field out when it is disabled", () => {
    const { getByRole } = render(() => (
      <TextInput
        aria-label="name"
        action={{
          icon: "search",
          label: "Pick",
          title: "Pick one",
          disabled: true,
          onClick: () => {},
        }}
      />
    ));
    expect((getByRole("button", { name: "Pick" }) as HTMLButtonElement).disabled).toBe(true);
  });
});
