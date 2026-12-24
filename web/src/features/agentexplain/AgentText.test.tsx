import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { AgentText } from "./AgentText";

useServerSession();

const TEXT = {
  text: "Adds two <b>numbers</b>.",
  change_note: "New helper.",
  client_name: "Demo Agent",
  revision: "abc123",
  written: "2026-12-24",
  state: "current",
};

describe("AgentText", () => {
  it("shows the text with its origin as plain text", async () => {
    serve({ "explain_agents.get": () => answer({ explanation: TEXT }) });
    render(() => <AgentText project={1} symbol={7} />);
    expect(await screen.findByText("Adds two <b>numbers</b>.")).toBeTruthy();
    expect(screen.getByText(/Demo Agent/)).toBeTruthy();
    expect(screen.getByText(/abc123/)).toBeTruthy();
    expect(screen.queryByRole("status")).toBeNull();
    expect(bodyOf("explain_agents.get")).toEqual({ project: 1, symbol: 7 });
  });

  it("says when the text is outdated", async () => {
    serve({
      "explain_agents.get": () => answer({ explanation: { ...TEXT, state: "outdated" } }),
    });
    render(() => <AgentText project={1} symbol={7} />);
    expect(await screen.findByRole("status")).toBeTruthy();
  });

  it("shows nothing for a symbol without a text", async () => {
    serve({ "explain_agents.get": () => answer({ explanation: null }) });
    const { container } = render(() => <AgentText project={1} symbol={7} />);
    await Promise.resolve();
    expect(container.textContent).toBe("");
  });

  it("deletes only after the second click", async () => {
    let kept = true;
    serve({
      "explain_agents.get": () => answer({ explanation: kept ? TEXT : null }),
      "explain_agents.delete": () => {
        kept = false;
        return answer({ deleted: true });
      },
    });
    render(() => <AgentText project={1} symbol={7} />);
    fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
    expect(screen.queryByText("Adds two <b>numbers</b>.")).toBeTruthy();
    fireEvent.click(await screen.findByRole("button", { name: "Delete for good" }));
    await waitFor(() => expect(screen.queryByText("Adds two <b>numbers</b>.")).toBeNull());
    expect(bodyOf("explain_agents.delete")).toEqual({ project: 1, symbol: 7 });
  });
});
