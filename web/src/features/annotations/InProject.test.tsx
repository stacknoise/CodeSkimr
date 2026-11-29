import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { openProject } from "../../shared/project/active";
import { refreshProjects } from "../projects/projects";
import { Adder } from "./Adder";
import { InProject } from "./InProject";

useServerSession();

async function listed(running: boolean, other = false) {
  serve({
    "projects.list": () =>
      answer([projectRow({ id: 4, running }), projectRow({ id: 5, running: other })]),
  });
  await refreshProjects();
}

function adder(project: number) {
  render(() => (
    <InProject project={project}>
      <Adder adding={false} label="Add note" onAdd={() => undefined}>
        form
      </Adder>
    </InProject>
  ));
  return screen.getByRole("button", { name: "Add note" });
}

describe("the buttons of a card that writes to its project", () => {
  it("follow the project of the card, not the one that is open", async () => {
    openProject(5);
    await listed(true);
    const button = adder(4);
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", "Not possible while a scan is running.");
  });

  it("stay on while only another project is scanned", async () => {
    openProject(4);
    await listed(true);
    expect(adder(5)).toBeEnabled();
  });
});
