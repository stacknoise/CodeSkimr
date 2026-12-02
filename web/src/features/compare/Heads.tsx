import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Pill } from "../../shared/ui/Pill";
import { ExplorerLink } from "../explorer/ExplorerLink";
import type { Place } from "../usages/types";
import { KindBadge } from "../explorer/KindBadge";
import { PLACE_SEPARATOR } from "./consts";
import type { CompareAnswer, CompareSide } from "./types";
import styles from "./CompareScreen.module.css";

/** The symbol of a side as the explorer link wants it, `null` for lines of a file. */
function placeOf(side: CompareSide): Place | null {
  if (side.symbol === null || side.name === null || side.kind === null) {
    return null;
  }
  return { id: side.symbol, qualified_name: side.name, kind: side.kind, layer: null };
}

/** The name of a symbol as a link to the explorer, or the word "place" for lines of a file. */
function Name(props: { side: CompareSide }) {
  return (
    <Show
      when={placeOf(props.side)}
      fallback={<span class={styles.name}>{t(I18N_KEYS.SYMBOLCOMPARE_PLACE_SIDE)}</span>}
    >
      {(place) => (
        <ExplorerLink class={styles.name} place={place()}>
          {place().qualified_name}
        </ExplorerLink>
      )}
    </Show>
  );
}

/** The head over one side: kind, name, where it is and how long it is. */
function Head(props: { side: CompareSide }) {
  return (
    <div class={styles.head}>
      <Show when={props.side.kind}>{(kind) => <KindBadge kind={kind()} />}</Show>
      <Name side={props.side} />
      <span class={styles.where}>
        {props.side.path}
        {PLACE_SEPARATOR}
        {props.side.first_line}
      </span>
      <Pill>{t(I18N_KEYS.SYMBOLCOMPARE_LINES, { count: props.side.lines.length })}</Pill>
    </div>
  );
}

/** The two heads above the code, as wide as the two sides below them. */
export function Heads(props: { answer: CompareAnswer }) {
  return (
    <div class={styles.heads}>
      <Head side={props.answer.left} />
      <Head side={props.answer.right} />
    </div>
  );
}
