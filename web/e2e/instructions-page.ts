// What the end-to-end tests of the page "Instructions" share (ADR 0153).
import path from "node:path";
import type { Page } from "@playwright/test";

/** Where `UPDATE_SCREENSHOTS=1` writes the screens of the page. */
export const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/agent-instructions");
export const VIEWPORT = { width: 1440, height: 900 };
export const THEMES = ["hell", "petrol", "dunkel"];
/** The source of the project that the tests scan. */
export const SOURCE = "namespace Shop;\npublic class Cart {}\n";
/** The key under which the page keeps its token in `sessionStorage`. */
export const TOKEN_KEY = "codeskimr.token";

/** The id and the folder of the project with this name, and the token of the page. */
export async function context(
  page: Page,
  name: string,
): Promise<{ project: number; folder: string; token: string }> {
  return page.evaluate(
    async ({ key, name }) => {
      const token = sessionStorage.getItem(key) ?? "";
      const response = await fetch("/api/v1/commands/projects.list", {
        method: "POST",
        headers: { Authorization: `Bearer ${token}` },
      });
      const projects: { id: number; name: string; location: string }[] = await response.json();
      const found = projects.find((one) => one.name === name);
      return { project: found?.id ?? 0, folder: found?.location ?? "", token };
    },
    { key: TOKEN_KEY, name },
  );
}
