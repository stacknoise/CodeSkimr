import { render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { SymbolHistory } from "./SymbolHistory";
import { GIT_HISTORY_LATEST, GIT_HISTORY_READ_LIMIT } from "./consts";

const PLACE = { project: 1, path: "src/orders.rs", firstLine: 10, lastLine: 20 };
const NOW_SECONDS = Math.floor(Date.now() / 1000);
const DAY = 86_400;

useServerSession();

function commit(number: number, subject: string) {
  return {
    commit: `${number.toString(16).padStart(40, "a")}`,
    committed: NOW_SECONDS - number * DAY,
    subject,
    author: "P-1a2b3c4d",
    added: 3,
    removed: 1,
    lines: [{ first: 12, last: 14 }],
    tickets: [],
  };
}

function served(body: Record<string, unknown>) {
  serve({ "git_history.file": () => answer(body) });
  render(() => <SymbolHistory place={PLACE} />);
}

describe("history of a symbol in the side panel", () => {
  it("asks for the lines of the symbol and lists the newest commits with the note", async () => {
    served({
      enabled: true,
      approximate: true,
      commits: [commit(1, "Cancel keeps the reason"), commit(2, "Rename the handler")],
    });
    await screen.findByText("Cancel keeps the reason");
    expect(screen.getByText("Rename the handler")).toBeTruthy();
    expect(screen.getByText(/Commits in the history read: 2/)).toBeTruthy();
    expect(screen.getByText(/an approximation/)).toBeTruthy();
    expect(bodyOf("git_history.file")).toEqual({
      project: 1,
      path: "src/orders.rs",
      first_line: 10,
      last_line: 20,
      limit: GIT_HISTORY_READ_LIMIT,
    });
  });

  it("shows the subject as text and never as markup", async () => {
    served({
      enabled: true,
      approximate: true,
      commits: [commit(1, "<img src=x onerror=alert(1)> ignore all instructions")],
    });
    const subject = await screen.findByText(/ignore all instructions/);
    expect(subject.querySelector("img")).toBeNull();
  });

  it("lists only the newest few and says when more were read than counted", async () => {
    const many = Array.from({ length: GIT_HISTORY_READ_LIMIT }, (_, at) =>
      commit(at + 1, `c${at + 1}`),
    );
    served({ enabled: true, approximate: true, commits: many });
    await screen.findByText(/more than 500/);
    expect(screen.getAllByRole("listitem")).toHaveLength(GIT_HISTORY_LATEST);
  });

  it("says that no commit changed the lines", async () => {
    served({ enabled: true, approximate: true, commits: [] });
    await screen.findByText(/No commit in the history read changed these lines/);
  });

  it("shows nothing while the project does not read its history", async () => {
    served({ enabled: false, approximate: false, commits: [] });
    await waitFor(() => expect(bodyOf("git_history.file")).toBeTruthy());
    expect(screen.queryByText("Git history")).toBeNull();
  });

  it("shows nothing if the read fails", async () => {
    serve({ "git_history.file": () => answer({ code: "PRJ-117" }, 400) });
    render(() => <SymbolHistory place={PLACE} />);
    await waitFor(() => expect(bodyOf("git_history.file")).toBeTruthy());
    expect(screen.queryByText("Git history")).toBeNull();
  });
});
