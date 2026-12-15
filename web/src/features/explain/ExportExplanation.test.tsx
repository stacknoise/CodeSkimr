import { cleanup, fireEvent, render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { installExportExplanations, markExportPage } from "../../shared/ui/exportPage";
import { showPart } from "./explain";
import { PART } from "./consts";
import { CodeParts } from "./ExplainView";

afterEach(() => {
  cleanup();
  installExportExplanations(undefined);
});

function parts(symbol: number) {
  return render(() => <CodeParts symbol={symbol} kind="method" source={<p>facts</p>} />);
}

describe("the explanation in an export", () => {
  it("has no tab bar when the export holds no text for the symbol", () => {
    markExportPage();
    installExportExplanations({});
    parts(4);
    expect(screen.queryByRole("tab")).toBeNull();
    expect(screen.getByText("facts")).toBeTruthy();
  });

  it("shows the kept text, with a choice of the level when both are held", () => {
    markExportPage();
    installExportExplanations({
      "4": [
        { level: "simple", language: "en", text: "Adds the lines up." },
        { level: "precise", language: "en", text: "Sums price times count." },
      ],
    });
    showPart(PART.explain);
    parts(4);
    expect(screen.getByText("Adds the lines up.")).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Precise" }));
    expect(screen.getByText("Sums price times count.")).toBeTruthy();
    expect(screen.queryByRole("tab", { name: "Sequence" })).toBeNull();
  });
});
