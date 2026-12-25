import { createSignal, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { ORIGIN } from "../annotations/consts";
import { ReviewTaskDialog } from "../annotations/ReviewTaskDialog";
import { reasonsText } from "./risk";
import type { ReviewItem, ReviewLevel } from "./reviewTypes";

/** The button "Task for the agent" of the working mode: it opens the dialog of a task for the
 * symbol, with the reasons of its place as the description. The task is the way back to the agent
 * (ADR 0291): the reviewer writes it, so its origin is the user. Without a kind there is no target. */
export function ReviewTask(props: {
  project: number;
  item: ReviewItem;
  level: ReviewLevel | undefined;
}) {
  const [open, setOpen] = createSignal(false);
  const finding = () => ({
    title: t(I18N_KEYS.CHANGE_REVIEW_TASK_TITLE, { name: props.item.name }),
    text: t(I18N_KEYS.CHANGE_REVIEW_TASK_TEXT, {
      name: props.item.name,
      reasons: reasonsText(props.level ?? { reasons: [] }),
    }),
    first_line: null,
    last_line: null,
  });
  return (
    <Show when={props.item.kind}>
      {(kind) => (
        <>
          <BareButton onClick={() => setOpen(true)}>
            {t(I18N_KEYS.CHANGE_REVIEW_WORK_TASK)}
          </BareButton>
          <Show when={open()}>
            <ReviewTaskDialog
              project={props.project}
              target={{ kind: kind(), name: props.item.name, parameters: props.item.parameters }}
              finding={finding()}
              origin={ORIGIN.user}
              onClose={() => setOpen(false)}
            />
          </Show>
        </>
      )}
    </Show>
  );
}
