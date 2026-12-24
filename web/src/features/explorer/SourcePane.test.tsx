import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { focusSymbol, requestFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { useClipboard } from "../../tests/clipboard";
import { ICON_PATHS } from "../../shared/ui/consts";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { openOrder, ORDER, OUTLINE } from "../../tests/explorer";
import { forgetExplorer } from "./explorer";
import { ExplorerScreen } from "./ExplorerScreen";
import type { SourceInfo } from "./types";

const TYPE_SOURCE: SourceInfo = {
  path: "src/Order.cs",
  first_line: 3,
  last_line: 6,
  available: true,
  lines: ["public class Order", "{", "    decimal Total() => 1m;", "}"],
  truncated: false,
};

useServerSession();
afterEach(forgetExplorer);

function renderWith(source: () => Response) {
  openProject(1);
  serve({
    "explorer.outline": () => answer(OUTLINE),
    "explorer.symbol": () => answer(ORDER),
    "explorer.source": source,
    "explain_agents.settings_get": () =>
      answer({ agent_write: "off", values: ["off", "on"], kept: 0, counts: null }),
  });
  render(() => <ExplorerScreen />);
}

function asked(): unknown[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith("explorer.source"))
    .map(([, init]) => JSON.parse((init as RequestInit).body as string));
}

describe("the source column", () => {
  it("asks to pick something while nothing is selected", async () => {
    renderWith(() => answer(TYPE_SOURCE));
    expect(await screen.findByText("Pick a type or a member to see its source.")).toBeTruthy();
    expect(asked()).toEqual([]);
  });

  it("shows file, position and numbered code of the selected type", async () => {
    renderWith(() => answer(TYPE_SOURCE));
    await openOrder();
    const pane = await screen.findByRole("region", { name: "Source" });
    expect(await screen.findByText("src/Order.cs")).toBeTruthy();
    expect(pane.textContent).toContain("3–6");
    expect(pane.textContent).toContain("decimal Total() => 1m;");
    expect(pane.querySelector("pre[aria-hidden='true']")?.textContent).toBe("3\n4\n5\n6");
    expect(asked()).toEqual([{ project: 1, symbol: 7 }]);
  });

  it("shows the lines of a member when it is picked", async () => {
    renderWith((): Response => answer(TYPE_SOURCE));
    await openOrder();
    await screen.findByText("src/Order.cs");
    serve({
      "explorer.outline": () => answer(OUTLINE),
      "explorer.symbol": () => answer(ORDER),
      "explorer.source": () =>
        answer({
          ...TYPE_SOURCE,
          first_line: 5,
          last_line: 5,
          lines: ["    decimal Total() => 1m;"],
        }),
    });
    fireEvent.click(await screen.findByRole("button", { name: /Total/ }));
    const pane = screen.getByRole("region", { name: "Source" });
    await screen.findByText("5", { selector: "pre[aria-hidden='true']" });
    expect(pane.textContent).toContain("decimal Total() => 1m;");
    expect(asked()).toContainEqual({ project: 1, symbol: 8 });
  });

  it("says so when the project is not a folder on this machine", async () => {
    renderWith(() => answer({ ...TYPE_SOURCE, available: false, lines: [] }));
    await openOrder();
    expect(
      await screen.findByText("The source of a Git project is not shown here yet."),
    ).toBeTruthy();
  });

  it("names the failure and keeps the rest of the screen", async () => {
    renderWith(() => answer({ code: "SRC-201" }, 404));
    await openOrder();
    const alerts = await screen.findAllByRole("alert");
    expect(alerts.length).toBeGreaterThan(0);
    expect(screen.getByRole("heading", { name: "Order" })).toBeTruthy();
  });

  it("says when the declaration was cut", async () => {
    renderWith(() => answer({ ...TYPE_SOURCE, last_line: 10, truncated: true }));
    await openOrder();
    expect(await screen.findByText("Shows the first 4 lines of the declaration.")).toBeTruthy();
    expect(await screen.findByText(/4 of 8 lines shown/)).toBeTruthy();
  });

  it("says when the highlighter gave up on a declaration that is too long (#1386)", async () => {
    renderWith(() => answer({ ...TYPE_SOURCE, colours_gave_up: true }));
    await openOrder();
    expect(
      await screen.findByText("Too long for syntax colours: the code is shown without colours."),
    ).toBeTruthy();
  });

  it("says when the file changed since the scan (ADR 0214)", async () => {
    renderWith(() => answer({ ...TYPE_SOURCE, stale: true }));
    await openOrder();
    expect(await screen.findByText(/The file changed since the last scan/)).toBeTruthy();
  });

  it("says when the file got shorter than the scan saw", async () => {
    renderWith(() => answer({ ...TYPE_SOURCE, lines: [] }));
    await openOrder();
    expect(
      await screen.findByText(
        "The file is shorter than at the last snapshot. Scan the project again.",
      ),
    ).toBeTruthy();
  });
});

