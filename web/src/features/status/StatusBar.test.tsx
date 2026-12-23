import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { fetchMock } from "../../tests/commands";
import { currentLanguage, setLanguage } from "../../shared/i18n/i18n";
import { SESSION_PATH } from "../../shared/api/consts";
import { recordTime, resetTimings } from "../../shared/api/timings";
import { openProject } from "../../shared/project/active";
import { startSession } from "../../shared/session/session";
import { answer, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { refreshProjects } from "../projects/projects";
import { StatusBar } from "./StatusBar";
import { refreshStatus } from "./status";

const PROJECT: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: null,
  types: 1212,
  loc: 0,
  languages: [],
  running: false,
};

useServerSession();

async function served(info: { startup_ms: number | null; memory_mb: number | null }) {
  serve({
    [SESSION_PATH]: () => answer({}),
    "status.info": () => answer(info),
    "projects.list": () => answer([PROJECT, { ...PROJECT, id: 2, types: 8 }]),
  });
  await startSession();
  return render(() => <StatusBar />);
}

describe("StatusBar", () => {
  it("shows the measured start time, the memory and the counts", async () => {
    setLanguage("en");
    await served({ startup_ms: 180, memory_mb: 41 });
    expect(await screen.findByText("Start 180 ms")).toBeInTheDocument();
    expect(screen.getByText("RAM 41 MB")).toBeInTheDocument();
    expect(await screen.findByText("2 projects · 1,220 types")).toBeInTheDocument();
    expect(screen.getByText(/Connected/)).toBeInTheDocument();
  });

  it("shows the round trip of the last query once there was one", async () => {
    setLanguage("en");
    resetTimings();
    await served({ startup_ms: 180, memory_mb: 41 });
    expect(screen.queryByText(/^Query /)).toBeNull();
    recordTime("search_keystroke", 3.6);
    expect(await screen.findByText("Query 4 ms")).toBeInTheDocument();
    resetTimings();
  });

  it("leaves out what the system does not tell", async () => {
    setLanguage("en");
    await served({ startup_ms: null, memory_mb: null });
    await screen.findByText("2 projects · 1,220 types");
    await waitFor(() => expect(screen.queryByText(/^Start /)).toBeNull());
    expect(screen.queryByText(/^RAM /)).toBeNull();
  });

  it("switches the language of all texts", async () => {
    setLanguage("en");
    await served({ startup_ms: 180, memory_mb: 41 });
    await screen.findByText("RAM 41 MB");
    expect(screen.getByRole("button", { name: "EN" })).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(screen.getByRole("button", { name: "DE" }));
    expect(currentLanguage()).toBe("de");
    expect(await screen.findByText("2 Projekte · 1.220 Typen")).toBeInTheDocument();
    expect(screen.getByRole("group", { name: "Sprache" })).toBeInTheDocument();
    setLanguage("en");
  });

  it("shows the size of the reference index of the open project", async () => {
    setLanguage("en");
    const scan = { snapshot: 1, created: 0, mode: "full", files: 3, symbols: 9, references: 48210 };
    serve({
      [SESSION_PATH]: () => answer({}),
      "status.info": () => answer({ startup_ms: 180, memory_mb: 41 }),
      "projects.list": () => answer([{ ...PROJECT, scan }]),
    });
    await startSession();
    openProject(1);
    await refreshProjects();
    render(() => <StatusBar />);
    expect(await screen.findByText("Reference index 48,210")).toBeInTheDocument();
  });

  it("shows that the server is gone and says it is back once it answers", async () => {
    await served({ startup_ms: 180, memory_mb: 41 });
    await screen.findByText(/Connected/);
    // The first answer of the poll must have arrived, or it could land after the failure below.
    await screen.findByText("Start 180 ms");
    fetchMock.mockImplementation(() => Promise.reject(new TypeError("Failed to fetch")));
    await refreshStatus();
    expect(await screen.findByText(/Not connected/)).toBeInTheDocument();
    expect(screen.getByText(/Do not close the console window/)).toBeInTheDocument();
    expect(screen.queryByText(/Connected/)).toBeNull();
    serve({ "status.info": () => answer({ startup_ms: 180, memory_mb: 41 }) });
    await refreshStatus();
    expect(await screen.findByText(/Connected/)).toBeInTheDocument();
    expect(screen.queryByText(/Do not close/)).toBeNull();
  });

  it("keeps saying connected when the server answers with a refusal", async () => {
    await served({ startup_ms: 180, memory_mb: 41 });
    await screen.findByText(/Connected/);
    serve({ "status.info": () => answer({ code: "API-201" }, 500) });
    await refreshStatus();
    expect(screen.getByText(/Connected/)).toBeInTheDocument();
    expect(screen.queryByText(/Not connected/)).toBeNull();
  });
});
