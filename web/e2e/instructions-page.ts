// What the end-to-end tests of the page "Instructions" share (ADR 0153).
import path from "node:path";

/** Where `UPDATE_SCREENSHOTS=1` writes the screens of the page. */
export const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/agent-instructions");
export const VIEWPORT = { width: 1440, height: 900 };
export const THEMES = ["hell", "petrol", "dunkel"];
/** The source of the project that the tests scan. */
export const SOURCE = "namespace Shop;\npublic class Cart {}\n";
/** The key under which the page keeps its token in `sessionStorage`. */
export const TOKEN_KEY = "codeskimr.token";
