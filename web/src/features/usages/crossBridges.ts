import { createSignal } from "solid-js";
import type { BridgeHit } from "./types";

/** Whether the links that reach into other sub projects are listed (mock 109 C, ADR 0256). */
const [crossShown, setCrossShown] = createSignal(true);
export { crossShown, setCrossShown };

/** The links of the list, without the ones into other sub projects while they are off. */
export function withoutHidden(links: BridgeHit[], shown: boolean): BridgeHit[] {
  return shown ? links : links.filter((link) => link.project === undefined);
}

/** Whether any of the links reaches into another sub project. */
export function hasCross(links: BridgeHit[]): boolean {
  return links.some((link) => link.project !== undefined);
}
