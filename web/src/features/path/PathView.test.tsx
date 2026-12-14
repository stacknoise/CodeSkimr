import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { END } from "./consts";
import { PathScreen } from "./PathScreen";
import { PathView } from "./PathView";
import { PATH_ROUTE } from "../../app/consts";
import { currentPath } from "../../app/router";
import { clearPath, pathFrom, pathTo, pickEnd, setEnd, setPathShown, startPath } from "./path";
import { closeSearch, searchPick } from "../search/search";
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

/** Sets both ends of the path and draws the page. */
function renderBothEnds(): void {
  setEnd(END.from, { id: 1, name: "Shop.Ctl.Run" });
  setEnd(END.to, { id: 3, name: "Shop.Repo.Read" });
  render(() => <PathView project={1} />);
}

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
    renderBothEnds();
    expect(await screen.findByText("Path 1")).toBeInTheDocument();
    expect(screen.getByText("2 steps")).toBeInTheDocument();
    expect(screen.getByText("1 step is presumed")).toBeInTheDocument();
    expect(screen.getByText("Checked")).toBeInTheDocument();
    expect(screen.getAllByText("Presumed").length).toBe(2);
    expect(
      screen.getByText("Read", { selector: "span[title='Shop.Cache.Read']" }),
    ).toBeInTheDocument();
    expect(screen.getAllByRole("cell", { name: "Call" })).toHaveLength(1);
    expect(screen.getAllByRole("cell", { name: "Read" })).toHaveLength(1);
  });

  it("shows only the names of the symbols in the steps and folds the steps like the scan list", async () => {
    renderBothEnds();
    await screen.findByText("Path 1");
    expect(within(screen.getByRole("table")).getByText("Run")).toHaveAttribute(
      "title",
      "Shop.Ctl.Run",
    );
    expect(within(screen.getByRole("table")).queryByText("Shop.Ctl.Run")).toBeNull();
    const arrow = screen.getByRole("button", { name: "Hide the steps of this path" });
    expect(arrow).toHaveAttribute("aria-expanded", "true");
    fireEvent.click(arrow);
    expect(screen.queryByRole("table")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Show the steps of this path" }));
    expect(screen.getByRole("table")).toBeInTheDocument();
  });

  it("draws the flow diagram by default, with the layers as lanes and the kind on each arrow", async () => {
    setPathShown(SHOWN.flow);
    renderBothEnds();
    await screen.findByText("Path 1");
    const picture = screen.getByRole("img", { name: "Flow diagram of the chosen path" });
    expect(within(picture).getByText("Run")).toBeInTheDocument();
    expect(within(picture).getByText("Call")).toBeInTheDocument();
    expect(within(picture).getAllByText("Read")).toHaveLength(3);
    expect(screen.queryByRole("table")).toBeNull();
    fireEvent.click(within(picture).getAllByText("Read")[0] as HTMLElement);
    expect(await screen.findByText("Svc.cs:9")).toBeInTheDocument();
  });

  it("draws the chosen path as a sequence diagram", async () => {
    renderBothEnds();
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
    expect(pathTo()).toBeNull();
    expect(screen.getByText("File: Svc.cs")).toBeInTheDocument();
    fireEvent.click(screen.getByText("Do"));
    expect(screen.queryByText("File: Svc.cs")).toBeNull();
    fireEvent.click(screen.getByText("Do"));
    fireEvent.click(screen.getByText("Take as target"));
    await waitFor(() => expect(pathTo()?.id).toBe(2));
    expect(await screen.findByText("Path 1")).toBeInTheDocument();
  });

  it("empties an end with its button and keeps the other one", async () => {
    setEnd(END.from, { id: 1, name: "Shop.Ctl.Run" });
    setEnd(END.to, { id: 3, name: "Shop.Repo.Read" });
    render(() => <PathView project={1} />);
    fireEvent.click(await screen.findByLabelText("Empties the target of the path"));
    await waitFor(() => expect(pathTo()).toBeNull());
    expect(pathFrom()?.id).toBe(1);
    expect(screen.queryByLabelText("Empties the target of the path")).toBeNull();
  });

  it("offers the symbols that reach the target when only the target is set", async () => {
    setEnd(END.to, { id: 3, name: "Shop.Repo.Read" });
    render(() => <PathView project={1} />);
    expect(await screen.findByText("Symbols that can reach this one")).toBeInTheDocument();
    expect(bodyOf("symbols.path_reach")).toMatchObject({ symbol: 3, way: "backward" });
  });

  it("opens the own page of the rail when the explorer starts a path", () => {
    startPath(END.from, { id: 4, name: "Shop.Svc.Do" });
    expect(currentPath()).toBe(PATH_ROUTE.path);
    expect(pathFrom()?.id).toBe(4);
  });

  it("shows the page of the rail for the open project, with icon buttons for both ends", async () => {
    render(() => <PathScreen />);
    expect(await screen.findByText(/Choose a start and a target symbol/)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Choose the symbol the path starts at" }),
    ).toBeVisible();
    expect(
      screen.getByRole("button", { name: "Swaps the start and the target of the path." }),
    ).toBeVisible();
    expect(screen.queryByText("Swap")).toBeNull();
  });

  it("empties the other end when the explorer starts a new path", () => {
    setEnd(END.to, { id: 9, name: "Shop.Old.End" });
    startPath(END.from, { id: 4, name: "Shop.Svc.Do" });
    expect(pathFrom()?.id).toBe(4);
    expect(pathTo()).toBeNull();
    startPath(END.to, { id: 5, name: "Shop.Svc.Other" });
    expect(pathTo()?.id).toBe(5);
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
