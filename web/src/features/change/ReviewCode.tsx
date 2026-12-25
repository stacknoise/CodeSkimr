import { For, Match, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createCodeDiff } from "./codeDiff";
import { CODE_MARK, CODE_REASONS, CODE_ROW } from "./reviewConsts";
import type { CodeAnswer, CodeRow, CodeSide, ReviewItem } from "./reviewTypes";
import styles from "./ReviewCode.module.css";

/** One line of the difference with its mark; a changed row is its old line and its new line. */
function Line(props: { mark: string; kind: string; text: string }) {
  return (
    <div class={`${styles.line} ${styles[props.kind] ?? ""}`}>
      <span class={styles.mark} aria-hidden="true">
        {props.mark}
      </span>
      <span class={styles.text}>{props.text}</span>
    </div>
  );
}

/** The lines of a row: what only the old side has, what only the new side has, or both. */
function Row(props: { row: CodeRow }) {
  return (
    <>
      <Show when={props.row.kind === CODE_ROW.equal}>
        <Line mark={CODE_MARK.equal} kind={CODE_ROW.equal} text={props.row.new ?? ""} />
      </Show>
      <Show when={props.row.kind !== CODE_ROW.equal && props.row.old !== null}>
        <Line mark={CODE_MARK.removed} kind={CODE_ROW.removed} text={props.row.old ?? ""} />
      </Show>
      <Show when={props.row.kind !== CODE_ROW.equal && props.row.new !== null}>
        <Line mark={CODE_MARK.added} kind={CODE_ROW.added} text={props.row.new ?? ""} />
      </Show>
    </>
  );
}

/** Where a side stands, and that it was cut where it was. */
function Place(props: { label: string; side: CodeSide | null }) {
  return (
    <Show when={props.side}>
      {(side) => (
        <p class={styles.place}>
          {props.label}: {side().path}:{side().first_line}
          <Show when={side().truncated}> {t(I18N_KEYS.CHANGE_REVIEW_CODE_CUT)}</Show>
        </p>
      )}
    </Show>
  );
}

/** The difference, or that there is nothing to compare. */
function Diff(props: { answer: CodeAnswer }) {
  return (
    <>
      <Place label={t(I18N_KEYS.CHANGE_REVIEW_CODE_OLD)} side={props.answer.old} />
      <Place label={t(I18N_KEYS.CHANGE_REVIEW_CODE_NEW)} side={props.answer.new} />
      <Show
        when={props.answer.rows.length > 0}
        fallback={<p>{t(I18N_KEYS.CHANGE_REVIEW_CODE_NO_CODE)}</p>}
      >
        <div class={styles.code} role="group" aria-label={t(I18N_KEYS.CHANGE_REVIEW_CODE)}>
          <For each={props.answer.rows}>{(row) => <Row row={row} />}</For>
        </div>
      </Show>
    </>
  );
}

/** The code of the item before and after (ADR 0291, mock 147 b), read from the Git clone at the
 * commits of the two scans. Where it cannot be shown, the reason is said instead. */
export function ReviewCode(props: { project: number; review: number; item: ReviewItem }) {
  const answer = createCodeDiff(() => ({
    project: props.project,
    review: props.review,
    item: props.item,
  }));
  return (
    <>
      <h3>{t(I18N_KEYS.CHANGE_REVIEW_CODE)}</h3>
      <Switch>
        <Match when={answer() === undefined}>
          <p>{t(I18N_KEYS.CHANGE_REVIEW_CODE_READING)}</p>
        </Match>
        <Match when={answer() === null}>
          <p>{t(I18N_KEYS.CHANGE_REVIEW_CODE_FAILED)}</p>
        </Match>
        <Match when={answer()?.available === false}>
          <p>{t(CODE_REASONS[answer()?.reason ?? ""] ?? I18N_KEYS.CHANGE_REVIEW_CODE_NO_CODE)}</p>
        </Match>
        <Match when={answer()}>{(ready) => <Diff answer={ready()} />}</Match>
      </Switch>
    </>
  );
}
