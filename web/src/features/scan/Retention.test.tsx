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
  count: 5,
  own: false,
  default: 5,
  max: 20,
  kept: 5,
  recent: 5,
  recent_own: false,
  recent_default: 5,
  recent_max: 50,
  warn_size_mb: 2048,
};

/** The field of the number of kept snapshots and its buttons. */
const kept = () => within(screen.getByRole("group", { name: "Keep this many snapshots" }));
/** The field of the number of last scans and its buttons. */
const recentScans = () =>
  within(screen.getByRole("group", { name: "Keep this many last scans in the list" }));

/** The section with the state that the tab would give it. */
function Card(props: { row: ProjectRow }) {
  return <Retention row={props.row} state={createRetention(() => props.row)} />;
}

useServerSession();

/** Serves the number and echoes what is set; `saved` lists the calls of `retention.set`. */
async function shown(state: RetentionAnswer = STATE, set?: () => Response) {
  serve({
    "retention.get": () => answer(state),
    "retention.set": set ?? (() => answer({ ...state, ...(bodyOf("retention.set") ?? {}) })),
    "projects.list": () => answer([]),
  });
  render(() => <Card row={ROW} />);
  await screen.findByText(/holds \d+ snapshots now/);
  return kept().getByRole("spinbutton") as HTMLInputElement;
}

const sets = () =>
  fetchMock.mock.calls.filter(([path]) => String(path).endsWith("retention.set")).length;

describe("the kept scans of a project", () => {
  it("shows where the number comes from and an estimate of one snapshot", async () => {
    const field = await shown();
    expect(field.value).toBe("5");
    expect(screen.getByText(/Default of the configuration \(5\)/)).toBeTruthy();
    expect(screen.getByText(/One snapshot takes about/)).toBeTruthy();
    const save = kept().getByRole("button", { name: "Save" }) as HTMLButtonElement;
    expect(save.disabled).toBe(true);
  });

  it("saves the number of last scans with its own command", async () => {
    serve({
      "retention.get": () => answer(STATE),
      "retention.set_recent": () => answer({ ...STATE, recent: 8, recent_own: true }),
      "projects.list": () => answer([]),
    });
    render(() => <Card row={ROW} />);
    await screen.findByText(/holds \d+ snapshots now/);
    expect(screen.getByText(/Default of the configuration \(5\)/)).toBeTruthy();
    const field = recentScans().getByRole("spinbutton") as HTMLInputElement;
    expect(field.value).toBe("5");
    fireEvent.input(field, { target: { value: "8" } });
    fireEvent.click(recentScans().getByRole("button", { name: "Save" }));
    await screen.findByText(/Last scans: number of this project/);
    expect(bodyOf("retention.set_recent")).toEqual({ project: 1, count: 8 });
    expect(sets()).toBe(0);
  });

  it("refuses a number of last scans above the limit without a call", async () => {
    await shown();
    fireEvent.input(recentScans().getByRole("spinbutton"), { target: { value: "51" } });
    const save = recentScans().getByRole("button", { name: "Save" }) as HTMLButtonElement;
    expect(save.disabled).toBe(true);
  });

  it("saves a number that deletes nothing at once", async () => {
    const field = await shown({ ...STATE, kept: 2 });
    fireEvent.input(field, { target: { value: "8" } });
    fireEvent.click(kept().getByRole("button", { name: "Save" }));
    await screen.findByText(/Number of this project|Default of the configuration/);
    expect(sets()).toBe(1);
    expect(bodyOf("retention.set")).toEqual({ project: 1, count: 8 });
  });

  it("saves at once with the first click and says that the next scan deletes the rest", async () => {
    const field = await shown();
    fireEvent.input(field, { target: { value: "2" } });
    fireEvent.click(kept().getByRole("button", { name: "Save" }));
    expect(await screen.findByText("3 older snapshots are deleted by the next scan.")).toBeTruthy();
    expect(sets()).toBe(1);
    expect(bodyOf("retention.set")).toEqual({ project: 1, count: 2 });
    expect(screen.queryByRole("button", { name: "Save and delete" })).toBeNull();
  });

  it("refuses a number outside 1 to the limit without a call", async () => {
    const field = await shown();
    for (const bad of ["0", "21", ""]) {
      fireEvent.input(field, { target: { value: bad } });
      expect((kept().getByRole("button", { name: "Save" }) as HTMLButtonElement).disabled).toBe(
        true,
      );
    }
  });

  it("says with its code what the server refuses", async () => {
    const field = await shown(STATE, () => answer({ code: "PRJ-104" }, 400));
    fireEvent.input(field, { target: { value: "20" } });
    fireEvent.click(kept().getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("PRJ-104");
  });

  it("keeps a number that was typed when the answer is read again during a scan", async () => {
    serve({ "retention.get": () => answer(STATE), "projects.list": () => answer([]) });
    const [row, setRow] = createSignal(ROW);
    render(() => <Card row={row()} />);
    await screen.findByText(/holds \d+ snapshots now/);
    const field = kept().getByRole("spinbutton") as HTMLInputElement;
    fireEvent.input(field, { target: { value: "2" } });
    setRow({ ...ROW, running: true } as unknown as ProjectRow);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(
      fetchMock.mock.calls.filter(([path]) => String(path).endsWith("retention.get")).length,
    ).toBeGreaterThan(1);
    expect(field.value).toBe("2");
    expect(field.disabled).toBe(true);
    expect(kept().getByRole("button", { name: "Save" })).toBeDisabled();
  });
});

describe("a project that keeps every snapshot by default (ADR 0272)", () => {
  const UNLIMITED_STATE: RetentionAnswer = { ...STATE, count: 0, default: 0, kept: 12 };

  it("says so, leaves the field empty and announces no deletion", async () => {
    const field = await shown(UNLIMITED_STATE);
    expect(field.value).toBe("");
    expect(screen.getByText(/every snapshot is kept until you delete it/)).toBeTruthy();
    expect(screen.queryByText(/older snapshots? (is|are) deleted/)).toBeNull();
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
