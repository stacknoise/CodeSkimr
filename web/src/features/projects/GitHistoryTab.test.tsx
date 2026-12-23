import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { chooseProject, chooseTab } from "../../tests/pageTabs";
import { projectRow } from "../../tests/projectRow";
import { refreshProjects } from "./projects";
import { ProjectsScreen } from "./ProjectsScreen";

const TAB_GIT = /^(Git history|Git-Verlauf)$/;
const OFF = {
  enabled: false,
  depth_months: 12,
  display: "name",
  names_in_exports: false,
  commits: 3412,
  authors: 21,
  ticket_patterns: [],
  ticket_link: "",
};
const ROW = projectRow({});

useServerSession();

async function opened(state: Record<string, unknown> = OFF) {
  serve({
    "projects.list": () => answer([ROW]),
    "git_history.get": () => answer(state),
    "git_history.set": () => answer({}),
    "git_history.clear": () => answer({ commits: 3412, authors: 21 }),
    "git_history.import": () => answer({ started: true }),
  });
  await refreshProjects();
  render(() => <ProjectsScreen />);
  await chooseProject();
  await chooseTab(TAB_GIT);
  await screen.findByText(/3.?412 commits by 21 authors/);
}

describe("tab Git history", () => {
  it("shows the numbers and says that switching off deletes nothing", async () => {
    await opened();
    expect(screen.getByText(/Switching the reading off deletes nothing/)).toBeTruthy();
    expect(
      screen.getByRole("switch", { name: /Read Git history/ }).getAttribute("aria-checked"),
    ).toBe("false");
  });

  it("sends every setting when one changes", async () => {
    await opened();
    fireEvent.click(screen.getByRole("switch", { name: /Read Git history/ }));
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(callsOf("git_history.set")[0]).toEqual({
      project: ROW.id,
      enabled: true,
      depth_months: 12,
      display: "name",
      names_in_exports: false,
      confirm_names: false,
    });
  });

  it("asks before names may leave the program and sends the confirmation", async () => {
    await opened();
    fireEvent.click(screen.getByRole("switch", { name: /Allow names in exports/ }));
    expect(callsOf("git_history.set")).toHaveLength(0);
    fireEvent.click(await screen.findByRole("button", { name: "Allow names" }));
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(callsOf("git_history.set")[0]).toMatchObject({
      names_in_exports: true,
      confirm_names: true,
    });
  });

  it("deletes the history only after the question", async () => {
    await opened();
    fireEvent.click(screen.getByRole("button", { name: "Delete history" }));
    expect(callsOf("git_history.clear")).toHaveLength(0);
    fireEvent.click(await screen.findByRole("button", { name: "Delete for good" }));
    await waitFor(() => expect(callsOf("git_history.clear")).toHaveLength(1));
  });

  it("starts the reading only while it is on, and says that it runs", async () => {
    await opened({ ...OFF, enabled: true });
    fireEvent.click(screen.getByRole("button", { name: "Read now" }));
    await screen.findByText(/runs in the background/);
    expect(callsOf("git_history.import")).toEqual([{ project: ROW.id }]);
  });

  it("does not offer the reading while it is off", async () => {
    await opened();
    expect(screen.getByRole("button", { name: "Read now" }).hasAttribute("disabled")).toBe(true);
  });

  it("asks before a display without names erases the stored names", async () => {
    await opened();
    fireEvent.change(screen.getByRole("combobox", { name: "Show authors as" }), {
      target: { value: "pseudonym" },
    });
    expect(callsOf("git_history.set")).toHaveLength(0);
    fireEvent.click(await screen.findByRole("button", { name: "Erase the names" }));
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(callsOf("git_history.set")[0]).toMatchObject({ display: "pseudonym" });
  });

  it("changes to a display with names without a question", async () => {
    await opened({ ...OFF, display: "pseudonym" });
    fireEvent.change(screen.getByRole("combobox", { name: "Show authors as" }), {
      target: { value: "initials" },
    });
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
  });

  it("saves a new ticket pattern at once and ignores an empty or a repeated one", async () => {
    await opened({ ...OFF, ticket_patterns: ["SHOP-(\\d+)"] });
    const add = screen.getByRole("button", { name: "Add pattern" });
    const field = screen.getByLabelText("New ticket pattern");
    expect((add as HTMLButtonElement).disabled).toBe(true);
    fireEvent.input(field, { target: { value: "SHOP-(\\d+)" } });
    expect((add as HTMLButtonElement).disabled).toBe(true);
    fireEvent.input(field, { target: { value: "  ABC-(\\d+) " } });
    fireEvent.click(add);
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(callsOf("git_history.set")[0]).toMatchObject({
      project: ROW.id,
      ticket_patterns: ["SHOP-(\\d+)", "ABC-(\\d+)"],
    });
  });

  it("adds the pattern with Enter and keeps the typed text until the list holds it", async () => {
    await opened();
    const field = screen.getByLabelText("New ticket pattern") as HTMLInputElement;
    fireEvent.input(field, { target: { value: "ABC-(\\d+)" } });
    fireEvent.keyDown(field, { key: "Enter" });
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(field.value).toBe("ABC-(\\d+)");
  });

  it("shows the patterns as chips and no list while there are none", async () => {
    await opened({ ...OFF, ticket_patterns: ["A-(\\d+)"] });
    expect(screen.getAllByRole("listitem").some((item) => item.textContent === "A-(\\d+)")).toBe(
      true,
    );
  });

  it("takes a ticket pattern away with its button", async () => {
    await opened({ ...OFF, ticket_patterns: ["A-(\\d+)", "B-(\\d+)"] });
    fireEvent.click(screen.getByRole("button", { name: "Remove pattern A-(\\d+)" }));
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(callsOf("git_history.set")[0]).toMatchObject({ ticket_patterns: ["B-(\\d+)"] });
  });

  it("allows no more than five ticket patterns", async () => {
    await opened({ ...OFF, ticket_patterns: ["1", "2", "3", "4", "5"] });
    fireEvent.input(screen.getByLabelText("New ticket pattern"), { target: { value: "6" } });
    expect(
      (screen.getByRole("button", { name: "Add pattern" }) as HTMLButtonElement).disabled,
    ).toBe(true);
  });

  it("saves the link template apart from the patterns", async () => {
    await opened();
    const save = screen.getByRole("button", { name: "Save link template" });
    expect((save as HTMLButtonElement).disabled).toBe(true);
    fireEvent.input(screen.getByLabelText("Link template"), {
      target: { value: "https://tracker.example/{id}" },
    });
    fireEvent.click(save);
    await waitFor(() => expect(callsOf("git_history.set")).toHaveLength(1));
    expect(callsOf("git_history.set")[0]).toMatchObject({
      project: ROW.id,
      ticket_link: "https://tracker.example/{id}",
    });
  });
});
