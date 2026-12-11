import { KEY } from "./consts";

/** Selects with Enter or the space key, as a click does. */
export function onSelectKey(event: KeyboardEvent, select: () => void): void {
  if (event.key === KEY.open || event.key === KEY.space) {
    event.preventDefault();
    select();
  }
}
