import { createSignal } from "solid-js";
import { RELEASE_MODE, type ReleaseMode } from "./consts";

/** What the dialog "Create release scan" opens with: the way to create (new scan, or adopt) and,
 * for adopting, the snapshot that is chosen. */
export interface ReleaseRequest {
  mode: ReleaseMode;
  snapshot: number | null;
}

const [request, setRequest] = createSignal<ReleaseRequest | null>(null);

/** The open request of the dialog, `null` while it is closed. */
export const releaseRequest = request;

/** Opens the dialog with a new full scan as the way to create (the button "Create release scan"). */
export function openReleaseScan(): void {
  setRequest({ mode: RELEASE_MODE.scan, snapshot: null });
}

/** Opens the dialog with "adopt a snapshot" chosen and `snapshot` selected (the action "Make
 * release" of a snapshot). */
export function openReleaseOf(snapshot: number): void {
  setRequest({ mode: RELEASE_MODE.adopt, snapshot });
}

/** Closes the dialog. */
export function closeReleaseDialog(): void {
  setRequest(null);
}
