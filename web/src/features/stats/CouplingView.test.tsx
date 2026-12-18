import { fireEvent, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { pendingFocus } from "../../shared/navigation/navigation";
import { answer, fetchMock } from "../../tests/commands";
import { openStatsTab, useStatsSession } from "../../tests/statsKit";
import type { CoupledPair, CouplingAnswer } from "./types";

function pair(a: string, b: string, patch: Partial<CoupledPair> = {}): CoupledPair {
  return {
    a,
    b,
    shared: 37,
    changes_a: 43,
    changes_b: 50,
    coupling: 86,
    hidden: true,
    last: 1_765_000_000,
    recent: [{ created: 1_765_000_000, changed: 14 }],
    type_a: 1,
    type_b: null,
    ...patch,
  };
}

const ANSWER: CouplingAnswer = {
  scans: 90,
  skipped: 4,
  total: 2,
  hidden: 1,
  pairs: [
    pair("src/Order.cs", "src/Invoice.cs"),
    pair("src/Cart.cs", "src/CartDto.cs", { hidden: false, coupling: 94, shared: 52 }),
  ],
};

useStatsSession();

async function openCoupling(coupling: CouplingAnswer = ANSWER) {
  await openStatsTab(/Change coupling/, { "stats.change_coupling": () => answer(coupling) });
}

describe("the tab Change coupling (ADR 0220)", () => {
  it("lists the pairs, marks the hidden one and shows its details", async () => {
    await openCoupling();
    const table = await screen.findByRole("table", { name: "Pairs of files by change coupling" });
    expect(table.textContent).toContain("src/Order.cs");
    expect(table.textContent).toContain("hidden");
    expect(table.textContent).toContain("dependency");
    expect(await screen.findByText("37 of 43 scans of the less changed file")).toBeTruthy();
    expect(await screen.findByText("14 files changed")).toBeTruthy();
  });

  it("asks for the minimum and the filter that are chosen", async () => {
    await openCoupling();
    fireEvent.click(
      await screen.findByRole("switch", { name: "Only without a dependency in the code" }),
    );
    await waitFor(() => {
      const bodies = fetchMock.mock.calls
        .filter(([path]) => path === "/api/v1/commands/stats.change_coupling")
        .map(([, init]) => JSON.parse((init as RequestInit).body as string));
      expect(bodies.some((body) => body.only_hidden === true)).toBe(true);
      expect(bodies[0].skip_updates).toBe(true);
    });
  });

  it("cuts the pairs to one language", async () => {
    await openCoupling();
    fireEvent.change(await screen.findByLabelText("Language"), { target: { value: "csharp" } });
    await waitFor(() => {
      const languages = fetchMock.mock.calls
        .filter(([path]) => path === "/api/v1/commands/stats.change_coupling")
        .map(([, init]) => JSON.parse((init as RequestInit).body as string).language);
      expect(languages.at(-1)).toBe("csharp");
    });
  });

  it("opens the first type of a file in the explorer", async () => {
    await openCoupling();
    const buttons = await screen.findAllByRole("button", { name: "src/Order.cs" });
    fireEvent.click(buttons[0]!);
    expect(pendingFocus()).toMatchObject({ type: 1 });
  });

  it("selects a row with the keyboard", async () => {
    await openCoupling();
    const rows = await screen.findAllByRole("row");
    const cart = rows.find((row) => row.textContent?.includes("Cart.cs"))!;
    fireEvent.keyDown(cart, { key: " " });
    await waitFor(() => expect(cart.getAttribute("aria-current")).toBe("true"));
  });

  it("says that nothing reaches the minimum", async () => {
    await openCoupling({ ...ANSWER, total: 0, hidden: 0, pairs: [] });
    expect(await screen.findByText(/No pair of files reaches the minimum/)).toBeTruthy();
  });
});
