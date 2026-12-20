import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { EditorsPanel } from "./EditorsPanel";
import { countdownText, groupedCode } from "./editors";

const NOW = 1_800_000_000;
const ROWS = [
  {
    id: 2,
    name: "VS Code 1.9x",
    kind: "vscode",
    host: "arbeits-pc",
    created: NOW - 600,
    last_used: NOW - 60,
  },
  {
    id: 1,
    name: "Visual Studio 17.12",
    kind: "visualstudio",
    host: "buero",
    created: NOW - 9000,
    last_used: null,
  },
];

function list(editors: unknown[]) {
  return answer({ schema: 1, editors });
}

useServerSession();

beforeEach(() => {
  localStorage.clear();
  setLanguage("en");
  vi.useFakeTimers({ shouldAdvanceTime: true, now: NOW * 1000 });
});
afterEach(() => vi.useRealTimers());

describe("the code of a pairing", () => {
  it("is shown in two groups and the time as minutes and seconds", () => {
    expect(groupedCode("K7QM29XA")).toBe("K7QM-29XA");
    expect(countdownText(102)).toBe("1:42");
    expect(countdownText(0)).toBe("0:00");
    expect(countdownText(-5)).toBe("0:00");
  });
});

describe("the tab Editors", () => {
  it("lists the editors with their last use and says so when there is none", async () => {
    serve({ "editors.list": () => list(ROWS) });
    render(() => <EditorsPanel />);
    expect(await screen.findByText("VS Code 1.9x")).toBeInTheDocument();
    expect(screen.getByText("never")).toBeInTheDocument();
    expect(screen.getByText("1 minute ago")).toBeInTheDocument();
    expect(screen.getByRole("columnheader", { name: /Actions/ })).toBeInTheDocument();
  });

  it("sorts by a press on a head", async () => {
    serve({ "editors.list": () => list(ROWS) });
    render(() => <EditorsPanel />);
    await screen.findByText("VS Code 1.9x");
    fireEvent.click(screen.getByRole("button", { name: /^Computer/ }));
    const first = screen.getAllByRole("row")[1] as HTMLElement;
    expect(within(first).getByText("arbeits-pc")).toBeInTheDocument();
  });

  it("shows a code with its countdown and a new code voids the old one", async () => {
    let n = 0;
    serve({
      "editors.list": () => list([]),
      "editors.pairing_start": () =>
        answer({ schema: 1, code: n++ === 0 ? "K7QM29XA" : "ABCD2345", expires_in_seconds: 120 }),
    });
    render(() => <EditorsPanel />);
    fireEvent.click(await screen.findByRole("button", { name: "Connect editor" }));
    expect(await screen.findByText("K7QM-29XA")).toBeInTheDocument();
    expect(screen.getByRole("timer")).toHaveTextContent("Valid for 2:00 more");
    await vi.advanceTimersByTimeAsync(5000);
    expect(screen.getByRole("timer")).toHaveTextContent("1:55");
    fireEvent.click(screen.getByRole("button", { name: "Generate new code" }));
    expect(await screen.findByText("ABCD-2345")).toBeInTheDocument();
    expect(screen.queryByText("K7QM-29XA")).not.toBeInTheDocument();
  });

  it("says that the code has expired after 120 seconds", async () => {
    serve({
      "editors.list": () => list([]),
      "editors.pairing_start": () =>
        answer({ schema: 1, code: "K7QM29XA", expires_in_seconds: 120 }),
    });
    render(() => <EditorsPanel />);
    fireEvent.click(await screen.findByRole("button", { name: "Connect editor" }));
    await screen.findByText("K7QM-29XA");
    await vi.advanceTimersByTimeAsync(121_000);
    expect(await screen.findByText("The code has expired.")).toBeInTheDocument();
    expect(screen.queryByText("K7QM-29XA")).not.toBeInTheDocument();
  });

  it("asks before it disconnects and sends the id", async () => {
    serve({
      "editors.list": () => list(ROWS),
      "editors.revoke": () => list([ROWS[1]]),
    });
    render(() => <EditorsPanel />);
    await screen.findByText("VS Code 1.9x");
    fireEvent.click(screen.getByRole("button", { name: "Disconnect VS Code 1.9x on arbeits-pc" }));
    const dialog = await screen.findByRole("dialog", { name: "Disconnect editor?" });
    expect(callsOf("editors.revoke")).toHaveLength(0);
    fireEvent.click(within(dialog).getByRole("button", { name: "Disconnect" }));
    await waitFor(() => expect(screen.queryByText("VS Code 1.9x")).not.toBeInTheDocument());
    expect(callsOf("editors.revoke")).toEqual([{ id: 2 }]);
  });

  it("closes the question with Cancel and disconnects nothing", async () => {
    serve({ "editors.list": () => list(ROWS) });
    render(() => <EditorsPanel />);
    await screen.findByText("VS Code 1.9x");
    fireEvent.click(screen.getByRole("button", { name: "Disconnect VS Code 1.9x on arbeits-pc" }));
    const dialog = await screen.findByRole("dialog");
    fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
    expect(callsOf("editors.revoke")).toHaveLength(0);
  });

  it("shows the registered text when pairing is refused", async () => {
    serve({
      "editors.list": () => list([]),
      "editors.pairing_start": () => answer({ code: "EDT-501", message: "x" }, 429),
    });
    render(() => <EditorsPanel />);
    fireEvent.click(await screen.findByRole("button", { name: "Connect editor" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });
});
