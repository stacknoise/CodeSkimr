import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { Pill } from "../../shared/ui/Pill";
import { BareButton } from "../../shared/ui/Button";
import { KEY_STEP, STATUS, STATUS_LOOK } from "./consts";
import { listOrder, stepped } from "./frames";
import type { TraceFrame } from "./types";
import styles from "./TraceScreen.module.css";

/** The line under the name of a frame: where the code is, or what was not found. */
function whereOf(frame: TraceFrame): string {
  const symbol = frame.symbol;
  if (symbol === null) {
    return "";
  }
  return frame.line === null ? symbol.path : `${symbol.path}:${frame.line}`;
}

/** The name a frame goes by in the list: the symbol of the snapshot, else what the trace printed. */
function nameOf(frame: TraceFrame): string {
  return frame.symbol?.name ?? frame.name;
}

function Row(props: { frame: TraceFrame; number: number; on: boolean; onPick: () => void }) {
  const look = () => STATUS_LOOK[props.frame.status as keyof typeof STATUS_LOOK];
  return (
    <li>
      <BareButton
        class={cx(
          styles.frame,
          props.on && styles.on,
          (props.frame.status === STATUS.outside || props.frame.status === STATUS.notFound) &&
            styles.dim,
        )}
        aria-current={props.on || undefined}
        onClick={props.onPick}
      >
        <span class={styles.number}>{props.number}</span>
        <span class={styles.names}>
          <span class={styles.name} title={nameOf(props.frame)}>
            {nameOf(props.frame)}
          </span>
          <span class={styles.where}>{whereOf(props.frame)}</span>
        </span>
        <Pill tone={look().tone}>{t(look().text)}</Pill>
      </BareButton>
    </li>
  );
}

/** The frames from the entry (top) to the failure (bottom); the arrow keys change the frame. */
export function FrameList(props: {
  frames: readonly TraceFrame[];
  selected: number | null;
  onPick: (index: number) => void;
}) {
  const ordered = () => listOrder(props.frames);
  const move = (event: KeyboardEvent) => {
    const step = KEY_STEP[event.key] ?? 0;
    const list = ordered();
    const at = list.findIndex((frame) => frame.index === props.selected);
    const next = list[stepped(at, step, list.length)];
    if (step !== 0 && next !== undefined) {
      event.preventDefault();
      props.onPick(next.index);
    }
  };
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.TRACE_FRAMES_LIST)}>
      <h2 class={styles.listHead}>{t(I18N_KEYS.TRACE_LIST_HEAD)}</h2>
      <ul class={styles.frames} onKeyDown={move}>
        <For each={ordered()}>
          {(frame) => (
            <Row
              frame={frame}
              number={frame.index + 1}
              on={frame.index === props.selected}
              onPick={() => props.onPick(frame.index)}
            />
          )}
        </For>
      </ul>
      <p class={styles.note}>{t(I18N_KEYS.TRACE_HINT)}</p>
    </section>
  );
}
