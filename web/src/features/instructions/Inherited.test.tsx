import { render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import { InstructionsScreen } from "./InstructionsScreen";
import { resetScreen } from "./testSetup";

useServerSession();

const FROM = {
  project: 3,
  name: "Shop",
  texts: [
    {
      id: 1,
      title: "Tests first",
      text: "Write the **test** first.",
      approved_by: "Anton",
      updated: 1,
    },
  ],
};

function serveWith(inherited: Record<string, unknown>) {
  serve({
    "instructions.list": () => answer({ schema: 1, instructions: [] }),
    "instructions.settings_get": () =>
      answer({ schema: 1, agent_write: "proposal", values: ["off", "proposal", "direct"] }),
    "instructions.inherited": () => answer({ schema: 1, ...inherited }),
  });
}

beforeEach(() => {
  resetScreen();
  openProject(7);
});

describe("inherited instructions", () => {
  it("shows the texts of the main project read-only on a sub project", async () => {
    serveWith({ main: false, inherited: FROM });
    render(() => <InstructionsScreen />);
    expect(await screen.findByText("Inherited from Shop")).toBeTruthy();
    expect(screen.getByText("Tests first")).toBeTruthy();
    expect(screen.getByText("approved by Anton")).toBeTruthy();
    expect(screen.getByText("test").tagName).toBe("STRONG");
  });

  it("leaves the block out when the read fails", async () => {
    serve({
      "instructions.list": () => answer({ schema: 1, instructions: [] }),
      "instructions.settings_get": () =>
        answer({ schema: 1, agent_write: "proposal", values: ["off", "proposal", "direct"] }),
    });
    render(() => <InstructionsScreen />);
    await waitFor(() => expect(screen.queryByText(/Inherited from/)).toBeNull());
  });

  it("tells a main project that its texts reach all sub projects", async () => {
    serveWith({ main: true });
    render(() => <InstructionsScreen />);
    await waitFor(() => expect(screen.getByRole("note")).toBeTruthy());
    expect(screen.queryByText(/Inherited from/)).toBeNull();
  });
});
