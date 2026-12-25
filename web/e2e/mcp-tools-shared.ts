// What the specs of the MCP tool switches share (ADR 0295).
import path from "node:path";

/** Where the screens of the switches are written. */
export const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/mcp-tools");
/** The size of the window. */
export const VIEWPORT = { width: 1440, height: 900 };
/** The themes that are shot. */
export const THEMES = ["hell", "petrol", "dunkel"];
/** The source of the project under test. */
export const SOURCE = "namespace Shop;\npublic class Cart {}\n";
