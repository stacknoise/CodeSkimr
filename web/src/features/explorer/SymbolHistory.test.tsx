import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { PROJECT_TAB } from "../projects/consts";
import { projectTab, selectedProject } from "../projects/page";
import { SymbolHistory } from "./SymbolHistory";
import { GIT_HISTORY_LATEST, GIT_HISTORY_READ_LIMIT } from "./consts";

const PLACE = { project: 1, path: "src/orders.rs", firstLine: 10, lastLine: 20 };
const NOW_SECONDS = Math.floor(Date.now() / 1000);
const DAY = 86_400;
const AGE_DAYS = 400;
const STAND_LENGTH = 40;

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
  render(() => <SymbolHistory place={PLACE} name="shop::Cart::add" />);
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
    expect(screen.getByText("Commits")).toBeTruthy();
    expect(screen.getByText("2")).toBeTruthy();
    expect(screen.getByText(/an approximation/)).toBeTruthy();
    expect(bodyOf("git_history.file")).toEqual({
      project: 1,
      path: "src/orders.rs",
      first_line: 10,
      last_line: 20,
      limit: GIT_HISTORY_READ_LIMIT,
    });
  });

  it("shows since which month the lines have been in the project, from the oldest commit read", async () => {
    served({
      enabled: true,
      approximate: true,
      commits: [commit(1, "Newest"), commit(AGE_DAYS, "Oldest")],
    });
    await screen.findByText("Age in the project");
    const oldest = new Date((NOW_SECONDS - AGE_DAYS * DAY) * 1000).toISOString().slice(0, 7);
    expect(screen.getByText(`since ${oldest}`)).toBeTruthy();
  });

  it("says 'or earlier' while older commits than the ones read may exist", async () => {
    const many = Array.from({ length: GIT_HISTORY_READ_LIMIT }, (_, at) =>
      commit(at + 1, `c${at + 1}`),
    );
    served({ enabled: true, approximate: true, commits: many });
    await screen.findByText(/or earlier/);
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
    await screen.findByText("more than 500");
    expect(screen.getAllByRole("listitem")).toHaveLength(GIT_HISTORY_LATEST);
  });

  it("says that no commit changed the lines", async () => {
    served({ enabled: true, approximate: true, commits: [] });
    await screen.findByText(/No commit in the history read changed these lines/);
  });

  it("says that the history is off, and shows no list", async () => {
    served({ enabled: false, approximate: false, commits: [] });
    await screen.findByText(/Git history is off/);
    expect(screen.queryByRole("listitem")).toBeNull();
  });

  it("leads from the hint to the tab Git history of the project", async () => {
    served({ enabled: false, approximate: false, commits: [] });
    fireEvent.click(await screen.findByRole("button", { name: "Open settings" }));
    expect(selectedProject()).toBe(PLACE.project);
    expect(projectTab()).toBe(PROJECT_TAB.git);
  });

  it("shows the author as the project gives it, and none for a project without authors", async () => {
    const without = { ...commit(2, "Without author"), author: null };
    served({
      enabled: true,
      approximate: true,
      commits: [commit(1, "With author"), without],
    });
    await screen.findByText("With author");
    const rows = screen.getAllByRole("listitem");
    expect(rows[0]?.textContent).toContain("P-1a2b3c4d");
    expect(rows[1]?.textContent).not.toContain("P-");
  });

  it("never shows the history of the symbol before under the symbol now shown", async () => {
    const [place, setPlace] = createSignal(PLACE);
    serve({
      "git_history.file": () =>
        answer({ enabled: true, approximate: true, commits: [commit(1, "Old symbol")] }),
    });
    render(() => <SymbolHistory place={place()} name="shop::Cart::add" />);
    await screen.findByText("Old symbol");
    serve({
      "git_history.file": () =>
        answer({ enabled: true, approximate: true, commits: [commit(2, "New symbol")] }),
    });
    setPlace({ ...PLACE, firstLine: 30, lastLine: 40 });
    expect(screen.queryByText("Old symbol")).toBeNull();
    await screen.findByText("New symbol");
  });

  it("shows nothing if the read fails", async () => {
    serve({ "git_history.file": () => answer({ code: "PRJ-117" }, 400) });
    render(() => <SymbolHistory place={PLACE} name="shop::Cart::add" />);
    await waitFor(() => expect(bodyOf("git_history.file")).toBeTruthy());
    expect(screen.queryByText("Git history")).toBeNull();
  });

  describe("main author", () => {
    const COMMITS = {
      enabled: true,
      approximate: true,
      commits: [commit(1, "Cancel keeps the reason")],
    };

    function withBlame(blame: Record<string, unknown>) {
      serve({
        "git_history.file": () => answer(COMMITS),
        "git_history.blame": () => answer(blame),
      });
      render(() => <SymbolHistory place={PLACE} name="shop::Cart::add" />);
    }

    it("names the person who wrote most of the lines with the share", async () => {
      withBlame({
        enabled: true,
        state: "ready",
        lines: 40,
        file: { author: "Ada", share: 80 },
        symbols: [{ id: 1, author: "Ada", share: 62 }],
      });
      await screen.findByText("Ada (62 %)");
      expect(screen.getByText("Main author")).toBeTruthy();
      expect(bodyOf("git_history.blame")).toEqual({
        project: 1,
        path: "src/orders.rs",
        symbols: [{ id: 1, first_line: 10, last_line: 20 }],
      });
    });

    it("names the commit the blame stands at, short", async () => {
      withBlame({
        enabled: true,
        state: "ready",
        lines: 40,
        stand: "4f1c9a2".padEnd(STAND_LENGTH, "0"),
        file: { author: "Ada", share: 80 },
        symbols: [{ id: 1, author: "Ada", share: 62 }],
      });
      await screen.findByText("Commit of the stand");
      expect(screen.getByText("4f1c9a2")).toBeTruthy();
    });

    it("says why there is no author instead of a guess", async () => {
      withBlame({ enabled: true, state: "too_slow", lines: 0, file: null, symbols: [] });
      await screen.findByText("Not computed: it took too long");
    });

    it("says so when no person counts for the lines", async () => {
      withBlame({
        enabled: true,
        state: "ready",
        lines: 3,
        file: { author: null, share: 0 },
        symbols: [{ id: 1, author: null, share: 0 }],
      });
      await screen.findByText(/No person counts/);
    });

    it("does not claim that nobody counts when the project shows no authors", async () => {
      const hidden = { author: null, share: 70 };
      withBlame({
        enabled: true,
        state: "ready",
        lines: 3,
        file: hidden,
        symbols: [{ id: 1, ...hidden }],
      });
      await screen.findByText("The project shows no authors");
    });

    it("leaves the line out when a ready answer lacks the symbol", async () => {
      withBlame({ enabled: true, state: "ready", lines: 3, file: null, symbols: [] });
      await screen.findByText("Cancel keeps the reason");
      expect(screen.queryByText("Main author")).toBeNull();
    });

    it("shows the commits without the line when the blame fails", async () => {
      serve({ "git_history.file": () => answer(COMMITS) });
      render(() => <SymbolHistory place={PLACE} name="shop::Cart::add" />);
      await screen.findByText("Cancel keeps the reason");
      expect(screen.queryByText("Main author")).toBeNull();
    });
  });
});
