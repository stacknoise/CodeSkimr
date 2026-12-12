import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../../shared/project/active";
import { answer, serve, useServerSession } from "../../../tests/commands";
import { END } from "./consts";
import { PathView } from "./PathView";
import { clearPath, setEnd, setPathShown } from "./path";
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
          confidence: "certain",
          verified: false,
          alternatives: [],
        },
        {
          caller: at(2, "Shop.Svc.Do"),
          callee: at(3, "Shop.Repo.Read"),
          path: "Svc.cs",
          line: 9,
          confidence: "probable",
          verified: false,
          alternatives: [at(5, "Shop.Cache.Read")],
        },
      ],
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
  serve({ "symbols.path": () => answer(ANSWER) });
});

describe("PathView", () => {
  it("asks for both ends first and keeps the level 2 check off, with the reason", () => {
    render(() => <PathView project={1} />);
    expect(screen.getByText(/Choose a start and a target symbol/)).toBeInTheDocument();
    const button = screen.getByRole("button", { name: "Check with level 2" });
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", expect.stringContaining("Level 2"));
  });

  it("shows only the owner and the name of an end, the whole name is its tooltip", () => {
    setEnd(END.from, { id: 1, name: "custom_components.task_wheel.domain.dates.week_start" });
    render(() => <PathView project={1} />);
    const name = screen.getByText("dates.week_start");
    expect(name).toHaveAttribute("title", "custom_components.task_wheel.domain.dates.week_start");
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
});
