import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { LevelPreview } from "./LevelPreview";

describe("LevelPreview", () => {
  it("shows the layers of a level side by side and the side lane apart", () => {
    render(() => (
      <LevelPreview
        width={300}
        layers={[
          { name: "app", namespaces: ["app"] },
          { name: "adapters", namespaces: ["a"], level: 2 },
          { name: "i18n", namespaces: ["i"], level: 2 },
          { name: "web", namespaces: ["web"], level: "side" },
        ]}
      />
    ));
    expect(screen.getAllByRole("listitem")).toHaveLength(2);
    expect(screen.getByText("adapters").parentElement).toBe(screen.getByText("i18n").parentElement);
    expect(screen.getByText("web")).toBeTruthy();
  });

  it("says so when there is nothing to show", () => {
    render(() => <LevelPreview width={300} layers={[]} />);
    expect(screen.queryAllByRole("listitem")).toHaveLength(0);
  });
});
