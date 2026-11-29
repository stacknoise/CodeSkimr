import { render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { projectBusy, whileScanning } from "./busy";
import { refreshProjects } from "./projects";
import { RenameButton } from "./RenameForm";

useServerSession();

async function listed(running: boolean, running_in: string | null) {
  serve({ "projects.list": () => answer([projectRow({ id: 4, running, running_in })]) });
  await refreshProjects();
}

describe("a function that is off while a scan runs", () => {
  it("is off with the reason as its tooltip while a scan of another program runs", async () => {
    await listed(true, "terminal");
    expect(projectBusy(4)).toBe(true);
    render(() => <button {...whileScanning(() => 4)}>Save</button>);
    const button = screen.getByRole("button");
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", "Not possible while a scan is running.");
  });

  it("is on when no scan of the project runs", async () => {
    await listed(false, null);
    expect(projectBusy(4)).toBe(false);
    render(() => <button {...whileScanning(() => 4)}>Save</button>);
    const button = screen.getByRole("button");
    expect(button).toBeEnabled();
    expect(button).not.toHaveAttribute("title");
  });

  it("follows the scan: off when it starts, on again when it has ended", async () => {
    await listed(false, null);
    render(() => <button {...whileScanning(() => 4)}>Save</button>);
    const button = screen.getByRole("button");
    expect(button).toBeEnabled();
    await listed(true, "watch");
    expect(button).toBeDisabled();
    await listed(false, null);
    expect(button).toBeEnabled();
    expect(button).not.toHaveAttribute("title");
  });

  it("greys out the rename button of the project with the reason", async () => {
    await listed(true, "terminal");
    render(() => <RenameButton id={4} name="shop" />);
    const button = screen.getByRole("button");
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", "Not possible while a scan is running.");
  });

  it("is on when no project is open", () => {
    expect(projectBusy(null)).toBe(false);
  });
});
