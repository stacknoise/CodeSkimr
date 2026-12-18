import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { alertPage } from "../../tests/alerts";
import { serveBodies } from "../../tests/annotations";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { refreshJobs, resetJobs, type JobInfo } from "../scan/jobs";
import { Bell } from "./Bell";
import { AlertsDrawer } from "./Drawer";
import { reviewEntries, setReviewOpener, setReviewTabSymbol, resetReviewEntries } from "./review";
import { refreshCount, resetAlerts, showDrawer } from "./store";

const jump = vi.hoisted(() => vi.fn());
vi.mock("../annotations/jump", () => ({ showTarget: jump }));

useServerSession();

const BASE: JobInfo = {
  id: "s1",
  kind: "ai_review",
  project: 1,
  origin: "browser",
  mode: null,
  status: "running",
  stage: null,
  language: null,
  done: 0,
  total: 0,
  stage_elapsed_ms: 0,
  started_ms: Date.now() - 42_000,
  updated_ms: 0,
  ended_ms: null,
  code: null,
  snapshot: null,
  cancelable: true,
  review: 1,
  symbol: "Shop.Domain.Order.Add",
  symbol_kind: "method",
  findings: null,
};
const DONE: JobInfo = {
  ...BASE,
  id: "s2",
  status: "finished",
  ended_ms: 30_000,
  review: 2,
  symbol: "Shop.Domain.Order.Total",
  findings: 3,
};
const FAILED: JobInfo = {
  ...BASE,
  id: "s3",
  status: "failed",
  ended_ms: 20_000,
  code: "XPL-602",
  symbol: "Shop.Domain.Customer.Validate",
};
const CANCELLED: JobInfo = { ...BASE, id: "s4", status: "cancelled", ended_ms: 10_000 };
const SCAN: JobInfo = { ...BASE, id: "r9", kind: "scan", review: null, symbol: null };
const ELSEWHERE: JobInfo = { ...DONE, id: "s5", project: 2 };

async function serveJobs(jobs: JobInfo[]) {
  serveBodies({
    "jobs.list": () => answer({ schema: 2, jobs }),
    "alerts.list": () => answer(alertPage([], 0)),
    "jobs.cancel": () => answer({}),
  });
  await refreshJobs();
}

async function renderDrawer() {
  render(() => (
    <>
      <Bell />
      <AlertsDrawer />
    </>
  ));
  await refreshCount(1);
  showDrawer(1);
}

beforeEach(() => {
  openProject(1);
  jump.mockReset();
  jump.mockResolvedValue(true);
});
afterEach(() => {
  resetJobs();
  resetAlerts();
  resetReviewEntries();
});

describe("the entries of the AI code reviews", () => {
  it("list what runs first, then what ended, and nothing of other jobs or projects", async () => {
    await serveJobs([DONE, SCAN, CANCELLED, BASE, FAILED, ELSEWHERE]);
    expect(reviewEntries(1).map((entry) => entry.id)).toEqual(["s1", "s2", "s3", "s4"]);
    expect(reviewEntries(null)).toEqual([]);
  });

  it("skip a job that names no review or symbol, and read a lost job as failed", async () => {
    const lost: JobInfo = { ...FAILED, id: "s6", status: "lost" };
    const nameless: JobInfo = { ...BASE, id: "s7", symbol: null };
    await serveJobs([lost, nameless]);
    expect(reviewEntries(1).map((entry) => [entry.id, entry.status])).toEqual([["s6", "failed"]]);
  });

  it("leave out a finished review of the symbol whose tab is on screen", async () => {
    await serveJobs([DONE, FAILED]);
    setReviewTabSymbol(1, "Shop.Domain.Order.Total");
    expect(reviewEntries(1).map((entry) => entry.id)).toEqual(["s3"]);
    setReviewTabSymbol(1, null);
    expect(reviewEntries(1)).toHaveLength(2);
  });
});

/** Shows the drawer with the finished review, presses "View" and returns the spy of the opener. */
async function pressView() {
  const opened = vi.fn();
  setReviewOpener(opened);
  await serveJobs([DONE]);
  await renderDrawer();
  fireEvent.click(await screen.findByRole("button", { name: "View" }));
  return opened;
}

describe("the section of the message panel", () => {
  it("shows the three states with their words and the bell counts them", async () => {
    await serveJobs([DONE, BASE, FAILED]);
    await renderDrawer();
    expect(await screen.findByText("AI code review finished")).toBeTruthy();
    expect(screen.getByText("Shop.Domain.Order.Total · 3 findings · not saved")).toBeTruthy();
    expect(screen.getByText("AI code review running")).toBeTruthy();
    expect(screen.getByText(/^Shop\.Domain\.Order\.Add · for /)).toBeTruthy();
    expect(screen.getByText("AI code review failed")).toBeTruthy();
    expect(screen.getByText("XPL-602")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Alerts, 3 open" })).toBeTruthy();
  });

  it("is not drawn without an entry", async () => {
    await serveJobs([SCAN]);
    await renderDrawer();
    await screen.findByRole("dialog");
    expect(screen.queryByText("AI code review")).toBeNull();
  });

  it("stops a running review through the job register", async () => {
    await serveJobs([BASE]);
    await renderDrawer();
    fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("/jobs.cancel"))).toBe(
        true,
      ),
    );
  });

  it("jumps to the symbol, opens the result and closes the entry on View", async () => {
    const opened = await pressView();
    await waitFor(() => expect(opened).toHaveBeenCalledWith(1, 2));
    expect(jump).toHaveBeenCalledWith(1, { kind: "method", name: "Shop.Domain.Order.Total" });
    await waitFor(() => expect(screen.queryByText("AI code review finished")).toBeNull());
  });

  it("keeps the entry when the symbol is not in the newest scan", async () => {
    jump.mockResolvedValue(false);
    const opened = await pressView();
    await waitFor(() => expect(jump).toHaveBeenCalled());
    expect(opened).not.toHaveBeenCalled();
    expect(screen.getByText("AI code review finished")).toBeTruthy();
  });

  it("closes an ended entry with its cross and has no cross on a running one", async () => {
    await serveJobs([BASE, CANCELLED]);
    await renderDrawer();
    const cancelled = (await screen.findByText("AI code review cancelled")).closest("li");
    expect(cancelled).not.toBeNull();
    fireEvent.click(
      within(cancelled as HTMLElement).getByRole("button", {
        name: "Close the message about Shop.Domain.Order.Add",
      }),
    );
    await waitFor(() => expect(screen.queryByText("AI code review cancelled")).toBeNull());
    const running = screen.getByText("AI code review running").closest("li") as HTMLElement;
    expect(within(running).queryByRole("button", { name: /^Close/ })).toBeNull();
  });
});
