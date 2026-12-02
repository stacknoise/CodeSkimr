import { CHOOSE_KEYS } from "./consts";

/** Chooses the row that has the focus when Enter or Space is pressed on the row itself (not on a
 * button inside it, which has its own key). */
export function chooseOnKey(event: KeyboardEvent, choose: () => void): void {
  if (event.target === event.currentTarget && CHOOSE_KEYS.includes(event.key)) {
    event.preventDefault();
    choose();
  }
}
