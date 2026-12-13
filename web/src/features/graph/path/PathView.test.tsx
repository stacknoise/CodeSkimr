import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../../shared/project/active";
import { answer, bodyOf, serve, useServerSession } from "../../../tests/commands";
import { END } from "./consts";
import { PathView } from "./PathView";
import { clearPath, pathFrom, pathTo, pickEnd, setEnd, setPathShown, startPath } from "./path";
import { closeSearch, searchPick } from "../../search/search";
import { SHOWN } from "./consts";

const at = (id: number, name: string) => ({
  id,
  qualified_name: name,
  kind: "method",
  layer: null,
});

const ANSWER = {
  snapshot: 3,
  from: at(1, "Shop.Ctl.Run"),
  to: at(3, "Shop.Repo.Read"),
  depth: 8,
  cut: false,
  routes: [
    {
      length: 2,
      confidence: "probable",
      presumed_steps: 1,
      layers: ["Web", "Core"],
      steps: [
        {
          caller: at(1, "Shop.Ctl.Run"),
          callee: at(2, "Shop.Svc.Do"),
          path: "Ctl.cs",
          line: 4,
          kind: "call",
          confidence: "certain",
          verified: false,
          alternatives: [],
        },
        {
          caller: at(2, "Shop.Svc.Do"),
          callee: at(3, "Shop.Repo.Read"),
          path: "Svc.cs",
          line: 9,
          kind: "read",
          confidence: "probable",
          verified: false,
          alternatives: [at(5, "Shop.Cache.Read")],
        },
      ],
    },
  ],
};

const REACH = {
  snapshot: 3,
  depth: 8,
  cut: false,
  symbols: [
    {
      id: 2,
      name: "Do",
      qualified_name: "Shop.Svc.Do",
      kind: "method",
      path: "Svc.cs",
      parent: 7,
      distance: 1,
      confidence: "certain",
    },
    {
      id: 3,
      name: "Read",
      qualified_name: "Shop.Repo.Read",
      kind: "method",
      path: "Repo.cs",
      parent: 8,
      distance: 2,
      confidence: "probable",
    },
  ],
};

useServerSession();

beforeEach(() => {
  openProject(1);
  clearPath();
  setEnd(END.from, null);
  setEnd(END.to, null);
  setPathShown(SHOWN.list);
  closeSearch();
  serve({ "symbols.path": () => answer(ANSWER), "symbols.path_reach": () => answer(REACH) });
});

describe("PathView", () => {
  it("asks for both ends first and keeps the level 2 check off, with the reason", () => {
    render(() => <PathView project={1} />);
    expect(screen.getByText(/Choose a start and a target symbol/)).toBeInTheDocument();
    const button = screen.getByRole("button", { name: "Check with level 2" });
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", expect.stringContaining("Level 2"));
  });

  it("shows only the name of an end, the whole name is its tooltip", () => {
    setEnd(END.from, { id: 1, name: "shop.domain.dates.week_start" });
    render(() => <PathView project={1} />);
    const name = screen.getByText("week_start");
    expect(name).toHaveAttribute("title", "shop.domain.dates.week_start");
  });

  it("lists the steps of the path with a chip on each and says the path is presumed", async () => {
    setEnd(END.from, { id: 1, name: "Shop.Ctl.Run" });
    setEnd(END.to, { id: 3, name: "Shop.Repo.Read" });
    render(() => <PathView project={1} />);
    expect(await screen.findByText("Path 1")).toBeInTheDocument();
    expect(screen.getByText("2 steps")).toBeInTheDocument();
    expect(screen.getByText("1 step is presumed")).toBeInTheDocument();
    expect(screen.getByText("Checked")).toBeInTheDocument();
    expect(screen.getAllByText("Presumed").length).toBe(2);
    expect(screen.getByText("Shop.Cache.Read")).toBeInTheDocument();
    expect(screen.getAllByRole("cell", { name: "Call" })).toHaveLength(1);
    expect(screen.getAllByRole("cell", { name: "Read" })).toHaveLength(1);
  });

  it("draws the chosen path as a sequence diagram", async () => {
    setEnd(END.from, { id: 1, name: "Shop.Ctl.Run" });
    setEnd(END.to, { id: 3, name: "Shop.Repo.Read" });
    render(() => <PathView project={1} />);
    await screen.findByText("Path 1");
    fireEvent.change(screen.getByLabelText("Show"), { target: { value: SHOWN.sequence } });
    await waitFor(() =>
      expect(screen.getByLabelText("Call 2: Shop.Repo.Read")).toBeInTheDocument(),
    );
  });

  it("offers the symbols the set end can reach, nearest first, and takes the one that is pressed", async () => {
    setEnd(END.from, { id: 1, name: "Shop.Ctl.Run" });
    render(() => <PathView project={1} />);
    expect(await screen.findByText("Symbols this one can reach")).toBeInTheDocument();
    expect(bodyOf("symbols.path_reach")).toMatchObject({ symbol: 1, way: "forward" });
    expect(screen.getByText("2 steps")).toBeInTheDocument();
    fireEvent.click(screen.getByText("Do"));
    await waitFor(() => expect(pathTo()?.id).toBe(2));
    expect(await screen.findByText("Path 1")).toBeInTheDocument();
  });

  it("offers the symbols that reach the target when only the target is set", async () => {
    setEnd(END.to, { id: 3, name: "Shop.Repo.Read" });
    render(() => <PathView project={1} />);
    expect(await screen.findByText("Symbols that can reach this one")).toBeInTheDocument();
    expect(bodyOf("symbols.path_reach")).toMatchObject({ symbol: 3, way: "backward" });
  });

  it("empties the other end when the same symbol is set as the second end", () => {
    startPath(END.from, { id: 4, name: "Shop.Svc.Do" });
    startPath(END.to, { id: 4, name: "Shop.Svc.Do" });
    expect(pathTo()?.id).toBe(4);
    expect(pathFrom()).toBeNull();
  });

  it("offers to swap the ends when the other direction has a path", async () => {
    let first = true;
    serve({
      "symbols.path": () => {
        const empty = first;
        first = false;
        return answer(empty ? { ...ANSWER, routes: [] } : ANSWER);
      },
      "symbols.path_reach": () => answer(REACH),
    });
    setEnd(END.from, { id: 3, name: "Shop.Repo.Read" });
    setEnd(END.to, { id: 1, name: "Shop.Ctl.Run" });
    render(() => <PathView project={1} />);
    expect(await screen.findByText(/A path exists in the other direction/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Swap start and target" }));
    expect(pathFrom()?.id).toBe(1);
  });

  it("lets the dialog pick only from the symbols that fit the other end", async () => {
    setEnd(END.from, { id: 1, name: "Shop.Ctl.Run" });
    await pickEnd(END.to);
    expect(searchPick()?.candidates?.map((hit) => hit.id)).toEqual([2, 3]);
    closeSearch();
    setEnd(END.from, null);
    await pickEnd(END.to);
    expect(searchPick()?.candidates).toBeUndefined();
  });
});
