import { Show, type JSX } from "solid-js";
import { CHIP_SEPARATOR } from "../../app/consts";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { count, size } from "../projects/format";
import { APPROVAL, ORIGIN_LABELS, STATUS_LABELS, VISIBILITY } from "./consts";
import { whenLong } from "./format";
import { Author } from "./Marks";
import { ScopeLink } from "./Scope";
import { backToReading } from "./state";
import type { Instruction } from "./types";
import styles from "./Instructions.module.css";

/** One fact: its name and its value. */
function Fact(props: { label: string; children: JSX.Element }) {
  return (
    <>
      <dt>{props.label}</dt>
      <dd>{props.children}</dd>
    </>
  );
}

/** The words of an id from a map of words, or the id itself if the map does not know it. */
function word(words: Record<string, Parameters<typeof t>[0]>, id: string): string {
  const key = words[id];
  return key === undefined ? id : t(key);
}

/** The name of the person, or why there is none: no person approved it, or it is not known. */
function approvedByText(row: Instruction): string {
  if (row.approved_by !== undefined) {
    return row.approved_by;
  }
  return row.approval === APPROVAL.unknown
    ? t(I18N_KEYS.INSTR_ORIGIN_APPROVED_BY_UNKNOWN)
    : t(I18N_KEYS.INSTR_ORIGIN_APPROVED_BY_NONE);
}

/** Who may see the text: what the visibility of the section means for an agent. */
function visibleText(row: Instruction): string {
  return row.visibility === VISIBILITY.own
    ? t(I18N_KEYS.INSTR_ORIGIN_VISIBLE_OWN)
    : t(I18N_KEYS.INSTR_ORIGIN_VISIBLE_PROJECT);
}

/** The rows about the last change: who, when it was created and changed, and why. */
function ChangeFacts(props: { row: Instruction }) {
  const language = () => currentLanguage();
  return (
    <>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_LAST_BY)}>
        <Author row={props.row} />
        {CHIP_SEPARATOR}
        {word(ORIGIN_LABELS, props.row.origin)}
      </Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_CREATED)}>
        {whenLong(props.row.created, language())}
      </Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_CHANGED)}>
        {whenLong(props.row.updated, language())}
      </Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_REASON)}>
        {props.row.reason ?? t(I18N_KEYS.INSTR_ORIGIN_REASON_NONE)}
      </Fact>
    </>
  );
}

/** The rows about the section itself: what it applies to, who may see it, its state, the file it
 * came from, its size and the revision. */
function StateFacts(props: { row: Instruction }) {
  const language = () => currentLanguage();
  return (
    <>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_SCOPE)}>
        <ScopeLink scope={props.row.scope} />
      </Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_VISIBLE)}>{visibleText(props.row)}</Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_STATUS)}>{word(STATUS_LABELS, props.row.status)}</Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_APPROVED_BY)}>{approvedByText(props.row)}</Fact>
      <Show when={props.row.source_path}>
        {(path) => (
          <Fact label={t(I18N_KEYS.INSTR_ORIGIN_SOURCE)}>
            <code class={styles.mono}>{path()}</code>
          </Fact>
        )}
      </Show>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_SIZE)}>{size(props.row.text_bytes, language())}</Fact>
      <Fact label={t(I18N_KEYS.INSTR_ORIGIN_REVISION)}>
        {t(I18N_KEYS.INSTR_ORIGIN_REVISION_NOTE, {
          revision: count(props.row.revision, language()),
        })}
      </Fact>
    </>
  );
}

/** The facts of an instruction that are kept. There is no history to show. */
function Facts(props: { row: Instruction }) {
  return (
    <dl class={styles.facts}>
      <ChangeFacts row={props.row} />
      <StateFacts row={props.row} />
    </dl>
  );
}

/** The page "Origin" of an instruction (mock 57 a): who changed it last, when and why, in place of
 * a history, which CodeSkimr does not keep (decision of the product owner of 2026-11-30). */
export function Origin(props: { row: Instruction }) {
  return (
    <section aria-label={t(I18N_KEYS.INSTR_ORIGIN_TITLE, { title: props.row.title })}>
      <header class={styles.pageHead}>
        <div>
          <h1>{t(I18N_KEYS.INSTR_ORIGIN_TITLE, { title: props.row.title })}</h1>
          <p class={styles.sub}>{t(I18N_KEYS.INSTR_ORIGIN_SUBTITLE)}</p>
        </div>
        <button type="button" class={styles.secondary} onClick={backToReading}>
          {t(I18N_KEYS.INSTR_ORIGIN_BACK)}
        </button>
      </header>
      <Facts row={props.row} />
      <p class={styles.note}>{t(I18N_KEYS.INSTR_ORIGIN_NOTE)}</p>
    </section>
  );
}
