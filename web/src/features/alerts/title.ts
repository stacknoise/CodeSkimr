import { clipEnd } from "../../shared/text/clip";
import { CLIP_MARK, TITLE_MAX } from "./consts";

/** Control and direction characters that an agent may put into a title to hide or turn text. */
const HIDDEN_CHARACTERS = /[\p{Cc}\p{Cf}\u2028\u2029]/gu;

/** The title as the drawer shows it: without characters that are not shown or that turn the text
 * around. The title stays an agent's text; the drawer sets it as text, never as markup. */
export function plainTitle(title: string): string {
  return title.replace(HIDDEN_CHARACTERS, "").trim();
}

/** The title as the drawer shows it: cleaned and cut to the length of a line. */
export function shownTitle(title: string): string {
  return clipEnd(plainTitle(title), TITLE_MAX, CLIP_MARK);
}
