import { render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { setLanguage, t } from "../shared/i18n/i18n";
import { openProject } from "../shared/project/active";
import { answer, useServerSession } from "../tests/commands";
import { projectRow } from "../tests/projectRow";
import { serveBodies } from "../tests/annotations";
import { refreshProjects } from "../features/projects/projects";
import {
  ANNOTATIONS_ROUTE,
  CONVENTIONS_ROUTE,
  EXPLORER_ROUTE,
  STATS_ROUTE,
  FOOTER_ROUTES,
  MAIN_ROUTES,
  PATH_ROUTE,
  GRAPH_ROUTE,
  PROJECTS_ROUTE,
  MCP_LOG_ROUTE,
  PATTERNS_ROUTE,
  SETTINGS_ROUTE,
} from "./consts";
import { RailLink } from "./Frame";

useServerSession();

afterEach(() => {
  openProject(null as unknown as number);
});

describe("RailLink", () => {
  it("shuts every screen of the rail while no project is open, but not projects, the patterns, the MCP log and settings", () => {
    setLanguage("en");
    const open = [
      PROJECTS_ROUTE.path,
      SETTINGS_ROUTE.path,
      MCP_LOG_ROUTE.path,
      PATTERNS_ROUTE.path,
    ];
    for (const route of [...MAIN_ROUTES, ...FOOTER_ROUTES]) {
      const { unmount } = render(() => <RailLink route={route} />);
      const link = screen.getByRole("link", { name: new RegExp(`^${t(route.label)}`) });
      if (open.includes(route.path)) {
        expect(link).toHaveAttribute("href");
        expect(link).not.toHaveAttribute("aria-disabled");
      } else {
        expect(link).toHaveAttribute("aria-disabled", "true");
      }
      unmount();
    }
  });

  it("puts the page Path directly under the dependencies", () => {
    expect(MAIN_ROUTES.indexOf(PATH_ROUTE)).toBe(MAIN_ROUTES.indexOf(GRAPH_ROUTE) + 1);
  });

  it("opens the screens once a project is open, and every button has a tooltip", () => {
    setLanguage("en");
    openProject(1);
    render(() => <RailLink route={EXPLORER_ROUTE} />);
    const link = screen.getByRole("link", { name: "Explorer" });
    expect(link).toHaveAttribute("href", EXPLORER_ROUTE.path);
    expect(link).toHaveAttribute("title", "Explorer");
  });
});

/** Opens project 1 and lets the server say whether it runs a scan and whether it has one. */
async function openWith(changes: { running: boolean; scanned: boolean }) {
  serveBodies({
    "projects.list": () =>
      answer([
        projectRow({
          id: 1,
          running: changes.running,
          scan: changes.scanned ? SCAN : null,
        }),
      ]),
  });
  await refreshProjects();
  openProject(1);
}

const SCAN = {
  snapshot: 1,
  created: 1,
  mode: "full",
  files: 1,
  symbols: 1,
  references: 1,
} as const;

describe("the rail while a scan of the open project runs", () => {
  it("shuts the statistics with the reason, but not the notes and the conventions", async () => {
    setLanguage("en");
    await openWith({ running: true, scanned: true });
    render(() => <RailLink route={STATS_ROUTE} />);
    const stats = screen.getByRole("link", { name: "Statistics" });
    expect(stats).toHaveAttribute("aria-disabled", "true");
    expect(stats).toHaveAttribute("title", expect.stringContaining("while a scan is running"));
    for (const route of [ANNOTATIONS_ROUTE, CONVENTIONS_ROUTE, EXPLORER_ROUTE, SETTINGS_ROUTE]) {
      const { unmount } = render(() => <RailLink route={route} />);
      expect(screen.getByRole("link", { name: t(route.label) })).toHaveAttribute("href");
      unmount();
    }
  });

  it("shuts the screens with scan data only during the first scan", async () => {
    setLanguage("en");
    await openWith({ running: true, scanned: false });
    render(() => <RailLink route={EXPLORER_ROUTE} />);
    const link = screen.getByRole("link", { name: "Explorer" });
    expect(link).toHaveAttribute("aria-disabled", "true");
    expect(link).toHaveAttribute("title", expect.stringContaining("first scan"));
  });

  it("opens everything again when no scan runs", async () => {
    setLanguage("en");
    await openWith({ running: false, scanned: false });
    render(() => <RailLink route={STATS_ROUTE} />);
    expect(screen.getByRole("link", { name: "Statistics" })).toHaveAttribute("href");
  });
});
