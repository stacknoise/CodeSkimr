import { render } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { modelLink as link, modelRow as row, BANDS } from "../../tests/modules-model";
import { buildMatrix } from "./matrix";
import { MatrixOverview } from "./MatrixOverview";

const MODEL = buildMatrix(
  [row("A", "app"), row("B", "app"), row("C", "data")],
  [link("A", "B", 1), link("B", "C", 1)],
  BANDS,
  { grouped: true, language: "en" },
);

describe("the overview of the matrix", () => {
  it("marks one row and one column for one line of the focus", () => {
    const { container } = render(() => (
      <MatrixOverview model={MODEL} view={null} lines={["B"]} onJump={() => {}} />
    ));
    expect(container.querySelectorAll("line")).toHaveLength(2);
  });
});
