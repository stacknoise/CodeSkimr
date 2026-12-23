import { render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { refreshGroups } from "../features/projects/groups";
import { answer, serve, useServerSession } from "../tests/commands";
import { setLanguage, t } from "../shared/i18n/i18n";
import { openProject } from "../shared/project/active";
import {
  BRIDGES_ROUTE,
  EXPLORER_ROUTE,
  FOOTER_ROUTES,
  MAIN_ROUTES,
  MCP_LOG_ROUTE,
  PATTERNS_ROUTE,
  SETTINGS_ROUTE,
} from "./consts";
import { RailLink } from "./Frame";

useServerSession();

afterEach(() => {
  openProject(null as unknown as number);
});

describe("the buttons of the rail", () => {
  it("each carry their name as hover text and as accessible name", () => {
    openProject(1);
    for (const route of [...MAIN_ROUTES, ...FOOTER_ROUTES]) {
      const { unmount } = render(() => <RailLink route={route} />);
      const link = screen.getByRole("link", { name: t(route.label) });
      expect(link.getAttribute("title")).toBe(t(route.label));
      unmount();
    }
  });

  it("put the patterns above the MCP log and the log directly above the settings in the lower part", () => {
    expect(FOOTER_ROUTES).toEqual([PATTERNS_ROUTE, MCP_LOG_ROUTE, SETTINGS_ROUTE]);
    expect(MAIN_ROUTES).not.toContain(MCP_LOG_ROUTE);
  });

  it("shut the screens that need data for a main project and keep the bridges open", async () => {
    serve({ "projects.groups": () => answer([{ main: 1, subs: [{ project: 2, path: "web" }] }]) });
    await refreshGroups();
    openProject(1);
    const explorer = render(() => <RailLink route={EXPLORER_ROUTE} />);
    expect(
      screen.getByRole("link", { name: t(EXPLORER_ROUTE.label) }).getAttribute("aria-disabled"),
    ).toBe("true");
    explorer.unmount();
    render(() => <RailLink route={BRIDGES_ROUTE} />);
    expect(
      screen.getByRole("link", { name: t(BRIDGES_ROUTE.label) }).getAttribute("aria-disabled"),
    ).toBeNull();
  });
});
