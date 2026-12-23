import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { createRetention, overLimit } from "./keptScans";
import { Retention } from "./Retention";
import type { RetentionAnswer } from "./types";

const ROW = {
  id: 1,
  name: "shop",
  database: { path: "/data/1.db", size_bytes: 10_000_000, state: "ok" },
} as unknown as ProjectRow;
const STATE: RetentionAnswer = {
  project: 1,
  recent: 5,
  recent_own: false,
  recent_default: 5,
  recent_max: 50,
  warn_size_mb: 2048,
};

/** The field of the number of last scans and its buttons. */
const recentScans = () =>
  within(screen.getByRole("group", { name: "Keep this many last scans in the list" }));

/** The section with the state that the tab would give it. */
function Card(props: { row: ProjectRow }) {
  return <Retention row={props.row} state={createRetention(() => props.row)} />;
}

useServerSession();

/** Serves the numbers; `retention.set_recent` echoes what is set. */
async function shown(state: RetentionAnswer = STATE) {
  serve({
    "retention.get": () => answer(state),
    "retention.set_recent": () =>
      answer({ ...state, ...(bodyOf("retention.set_recent") ?? {}), recent_own: true }),
    "projects.list": () => answer([]),
  });
  render(() => <Card row={ROW} />);
  await screen.findByText(/Last scans: default of the configuration/);
  return recentScans().getByRole("spinbutton") as HTMLInputElement;
}

describe("the last scans and the snapshots of a project", () => {
  it("shows where the number of last scans comes from and what no number does to snapshots", async () => {
    const field = await shown();
    expect(field.value).toBe("5");
    expect(screen.getByText(/Last scans: default of the configuration \(5\)/)).toBeTruthy();
    expect(screen.getByText(/Snapshots are never deleted by a number/)).toBeTruthy();
    expect(screen.getByText(/larger than 2 GB/)).toBeTruthy();
    expect(screen.queryByRole("group", { name: "Keep this many snapshots" })).toBeNull();
    const save = recentScans().getByRole("button", { name: "Save" }) as HTMLButtonElement;
    expect(save.disabled).toBe(true);
  });

  it("saves the number of last scans with its own command", async () => {
    const field = await shown();
    fireEvent.input(field, { target: { value: "8" } });
    fireEvent.click(recentScans().getByRole("button", { name: "Save" }));
    await screen.findByText(/Last scans: number of this project/);
    expect(bodyOf("retention.set_recent")).toEqual({ project: 1, count: 8 });
  });

  it("refuses a number of last scans above the limit without a call", async () => {
    await shown();
    fireEvent.input(recentScans().getByRole("spinbutton"), { target: { value: "51" } });
    const save = recentScans().getByRole("button", { name: "Save" }) as HTMLButtonElement;
    expect(save.disabled).toBe(true);
  });

  it("says with its code what the server refuses", async () => {
    serve({
      "retention.get": () => answer(STATE),
      "retention.set_recent": () => answer({ code: "PRJ-105" }, 400),
      "projects.list": () => answer([]),
    });
    render(() => <Card row={ROW} />);
    await screen.findByText(/Last scans: default of the configuration/);
    fireEvent.input(recentScans().getByRole("spinbutton"), { target: { value: "20" } });
    fireEvent.click(recentScans().getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("PRJ-105");
  });

  it("keeps a number that was typed when the answer is read again during a scan", async () => {
    serve({ "retention.get": () => answer(STATE), "projects.list": () => answer([]) });
    const [row, setRow] = createSignal(ROW);
    render(() => <Card row={row()} />);
    await screen.findByText(/Last scans: default of the configuration/);
    const field = recentScans().getByRole("spinbutton") as HTMLInputElement;
    fireEvent.input(field, { target: { value: "2" } });
    setRow({ ...ROW, running: true } as unknown as ProjectRow);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(
      fetchMock.mock.calls.filter(([path]) => String(path).endsWith("retention.get")).length,
    ).toBeGreaterThan(1);
    expect(field.value).toBe("2");
    expect(field.disabled).toBe(true);
    expect(recentScans().getByRole("button", { name: "Save" })).toBeDisabled();
  });
});

describe("the warning about the size of the file", () => {
  const ROW_OF = (bytes: number) =>
    ({ ...ROW, database: { path: "/data/1.db", size_bytes: bytes, state: "ok" } }) as ProjectRow;
  const MB = 1024 * 1024;

  it("is off below the limit and on above it, and takes the limit from the answer", () => {
    expect(overLimit(ROW_OF(2048 * MB), STATE)).toBeNull();
    expect(overLimit(ROW_OF(2048 * MB + 1), STATE)).toBe(2048 * MB + 1);
    expect(overLimit(ROW_OF(10 * MB), { ...STATE, warn_size_mb: 5 })).toBe(10 * MB);
  });
});