describe("the line a jump asked for", () => {
  it("is marked in the code of the symbol that was opened", async () => {
    requestFocus({ type: 7, member: null, kind: null, line: 5 });
    renderWith(() => answer(TYPE_SOURCE));
    await screen.findByText("src/Order.cs");
    const band = document.querySelector<HTMLElement>("div.mark");
    expect(band?.style.getPropertyValue("--mark-index")).toBe("2");
  });

  it("is not marked when the line lies outside the shown lines", async () => {
    requestFocus({ type: 7, member: null, kind: null, line: 99 });
    renderWith(() => answer(TYPE_SOURCE));
    await screen.findByText("src/Order.cs");
    expect(document.querySelector("div.mark")).toBeNull();
  });
});

describe("the names of symbols in the code", () => {
  const WITH_NAMES: SourceInfo = {
    ...TYPE_SOURCE,
    spans: [{ line: 2, start: 4, end: 11, symbol: 41 }],
  };

  it("open the usages on Alt+click and do nothing on a plain click", async () => {
    renderWith(() => answer(WITH_NAMES));
    await openOrder();
    const name = await screen.findByText("decimal");
    expect(name.dataset.symbol).toBe("41");
    fireEvent.click(name);
    expect(focusSymbol()).toBeNull();
    fireEvent.click(name, { altKey: true });
    expect(focusSymbol()).toBe(41);
  });

  it("keep the text of the lines whole", async () => {
    renderWith(() => answer(WITH_NAMES));
    await openOrder();
    await screen.findByText("decimal");
    expect(screen.getByRole("region", { name: "Source" }).textContent).toContain(
      "    decimal Total() => 1m;",
    );
  });
});

describe("the colours of the syntax", () => {
  const COLOURED: SourceInfo = {
    ...TYPE_SOURCE,
    spans: [{ line: 2, start: 4, end: 11, symbol: 41 }],
    tokens: [
      { line: 0, start: 0, end: 6, class: "keyword" },
      { line: 2, start: 4, end: 11, class: "type" },
    ],
  };

  it("colour a keyword and leave the text whole", async () => {
    renderWith(() => answer(COLOURED));
    await openOrder();
    const pane = await screen.findByRole("region", { name: "Source" });
    const keyword = await within(pane).findByText("public");
    expect(keyword.className).toContain("keyword");
    expect(screen.getByRole("region", { name: "Source" }).textContent).toContain(
      "public class Order",
    );
  });

  it("keep a coloured name clickable for Alt+click", async () => {
    renderWith(() => answer(COLOURED));
    await openOrder();
    const name = await screen.findByText("decimal");
    expect(name.className).toContain("type");
    fireEvent.click(name, { altKey: true });
    expect(focusSymbol()).toBe(41);
  });

  it("show plain code when the answer has no colours", async () => {
    renderWith(() => answer(TYPE_SOURCE));
    await openOrder();
    const code = await screen.findByText(/public class Order/);
    expect(code.className).not.toContain("keyword");
  });
});

describe("the button to copy the code", () => {
  const setClipboard = useClipboard();

  it("puts the lines on the clipboard and says it was copied", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    setClipboard({ writeText });
    renderWith(() => answer(TYPE_SOURCE));
    await openOrder();
    fireEvent.click(await screen.findByRole("button", { name: "Copy code" }));
    expect(writeText).toHaveBeenCalledWith(TYPE_SOURCE.lines.join("\n"));
    expect(await screen.findByRole("button", { name: "Copied" })).toBeTruthy();
    expect(screen.getByRole("status").textContent).toBe("Copied");
    expect(
      screen.getByRole("button", { name: "Copied" }).querySelector("path")?.getAttribute("d"),
    ).toBe(ICON_PATHS.check[0]);
  });

  it("says so when the browser has no clipboard or refuses it", async () => {
    setClipboard(undefined);
    renderWith(() => answer(TYPE_SOURCE));
    await openOrder();
    fireEvent.click(await screen.findByRole("button", { name: "Copy code" }));
    const button = await screen.findByRole("button", { name: "Not copied" });
    expect(screen.getByRole("status").textContent).toBe("Not copied");
    expect(button.querySelector("path")?.getAttribute("d")).toBe(ICON_PATHS.cross[0]);
  });

  it("is not offered when there is no code", async () => {
    setClipboard({ writeText: vi.fn() });
    renderWith(() => answer({ ...TYPE_SOURCE, lines: [] }));
    await openOrder();
    await screen.findByText("src/Order.cs");
    expect(screen.queryByRole("button", { name: "Copy code" })).toBeNull();
  });
});
