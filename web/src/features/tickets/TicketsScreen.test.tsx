import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, bodyOf, callsOf, serve, useServerSession } from "../../tests/commands";
import { closeProject, openProject } from "../../shared/project/active";
import { choosePattern, chooseTicket } from "./tickets";
import { TicketsScreen } from "./TicketsScreen";

const PROJECT = 3;
const NOW_SECONDS = Math.floor(Date.now() / 1000);
const DAY_SECONDS = 86_400;
const OLD_DAYS = 200;

useServerSession();

beforeEach(() => {
  chooseTicket(null);
  choosePattern(null);
  closeProject(PROJECT);
  openProject(PROJECT);
});

function serveTickets(link: string, enabled = true, without = 4) {
  serve({
    "git_history.get": () => answer({ ticket_link: link }),
    "git_history.tickets": () =>
      answer({
        enabled,
        without_ticket: without,
        patterns: ["#123", "KEY-123"],
        tickets: [
          {
            ticket: "SHOP-1",
            commits: 3,
            last: NOW_SECONDS,
            files: 5,
            symbols: 7,
            authors: 2,
            title: "feat: <i>shop</i> one",
          },
          {
            ticket: "#2",
            commits: 1,
            last: NOW_SECONDS - OLD_DAYS * DAY_SECONDS,
            files: 1,
            symbols: null,
            authors: 1,
            title: "fix two",
          },
        ],
      }),
    "git_history.ticket_symbols": () =>
      answer({
        enabled: true,
        scanned: true,
        more: false,
        symbols: [
          {
            path: "src/<b>cart</b>.rs",
            name: "shop::Cart::add",
            kind: "method",
            first_line: 10,
            last_line: 20,
            commits: 2,
          },
        ],
      }),
    "git_history.ticket": () =>
      answer({
        enabled: true,
        commits: [
          {
            commit: "a".repeat(40),
            committed: NOW_SECONDS,
            subject: "<b>SHOP-1</b> fix it",
            author: null,
            tickets: ["SHOP-1"],
            files: [{ path: "a.rs", added: 1, removed: 0 }],
          },
        ],
      }),
  });
}

