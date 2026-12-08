import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve } from "../../tests/commands";
import { MODULES, usePage } from "../../tests/modules-answer";
import { PROJECT_ROW } from "../../tests/project-row";
import { VIEW } from "./consts";
import { GraphScreen } from "./GraphScreen";

usePage(VIEW.matrix);

const file = (path: string, layer: string, incoming: number, outgoing: number) => ({
  path,
  module: layer,
  layer,
  incoming,
  outgoing,
  in_cycle: false,
  violations: 0,
});

const FILES = {
  snapshot: 5,
  files: [file("app/cart.rs", "app", 0, 6), file("data/db.rs", "data", 6, 0)],
  links: [
    { from: "app/cart.rs", to: "data/db.rs", count: 6, violates_layering: false, in_cycle: false },
  ],
  files_more: 3,
  cycles: 0,
};

function startFiles() {
  serve({
    "projects.list": () => answer([PROJECT_ROW]),
    "graph.modules": () => answer(MODULES),
    "graph.files": () => answer(FILES),
  });
  render(() => <GraphScreen />);
}

describe("the file level of the matrix", () => {
  it("asks for the files when the level Files is chosen and draws them", async () => {
    startFiles();
    await screen.findByRole("table");
    fireEvent.change(screen.getByRole("combobox", { name: "Level" }), {
      target: { value: "files" },
    });
    const grid = await screen.findByRole("button", { name: "app/cart.rs uses data/db.rs: 6" });
    expect(grid).toHaveTextContent("6");
    expect(bodyOf("graph.files")).toMatchObject({ project: 1 });
    expect(await screen.findByText(/3 more files are not shown here/)).toBeInTheDocument();
    expect(screen.getByText(/2 files · 1 relations/)).toBeInTheDocument();
  });

  it("says that the places of a file dependency are not listed yet", async () => {
    startFiles();
    await screen.findByRole("table");
    fireEvent.change(screen.getByRole("combobox", { name: "Level" }), {
      target: { value: "files" },
    });
    fireEvent.click(await screen.findByRole("button", { name: "app/cart.rs uses data/db.rs: 6" }));
    const panel = screen.getByRole("complementary", { name: "Relation" });
    expect(within(panel).getByText(/not listed yet/)).toBeInTheDocument();
  });
});

describe("the names of the files in the matrix", () => {
  it("shows the file name with its extension, not the extension alone", async () => {
    serve({
      "projects.list": () => answer([PROJECT_ROW]),
      "graph.modules": () => answer(MODULES),
      "graph.files": () =>
        answer({
          ...FILES,
          files: [file("src/AppInfo.cs", "app", 0, 6), file("src/Db.cs", "data", 6, 0)],
          links: [
            {
              from: "src/AppInfo.cs",
              to: "src/Db.cs",
              count: 6,
              violates_layering: false,
              in_cycle: false,
            },
          ],
        }),
    });
    render(() => <GraphScreen />);
    await screen.findByRole("table");
    fireEvent.change(screen.getByRole("combobox", { name: "Level" }), {
      target: { value: "files" },
    });
    await screen.findByRole("button", { name: "src/AppInfo.cs uses src/Db.cs: 6" });
    expect(screen.getAllByText(/AppInfo\.cs/).length).toBeGreaterThan(0);
    expect(screen.queryByText("cs")).not.toBeInTheDocument();
  });
});
