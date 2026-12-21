import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { CredentialCard } from "./CredentialCard";
import type { ProjectRow } from "./types";

useServerSession();

const LOGINS = [
  { id: "work-github", stored: true },
  { id: "private-gitlab", stored: true },
];

function gitRow(credential: string | null): ProjectRow {
  return projectRow({ kind: "git", credential });
}

function serveLogins(): void {
  serve({
    "credentials.list": () => answer(LOGINS),
    "projects.set_credential": () => answer({ project: 4, credential: "work-github" }),
    "projects.list": () => answer([]),
    "projects.groups": () => answer([]),
  });
}

describe("the card with the login of a Git project", () => {
  it("says that no login is set and offers the button", () => {
    serveLogins();
    render(() => <CredentialCard row={gitRow(null)} />);
    expect(screen.getByText(/No login/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Choose login" })).toBeEnabled();
  });

  it("names the login that the project uses", () => {
    serveLogins();
    render(() => <CredentialCard row={gitRow("work-github")} />);
    expect(screen.getByText("Logs in with work-github.")).toBeInTheDocument();
  });

  it("is not shown for a folder project or for a row of an export", () => {
    serveLogins();
    render(() => <CredentialCard row={projectRow()} />);
    render(() => <CredentialCard row={projectRow({ kind: "git" })} />);
    expect(screen.queryByRole("region")).toBeNull();
  });

  it("sends the chosen stored login from the dialog and closes it", async () => {
    serveLogins();
    render(() => <CredentialCard row={gitRow(null)} />);
    fireEvent.click(screen.getByRole("button", { name: "Choose login" }));
    const select = await screen.findByRole("combobox", { name: "Login" });
    await waitFor(() => expect(screen.getByRole("option", { name: "work-github" })).toBeVisible());
    fireEvent.change(select, { target: { value: "work-github" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("projects.set_credential")).toEqual({ project: 4, credential: "work-github" });
  });

  it("sends an empty name to take the login away", async () => {
    serveLogins();
    render(() => <CredentialCard row={gitRow("work-github")} />);
    fireEvent.click(screen.getByRole("button", { name: "Choose login" }));
    const select = await screen.findByRole("combobox", { name: "Login" });
    fireEvent.change(select, { target: { value: "" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("projects.set_credential")).toEqual({ project: 4, credential: "" });
  });

  it("keeps the dialog open and shows the failure when the server refuses", async () => {
    serve({
      "credentials.list": () => answer(LOGINS),
      "projects.set_credential": () => answer({ code: "PRJ-101" }, 400),
      "projects.list": () => answer([]),
      "projects.groups": () => answer([]),
    });
    render(() => <CredentialCard row={gitRow(null)} />);
    fireEvent.click(screen.getByRole("button", { name: "Choose login" }));
    await screen.findByRole("combobox", { name: "Login" });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
    expect(screen.getByRole("dialog")).toBeInTheDocument();
    expect(fetchMock).toHaveBeenCalled();
  });

  it("closes without sending anything on Cancel", async () => {
    serveLogins();
    render(() => <CredentialCard row={gitRow(null)} />);
    fireEvent.click(screen.getByRole("button", { name: "Choose login" }));
    await screen.findByRole("dialog");
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(
      fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.set_credential")),
    ).toBe(false);
  });

  it("cannot save while a scan of the project runs", async () => {
    serveLogins();
    render(() => <CredentialCard row={{ ...gitRow(null), running: true }} />);
    fireEvent.click(screen.getByRole("button", { name: "Choose login" }));
    await screen.findByRole("dialog");
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
  });
});
