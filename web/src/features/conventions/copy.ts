import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { splitName } from "../change/names";
import { LINE_LIST_SEPARATOR, MARKDOWN, PLACE_SEPARATOR } from "./consts";
import { measureText, placeText, siteLines } from "./measure";
import { newFindings, newTotal } from "./conventions";
import type { ConventionsOut, Finding } from "./types";

/** The lines of the single literals or references of a finding in words; empty if there are none. */
function linesText(finding: Finding): string {
  const lines = siteLines(finding);
  return lines.length === 0
    ? ""
    : t(I18N_KEYS.CONVENTIONS_MARKDOWN_LINES, { lines: lines.join(LINE_LIST_SEPARATOR) });
}

/** One finding as a line of a Markdown list: the code, the file and line, the plain name of the function and the measure. */
function bullet(finding: Finding): string {
  const code = `${MARKDOWN.code}${finding.code}${MARKDOWN.code}`;
  const place = `${MARKDOWN.code}${placeText(finding, PLACE_SEPARATOR)}${MARKDOWN.code}`;
  return (
    MARKDOWN.bullet +
    [
      code,
      place,
      splitName(finding.symbol).short,
      measureText(finding, PLACE_SEPARATOR),
      linesText(finding),
    ]
      .filter((part) => part !== "")
      .join(MARKDOWN.join)
  );
}

/** The result as Markdown, for an issue or a comment: a head line and one line per finding. */
export function markdownOf(answer: ConventionsOut, project: string): string {
  const head = t(I18N_KEYS.CONVENTIONS_MARKDOWN_HEAD, {
    project,
    findings: newTotal(answer),
    files: answer.files_checked,
  });
  const fresh = newFindings(answer);
  const lines = fresh.length === 0 ? [t(I18N_KEYS.CONVENTIONS_MARKDOWN_NONE)] : fresh.map(bullet);
  return [head, ...lines].join(MARKDOWN.lineBreak);
}
