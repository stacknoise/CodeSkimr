import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { Facts } from "./Facts";

describe("Facts", () => {
  it("shows one row of label and value per item, and takes an element as a value", () => {
    render(() => (
      <Facts
        items={[
          { label: "Kind", value: "method" },
          { label: "Place", value: <code>src/a.ts:1-3</code> },
        ]}
      />
    ));
    expect(screen.getByText("Kind").tagName).toBe("DT");
    expect(screen.getByText("method").tagName).toBe("DD");
    expect(screen.getByText("Place").tagName).toBe("DT");
    expect(screen.getByText("src/a.ts:1-3").closest("dd")).not.toBeNull();
  });

  it("is empty without items", () => {
    const { container } = render(() => <Facts items={[]} />);
    expect(container.querySelectorAll("dt")).toHaveLength(0);
  });
});
