import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ToolsInfo } from "../projects/types";
import { IndexersPanel } from "./IndexersPanel";

const LISTING: ToolsInfo = {
  checked_at: 1_800_000_000,
  languages: [],
  tools: [
    {
      tool: "scip-typescript",
      role: "indexer",
      state: "ready",
      languages: ["typescript"],
      found: "0.6.2",
      required: "0.3.11",
      path: "C:\\npm\\scip-typescript.cmd",
      purpose_key: "tool-scip-typescript-purpose",
      install_key: "tool-scip-typescript-install",
    },
    {
      tool: "scip-python",
      role: "indexer",
      state: "not_runnable",
      languages: ["python"],
      found: "SyntaxError: Invalid regular expression",
      required: "0.6.0",
      path: "C:\\npm\\scip-python.cmd",
      purpose_key: "tool-scip-python-purpose",
      install_key: "tool-scip-python-install",
    },
    {
      tool: "scip-dotnet",
      role: "indexer",
      state: "missing",
      languages: ["csharp"],
      found: null,
      required: null,
      path: null,
      purpose_key: "tool-scip-dotnet-purpose",
      install_key: "tool-scip-dotnet-install",
    },
  ],
};

useServerSession();

beforeEach(() => setLanguage("en"));

describe("the indexers of this computer", () => {
  it("shows the box with a running check before the first answer", async () => {
    let finish: () => void = () => undefined;
    const gate = new Promise<void>((resolve) => (finish = resolve));
    fetchMock.mockImplementation(() => gate.then(() => answer(LISTING)));
    render(() => <IndexersPanel />);
    const panel = await screen.findByRole("region", { name: /Indexers for exact usages/ });
    expect(panel).toHaveTextContent("Tool");
    expect(within(panel).getByRole("status")).toHaveTextContent("Checking");
    finish();
    await screen.findByText("scip-python");
    expect(within(panel).queryByRole("status")).toBeNull();
  });

  it("keeps the rows and shows the spinner while it checks again", async () => {
    let finish: () => void = () => undefined;
    serve({ "tools.indexers": () => answer(LISTING) });
    render(() => <IndexersPanel />);
    const panel = await screen.findByRole("region", { name: /Indexers for exact usages/ });
    await screen.findByText("scip-python");
    const gate = new Promise<void>((resolve) => (finish = resolve));
    fetchMock.mockImplementation(() => gate.then(() => answer(LISTING)));
    fireEvent.click(await within(panel).findByRole("button", { name: "Check again" }));
    await waitFor(() => expect(within(panel).getByRole("status")).toHaveTextContent("Checking"));
    expect(panel).toHaveTextContent("scip-python");
    finish();
    await waitFor(() => expect(within(panel).queryByRole("status")).toBeNull());
  });

  it("shows state, version, path and the error line of an indexer that does not start", async () => {
    serve({ "tools.indexers": () => answer(LISTING) });
    render(() => <IndexersPanel />);
    const panel = await screen.findByRole("region", { name: /Indexers for exact usages/ });
    await screen.findByText("scip-python");
    expect(panel).toHaveTextContent("found, but it does not start");
    expect(panel).toHaveTextContent("SyntaxError: Invalid regular expression");
    expect(panel).toHaveTextContent("C:\\npm\\scip-typescript.cmd");
    expect(panel).toHaveTextContent("0.6.2");
    expect(panel).toHaveTextContent("missing");
    expect(screen.getAllByRole("button", { name: "Copy" })).not.toHaveLength(0);
  });

  it("copies the install command", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    serve({ "tools.indexers": () => answer(LISTING) });
    render(() => <IndexersPanel />);
    await screen.findByText("scip-dotnet");
    const buttons = screen.getAllByRole("button", { name: "Copy" });
    fireEvent.click(buttons[buttons.length - 1] as HTMLElement);
    await waitFor(() =>
      expect(writeText).toHaveBeenCalledWith("dotnet tool install --global scip-dotnet"),
    );
  });

  it("says the same in German", async () => {
    setLanguage("de");
    serve({ "tools.indexers": () => answer(LISTING) });
    render(() => <IndexersPanel />);
    await screen.findByText("scip-python");
    expect(screen.getByText("gefunden, startet aber nicht")).toBeInTheDocument();
    expect(await screen.findByRole("button", { name: "Erneut prüfen" })).toBeInTheDocument();
  });

  it("tells that the check got no answer", async () => {
    serve({ "tools.indexers": () => answer({}, 500) });
    render(() => <IndexersPanel />);
    expect(await screen.findByRole("alert")).toHaveTextContent("could not be checked");
  });

  it("shows the code of a refused check with the button to copy the details", async () => {
    serve({ "tools.indexers": () => answer({ code: "API-401" }, 401) });
    render(() => <IndexersPanel />);
    // The failure of the test before may still be shown until this answer arrives.
    await waitFor(() => expect(screen.getByRole("alert").querySelector("code")).not.toBeNull());
    const alert = screen.getByRole("alert");
    expect(alert.querySelector("code")?.textContent).toBe("API-401");
    expect(within(alert).getByRole("button", { name: "Copy details" })).toBeInTheDocument();
  });
});
