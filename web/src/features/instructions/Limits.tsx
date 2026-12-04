import { Show } from "solid-js";
import { TEXT_SPACE } from "../../shared/ui/consts";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { size } from "../projects/format";
import { instructionLimits } from "./store";

/** What the server allows for open proposals, after the number that wait (issue 1146). Nothing
 * shows until the server has told its limits. */
export function ProposalLimits() {
  return (
    <Show when={instructionLimits()}>
      {(limits) => (
        <>
          {TEXT_SPACE}
          {t(I18N_KEYS.INSTR_REVIEW_LIMITS, {
            project: limits().proposals_per_project,
            author: limits().proposals_per_author,
          })}
        </>
      )}
    </Show>
  );
}

/** The largest size of a text, after the bytes of a proposal. */
export function BodyLimit() {
  return (
    <Show when={instructionLimits()}>
      {(limits) => <> {t(I18N_KEYS.INSTR_REVIEW_BYTES_LIMIT, { max: limits().body_bytes })}</>}
    </Show>
  );
}

/** The largest size of a text, after the size of a stored one. */
export function SizeLimit() {
  const language = currentLanguage;
  return (
    <Show when={instructionLimits()}>
      {(limits) => (
        <> {t(I18N_KEYS.INSTR_ORIGIN_SIZE_LIMIT, { max: size(limits().body_bytes, language()) })}</>
      )}
    </Show>
  );
}
