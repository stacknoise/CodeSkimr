import { fireEvent, render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { currentPath, navigate } from "../../app/router";
import { COMMITS_ROUTE } from "../../app/consts";
import { AllCommitsScreen } from "./AllCommitsScreen";
import { forgetSymbol, showAllCommits } from "./allCommits";
import { SymbolHistory } from "./SymbolHistory";

const PLACE = { project: 1, path: "src/orders.rs", firstLine: 10, lastLine: 20 };
const NAME = "shop::Orders::cancel";
const NOW_SECONDS = Math.floor(Date.now() / 1000);

useServerSession();
afterEach(forgetSymbol);

function commit(letter: string, subject: string, tickets: string[]) {
  return {
    commit: letter.repeat(40),
    committed: NOW_SECONDS,
    subject,
    author: null,
    tickets,
  };
}

describe("all commits of a symbol", () => {
  it("says that no symbol is chosen", () => {
    render(() => <AllCommitsScreen />);
    expect(screen.getByText(/No symbol is chosen/)).toBeTruthy();
  });

  it("lists every commit read for the lines of the chosen symbol, subjects as text", async () => {
    serve({
      "git_history.file": () =>
        answer({
          enabled: true,
          approximate: true,
          commits: [
            commit("a", "fix SHOP-1 <b>cancel</b>", ["SHOP-1"]),
            commit("b", "tidy", []),
            commit("c", "rename", []),
            commit("d", "split", []),
            commit("e", "guard", []),
            commit("f", "older one", []),
          ],
        }),
    });
    showAllCommits({ place: PLACE, name: NAME });
    render(() => <AllCommitsScreen />);
    expect(await screen.findByText("fix SHOP-1 <b>cancel</b>")).toBeTruthy();
    expect(screen.getByText("older one")).toBeTruthy();
    expect(screen.getByText("SHOP-1")).toBeTruthy();
    expect(bodyOf("git_history.file")).toMatchObject({
      path: "src/orders.rs",
      first_line: 10,
      last_line: 20,
    });
    expect(screen.getByText(/shop::Orders::cancel \(src\/orders.rs:10-20\)/)).toBeTruthy();
  });

  it("says so when no commit changed the lines", async () => {
    serve({
      "git_history.file": () => answer({ enabled: true, approximate: true, commits: [] }),
    });
    showAllCommits({ place: PLACE, name: NAME });
    render(() => <AllCommitsScreen />);
    expect(await screen.findByText(/No commit in the history read/)).toBeTruthy();
  });

  it("says that the commits could not be read", async () => {
    serve({ "git_history.file": () => answer({ code: "PRJ-117" }, 400) });
    showAllCommits({ place: PLACE, name: NAME });
    render(() => <AllCommitsScreen />);
    expect(await screen.findByText(/could not be read/)).toBeTruthy();
  });

  it("is reached from the button of the panel", async () => {
    navigate("/");
    serve({
      "git_history.file": () =>
        answer({ enabled: true, approximate: true, commits: [commit("a", "one", [])] }),
    });
    render(() => <SymbolHistory place={PLACE} name={NAME} />);
    fireEvent.click(await screen.findByRole("button", { name: "All commits" }));
    expect(currentPath()).toBe(COMMITS_ROUTE.path);
  });
});
