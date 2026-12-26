import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { AmbiguousNotice } from "./AmbiguousNotice";

const symbol = (name: string, id: number) => ({ id, qualified_name: name, kind: "method" });

const place = (line: number, candidates: string[]) => ({
  path: "src/app.cs",
  line,
  column: 3,
  from: symbol("App.Run", 1),
  candidates: candidates.map((name, index) => symbol(name, index + 2)),
});

const row = (count: number | null) =>
  ({
    id: 1,
    name: "shop",
    running: false,
    warnings: count === null ? [] : [{ code: "RES-301", count }],
  }) as unknown as ProjectRow;

useServerSession();

describe("the notice about ambiguous places", () => {
  it("says nothing for a scan without the warning", () => {
    render(() => <AmbiguousNotice row={row(null)} />);
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("names the count and opens the list with file, line and the possible targets", async () => {
    serve({
      "scans.ambiguous_places": () =>
        answer({
          total: 2,
          examples: 1,
          places: [place(4, ["A.Get", "B.Get"]), place(9, ["A.Name", "B.Name"])],
        }),
    });
    render(() => <AmbiguousNotice row={row(2)} />);
    expect(screen.getByRole("status")).toHaveTextContent("At 2 places");
    fireEvent.click(screen.getByRole("button", { name: "Show the places" }));
    expect(await screen.findByRole("button", { name: "A.Get" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "B.Name" })).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "App.Run" })).toHaveLength(2);
    expect(screen.getByText(/In code: 1\. In tests and examples: 1/)).toBeTruthy();
  });

  it("says that the list is cut when the server names fewer places than it counted", async () => {
    serve({
      "scans.ambiguous_places": () =>
        answer({ total: 700, examples: 0, places: [place(4, ["A.Get", "B.Get"])] }),
    });
    render(() => <AmbiguousNotice row={row(700)} />);
    fireEvent.click(screen.getByRole("button", { name: "Show the places" }));
    expect(await screen.findByText(/Showing 1 of 700 places/)).toBeTruthy();
  });

  it("says with its code what the server refuses", async () => {
    serve({ "scans.ambiguous_places": () => answer({ code: "MCP-203" }, 404) });
    render(() => <AmbiguousNotice row={row(2)} />);
    fireEvent.click(screen.getByRole("button", { name: "Show the places" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("MCP-203");
  });
});
