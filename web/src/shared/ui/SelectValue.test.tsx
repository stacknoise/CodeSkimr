import { render } from "@solidjs/testing-library";
import { createSignal, For } from "solid-js";
import { describe, expect, it } from "vitest";
import { Select } from "./Select";

describe("Select", () => {
  it("shows the value that is set, also when the options are made after it", () => {
    const { container } = render(() => (
      <Select value="b">
        <For each={["a", "b", "c"]}>{(option) => <option value={option}>{option}</option>}</For>
      </Select>
    ));
    expect(container.querySelector("select")?.value).toBe("b");
  });

  it("shows the value when the options come later and the value stays the same", () => {
    const [items, setItems] = createSignal<string[]>([]);
    const { container } = render(() => (
      <Select value="c">
        <option value="a">a</option>
        <For each={items()}>{(option) => <option value={option}>{option}</option>}</For>
      </Select>
    ));
    setItems(["b", "c"]);
    expect(container.querySelector("select")?.value).toBe("c");
  });
});
