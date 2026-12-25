import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { closeProject, openProject } from "../../shared/project/active";
import { chooseTicket } from "./tickets";
import { TicketSymbolsSection } from "./TicketSymbols";

const PROJECT = 3;
const TICKET = "SHOP-1";
const COMMAND = "git_history.ticket_symbols";
const NOTE = "Lines that moved since can be matched wrongly";

useServerSession();

beforeEach(() => {
  chooseTicket(TICKET);
  closeProject(PROJECT);
  openProject(PROJECT);
});

function shown(body: Record<string, unknown>) {
  serve({ [COMMAND]: () => answer({ enabled: true, ...body }) });
  render(() => <TicketSymbolsSection ticket={TICKET} />);
}

describe("the symbols of a ticket", () => {
  it("says that the commits are in no symbol, and that the match is an approximation", async () => {
    shown({ scanned: true, more: false, symbols: [] });
    await screen.findByText(/in no symbol of the newest scan/);
    expect(screen.getByText(new RegExp(NOTE))).toBeTruthy();
  });

  it("says that there is no scan yet to take symbols from", async () => {
    shown({ scanned: false, more: false, symbols: [] });
    await screen.findByText(/no scan yet/);
  });

  it("says that more symbols exist than are listed", async () => {
    const symbol = { path: "a.rs", name: "a::f", kind: "function", first_line: 1, last_line: 2 };
    shown({ scanned: true, more: true, symbols: [{ ...symbol, commits: 1 }] });
    await screen.findByText("a::f");
    expect(screen.getByText(/more symbols that are not listed/)).toBeTruthy();
    expect(screen.getByText("1 commit")).toBeTruthy();
  });

  it("says that the symbols could not be read", async () => {
    serve({ [COMMAND]: () => answer({ code: "PRJ-118" }, 400) });
    render(() => <TicketSymbolsSection ticket={TICKET} />);
    await screen.findByText(/could not be read/);
  });

  it("shows the tickets and the commits with a ticket of the symbol that is chosen", async () => {
    const symbol = { path: "a.rs", name: "a::f", kind: "function", first_line: 4, last_line: 9 };
    const commit = (hash: string, subject: string, tickets: string[]) => ({
      commit: hash.repeat(40),
      committed: Math.floor(Date.now() / 1000),
      subject,
      author: null,
      tickets,
    });
    serve({
      [COMMAND]: () =>
        answer({ enabled: true, scanned: true, more: false, symbols: [{ ...symbol, commits: 2 }] }),
      "git_history.file": () =>
        answer({
          enabled: true,
          approximate: true,
          commits: [
            commit("a", "fix SHOP-1 <b>cart</b>", ["SHOP-1"]),
            commit("b", "no number here", []),
            commit("c", "feat #7 and SHOP-1", ["#7", "SHOP-1"]),
          ],
        }),
    });
    render(() => <TicketSymbolsSection ticket={TICKET} />);
    fireEvent.click(await screen.findByRole("button", { name: "a::f" }));
    expect(await screen.findByText("Commits with a ticket")).toBeTruthy();
    expect(bodyOf("git_history.file")).toMatchObject({
      path: "a.rs",
      first_line: 4,
      last_line: 9,
    });
    expect(screen.getByText("fix SHOP-1 <b>cart</b>")).toBeTruthy();
    expect(screen.queryByText("no number here")).toBeNull();
    expect(screen.getByRole("button", { name: "#7" })).toBeTruthy();
  });

  it("says so when no commit of the symbol names a ticket", async () => {
    const symbol = { path: "a.rs", name: "a::f", kind: "function", first_line: 4, last_line: 9 };
    serve({
      [COMMAND]: () =>
        answer({ enabled: true, scanned: true, more: false, symbols: [{ ...symbol, commits: 1 }] }),
      "git_history.file": () => answer({ enabled: true, approximate: true, commits: [] }),
    });
    render(() => <TicketSymbolsSection ticket={TICKET} />);
    fireEvent.click(await screen.findByRole("button", { name: "a::f" }));
    expect(await screen.findByText(/names a ticket/)).toBeTruthy();
  });
});
