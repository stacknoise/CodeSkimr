import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { AgentWriteSetting } from "./AgentWriteSetting";

useServerSession();

const VALUES = ["off", "strengthen", "full"];

describe("AgentWriteSetting", () => {
  it("shows the setting, and a warning only for everything", async () => {
    serve({
      "architecture.settings_get": () => answer({ agent_write: "off", values: VALUES }),
      "architecture.settings_set": () => answer({ agent_write: "full", values: VALUES }),
    });
    render(() => <AgentWriteSetting project={1} />);
    const choice = (await screen.findByRole("combobox")) as HTMLSelectElement;
    expect(choice.value).toBe("off");
    expect(screen.queryByRole("status")).toBeNull();
    fireEvent.change(choice, { target: { value: "full" } });
    expect(await screen.findByRole("status")).toBeTruthy();
    expect(bodyOf("architecture.settings_set")).toEqual({ project: 1, agent_write: "full" });
  });

  it("says so when the setting cannot be read", async () => {
    serve({ "architecture.settings_get": () => answer({ code: "PRJ-201" }, 404) });
    render(() => <AgentWriteSetting project={1} />);
    expect(await screen.findByRole("alert")).toBeTruthy();
  });
});
