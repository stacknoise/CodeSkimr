import { render } from "@solidjs/testing-library";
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
});