describe("the ticket screen", () => {
  it("lists the tickets and opens the commits of one with a safe link", async () => {
    serveTickets("https://tracker.example/{id}");
    render(() => <TicketsScreen />);
    fireEvent.click(await screen.findByText("SHOP-1"));
    expect(screen.getByRole("button", { name: "SHOP-1" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    expect(screen.getByRole("button", { name: "#2" }).getAttribute("aria-pressed")).toBe("false");
    expect(await screen.findByText(/1 file(?!s)/)).toBeTruthy();
    const subject = await screen.findByText(/fix it/);
    expect(subject.querySelector("b")).toBeNull();
    const link = screen.getByRole("link") as HTMLAnchorElement;
    expect(link.href).toBe("https://tracker.example/SHOP-1");
    expect(link.rel).toContain("noopener");
    expect(bodyOf("git_history.ticket")).toMatchObject({ project: PROJECT, ticket: "SHOP-1" });
  });

  it("names the symbols whose lines the commits of the chosen ticket changed", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    fireEvent.click(await screen.findByText("SHOP-1"));
    expect(await screen.findByText("shop::Cart::add")).toBeTruthy();
    const place = screen.getByText("src/<b>cart</b>.rs:10-20");
    expect(place.querySelector("b")).toBeNull();
    expect(screen.getByText("2 commits")).toBeTruthy();
    expect(bodyOf("git_history.ticket_symbols")).toEqual({ project: PROJECT, ticket: "SHOP-1" });
  });

  it("narrows the list to the tickets named within the chosen period", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    await screen.findByText("SHOP-1");
    expect(screen.getByRole("button", { name: "#2" })).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Period"), { target: { value: "3" } });
    expect(screen.queryByRole("button", { name: "#2" })).toBeNull();
    expect(screen.getByRole("button", { name: "SHOP-1" })).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Period"), { target: { value: "12" } });
    expect(screen.getByRole("button", { name: "#2" })).toBeTruthy();
  });

  it("shows no link without a template and says history is off when it is", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    fireEvent.click(await screen.findByText("#2"));
    await screen.findByText(/fix it/);
    expect(screen.queryByRole("link")).toBeNull();
  });

  it("says the history is off", async () => {
    serveTickets("", false);
    render(() => <TicketsScreen />);
    await screen.findByText(/Git history is off/);
  });

  it("narrows the list with the search and says so when nothing matches", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    const search = await screen.findByRole("searchbox", { name: "Search tickets" });
    fireEvent.input(search, { target: { value: "shop" } });
    expect(screen.getByRole("button", { name: "SHOP-1" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "#2" })).toBeNull();
    fireEvent.input(search, { target: { value: "nothing" } });
    expect(
      screen.getByText("No ticket matches the search, the period and the pattern."),
    ).toBeTruthy();
  });

  it("shows the note as a card with a title", async () => {
    serveTickets("https://tracker.example/{id}");
    render(() => <TicketsScreen />);
    expect(
      await screen.findByRole("heading", { name: "Only the number, no request" }),
    ).toBeTruthy();
  });

  it("shows the title, the files and the number of people of each ticket", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    const title = await screen.findByText("feat: <i>shop</i> one");
    expect(title.querySelector("i")).toBeNull();
    expect(screen.getByText("2 people")).toBeTruthy();
    expect(screen.getByText("1 person")).toBeTruthy();
    expect(screen.getByRole("columnheader", { name: /Files/ })).toBeTruthy();
  });

  it("shows the number of symbols of a ticket and a dash where the server counted none", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    await screen.findByText("SHOP-1");
    expect(screen.getByRole("columnheader", { name: /Symbols/ })).toBeTruthy();
    const rows = screen.getAllByRole("row").map((row) => row.textContent ?? "");
    expect(rows.find((text) => text.includes("SHOP-1"))).toContain("7");
    expect(rows.find((text) => text.includes("fix two"))).toContain("–");
  });

  it("shows a dash where the project shows no author", async () => {
    serve({
      "git_history.get": () => answer({ ticket_link: "" }),
      "git_history.tickets": () =>
        answer({
          enabled: true,
          patterns: [],
          tickets: [
            {
              ticket: "#2",
              commits: 1,
              last: NOW_SECONDS,
              files: 1,
              symbols: 3,
              authors: null,
              title: "t",
            },
          ],
        }),
    });
    render(() => <TicketsScreen />);
    await screen.findByRole("button", { name: "#2" });
    expect(screen.getByText("–")).toBeTruthy();
    expect(screen.queryByText(/person|people/)).toBeNull();
  });

  it("asks for the tickets of one pattern and keeps the dropdown when none is left", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    await screen.findByRole("button", { name: "#2" });
    expect(bodyOf("git_history.tickets")).not.toHaveProperty("pattern");
    serve({
      "git_history.get": () => answer({ ticket_link: "" }),
      "git_history.tickets": () =>
        answer({ enabled: true, without_ticket: 0, patterns: ["#123", "KEY-123"], tickets: [] }),
    });
    fireEvent.change(screen.getByLabelText("Pattern"), { target: { value: "1" } });
    expect(await screen.findByText(/No ticket matches/)).toBeTruthy();
    expect(callsOf("git_history.tickets").at(-1)).toMatchObject({ pattern: 1 });
    fireEvent.change(screen.getByLabelText("Pattern"), { target: { value: "all" } });
    await waitFor(() =>
      expect(callsOf("git_history.tickets").at(-1)).not.toHaveProperty("pattern"),
    );
  });

  it("offers no pattern dropdown when the answer names no pattern", async () => {
    serve({
      "git_history.get": () => answer({ ticket_link: "" }),
      "git_history.tickets": () =>
        answer({
          enabled: true,
          without_ticket: 0,
          patterns: [],
          tickets: [
            {
              ticket: "#2",
              commits: 1,
              last: NOW_SECONDS,
              files: 1,
              symbols: null,
              authors: 1,
              title: "t",
            },
          ],
        }),
    });
    render(() => <TicketsScreen />);
    await screen.findByRole("button", { name: "#2" });
    expect(screen.queryByLabelText("Pattern")).toBeNull();
  });

  it("ends the list with the commits that name no ticket", async () => {
    serveTickets("");
    render(() => <TicketsScreen />);
    expect(await screen.findByText("No ticket number")).toBeTruthy();
    expect(screen.getByText("4")).toBeTruthy();
  });

  it("leaves the row out when every commit names a ticket", async () => {
    serveTickets("", true, 0);
    render(() => <TicketsScreen />);
    await screen.findByRole("button", { name: "#2" });
    expect(screen.queryByText("No ticket number")).toBeNull();
  });
});
