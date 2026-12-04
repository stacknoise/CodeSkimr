import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { JUDGED_COMMAND } from "./consts";
import { certainPercent } from "./judged";
import { JudgedOn } from "./JudgedOn";

useServerSession();

function overview(certain: number, probable: number, snapshot: number | null = 3) {
  serve({ [JUDGED_COMMAND]: () => answer({ snapshot, references: { certain, probable } }) });
}

describe("certainPercent", () => {
  it("rounds the share and calls a scan without references fully certain", () => {
    expect(certainPercent({ certain: 3120, presumed: 1040 })).toBe(75);
    expect(certainPercent({ certain: 0, presumed: 0 })).toBe(100);
  });
});

describe("JudgedOn", () => {
  it("says how many references are certain and that the presumed ones are not judged", async () => {
    overview(3120, 1040);
    render(() => <JudgedOn project={1} />);
    const card = await screen.findByRole("region", { name: "How sure is this result?" });
    expect(card).toHaveTextContent("3,120 of 4,160 references (75 %) are certain");
    expect(card).toHaveTextContent("The 1,040 presumed ones are not judged");
    expect(screen.getByRole("img", { name: "Certain references: 75 %" })).toBeInTheDocument();
  });

  it("says that all references are judged when none is presumed", async () => {
    overview(50, 0);
    render(() => <JudgedOn project={1} />);
    expect(
      await screen.findByText("All 50 references are certain, so the rules judge all of them."),
    ).toBeInTheDocument();
  });

  it("shows nothing without a scan", async () => {
    overview(0, 0, null);
    render(() => <JudgedOn project={1} />);
    await Promise.resolve();
    expect(screen.queryByRole("region")).toBeNull();
  });
});
