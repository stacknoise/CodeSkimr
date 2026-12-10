import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { INSTRUCTIONS_ROUTE } from "../../app/consts";
import { currentPath, navigate } from "../../app/router";
import { setLanguage } from "../../shared/i18n/i18n";
import { closeProject, openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import { loadAgentWrite, resetAgentWrite } from "../instructions/store";
import { InstructionsChip } from "./InstructionsChip";

useServerSession();

async function shown(value: string) {
  serve({
    "instructions.settings_get": () =>
      answer({ schema: 1, agent_write: value, values: ["off", "proposal", "direct"] }),
  });
  await loadAgentWrite(7);
  return render(() => <InstructionsChip />);
}

describe("InstructionsChip", () => {
  beforeEach(() => {
    setLanguage("en");
    resetAgentWrite();
    openProject(7);
    navigate("/");
  });

  it("warns while agents write directly and opens the instructions", async () => {
    await shown("direct");
    const chip = screen.getByRole("button", { name: /Agents write directly/ });
    expect(chip).toHaveAttribute("title", expect.stringContaining("without your review"));
    fireEvent.click(chip);
    expect(currentPath()).toBe(INSTRUCTIONS_ROUTE.path);
  });

  it("stays away for proposals and for no open project", async () => {
    await shown("proposal");
    expect(screen.queryByRole("button")).toBeNull();
    closeProject(7);
    await shown("direct");
    expect(screen.queryByRole("button")).toBeNull();
  });
});
