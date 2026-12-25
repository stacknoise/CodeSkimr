import { createEffect, For, on, onCleanup, Show, untrack } from "solid-js";
import { PROJECTS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Pill, type PillTone } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { PROJECT_TAB } from "../projects/consts";
import { count, stamp } from "../projects/format";
import { selectProject } from "../projects/page";
import {
  CC_PERCENT_SIGN,
  CC_PERCENT_UNIT,
  KNOWLEDGE_BUS_GOOD,
  KNOWLEDGE_COLUMNS,
  KNOWLEDGE_HINT,
  KNOWLEDGE_LIST_SEPARATOR,
  KNOWLEDGE_PART,
  KNOWLEDGE_STATE,
  KNOWLEDGE_TABLE_KEY,
  MS_PER_SECOND,
} from "./consts";
import {
  barParts,
  fetchKnowledge,
  knowledgeReadings,
  knowledgeRunning,
  startKnowledge,
} from "./knowledge";
import type { KnowledgeAnswer, KnowledgeModule } from "./types";
import styles from "./KnowledgeView.module.css";

const columns = createTableColumns(
  KNOWLEDGE_TABLE_KEY,
  KNOWLEDGE_COLUMNS.map((column) => column.id),
);

const HINT_TEXT = {
  [KNOWLEDGE_HINT.onlyOne]: I18N_KEYS.STATS_KN_HINT_ONLY_ONE,
  [KNOWLEDGE_HINT.tight]: I18N_KEYS.STATS_KN_HINT_TIGHT,
  [KNOWLEDGE_HINT.historyTooShort]: I18N_KEYS.STATS_KN_HINT_SHORT,
} as const;

const HINT_TONE: Record<string, PillTone> = {
  [KNOWLEDGE_HINT.onlyOne]: TONE.bad,
  [KNOWLEDGE_HINT.tight]: TONE.warn,
  [KNOWLEDGE_HINT.historyTooShort]: TONE.neutral,
};

export function busTone(factor: number): PillTone {
  if (factor >= KNOWLEDGE_BUS_GOOD) {
    return TONE.good;
  }
  return factor < KNOWLEDGE_BUS_GOOD - 1 ? TONE.bad : TONE.warn;
}

function openSettings(project: number): void {
  selectProject(project, PROJECT_TAB.git);
  navigate(PROJECTS_ROUTE.path);
}

/** The shares of the bar as text, for readers that do not see the colours. */
function shares(module: KnowledgeModule): string {
  const text = barParts(module)
    .map((one) => `${one.share}${CC_PERCENT_SIGN}`)
    .join(KNOWLEDGE_LIST_SEPARATOR);
  return t(I18N_KEYS.STATS_KN_BAR_LABEL, { shares: text });
}

/** The bar of a module: the share of each person by rank, the rest, and the lines of nobody. */
function Spread(props: { module: KnowledgeModule }) {
  return (
    <span class={styles.spread} role="img" aria-label={shares(props.module)}>
      <For each={barParts(props.module)}>
        {(one) => (
          <i
            class={cx(styles.part, styles[one.part])}
            style={{ width: `${one.share}${CC_PERCENT_UNIT}` }}
          />
        )}
      </For>
    </span>
  );
}

function Main(props: { module: KnowledgeModule }) {
  const first = () => props.module.persons.find((person) => person.who !== null);
  return (
    <Show when={first()} fallback={t(I18N_KEYS.STATS_KN_NO_MAIN)}>
      {(person) => (
        <span title={person().who ?? undefined}>
          {t(I18N_KEYS.STATS_KN_MAIN, { who: person().who ?? "", share: person().share })}
        </span>
      )}
    </Show>
  );
}

function Bus(props: { factor: number | null }) {
  return (
    <Show
      when={props.factor}
      fallback={<Pill tone={TONE.neutral}>{t(I18N_KEYS.STATS_KN_BUS_NONE)}</Pill>}
    >
      {(factor) => (
        <Pill tone={busTone(factor())}>{t(I18N_KEYS.STATS_KN_BUS, { count: factor() })}</Pill>
      )}
    </Show>
  );
}

function Row(props: { module: KnowledgeModule }) {
  const hint = () => props.module.hint;
  return (
    <tr>
      <td class={styles.name} title={props.module.name}>
        {props.module.name}
      </td>
      <td class={styles.num}>{count(props.module.lines, currentLanguage())}</td>
      <td>
        <Spread module={props.module} />
      </td>
      <td>
        <Main module={props.module} />
      </td>
      <td>
        <Bus factor={props.module.bus_factor} />
      </td>
      <td>
        <Show when={hint()}>
          {(kind) => <Pill tone={HINT_TONE[kind()] ?? TONE.neutral}>{t(HINT_TEXT[kind()])}</Pill>}
        </Show>
      </td>
    </tr>
  );
}

function Table(props: { modules: KnowledgeModule[] }) {
  return (
    <table class={styles.table} {...columns.attrs()} aria-label={t(I18N_KEYS.STATS_KN_TABLE_LABEL)}>
      <ColumnWidths columns={columns} />
      <thead>
        <SortHeads columns={columns} heads={KNOWLEDGE_COLUMNS} sort={null} onSort={() => {}} />
      </thead>
      <tbody>
        <For each={props.modules}>{(module) => <Row module={module} />}</For>
      </tbody>
    </table>
  );
}

function Legend() {
  const parts = [
    [KNOWLEDGE_PART.first, I18N_KEYS.STATS_KN_LEGEND_FIRST],
    [KNOWLEDGE_PART.second, I18N_KEYS.STATS_KN_LEGEND_SECOND],
    [KNOWLEDGE_PART.third, I18N_KEYS.STATS_KN_LEGEND_THIRD],
    [KNOWLEDGE_PART.rest, I18N_KEYS.STATS_KN_LEGEND_REST],
    [KNOWLEDGE_PART.nobody, I18N_KEYS.STATS_KN_LEGEND_NOBODY],
  ] as const;
  return (
    <div class={styles.card}>
      <div class={styles.label}>{t(I18N_KEYS.STATS_KN_LEGEND_TITLE)}</div>
      <ul class={styles.legend}>
        <For each={parts}>
          {([part, text]) => (
            <li>
              <i class={cx(styles.swatch, styles[part])} />
              {t(text)}
            </li>
          )}
        </For>
      </ul>
    </div>
  );
}

function Rules() {
  return (
    <div class={styles.card}>
      <div class={styles.label}>{t(I18N_KEYS.STATS_KN_RULES_TITLE)}</div>
      <p class={styles.note}>{t(I18N_KEYS.STATS_KN_RULES)}</p>
    </div>
  );
}

/** The notice about personal data, with the way to the setting that decides what is shown. */
function Privacy(props: { project: number }) {
  return (
    <NoticeBox
      class={styles.privacy}
      title={t(I18N_KEYS.STATS_KN_PRIVACY_TITLE)}
      text={t(I18N_KEYS.STATS_KN_PRIVACY)}
    >
      <Button onClick={() => openSettings(props.project)}>
        {t(I18N_KEYS.STATS_KN_CHANGE_DISPLAY)}
      </Button>
    </NoticeBox>
  );
}

function ReadButton(props: { project: number; again: boolean }) {
  const click = () => void startKnowledge(props.project);
  return (
    <PrimaryButton disabled={knowledgeRunning(props.project)} onClick={click}>
      {t(
        knowledgeRunning(props.project)
          ? I18N_KEYS.STATS_KN_RUNNING
          : props.again
            ? I18N_KEYS.STATS_KN_READ_AGAIN
            : I18N_KEYS.STATS_KN_READ,
      )}
    </PrimaryButton>
  );
}

function Status(props: { project: number; answer: KnowledgeAnswer }) {
  const when = () => stamp((props.answer.computed ?? 0) * MS_PER_SECOND, currentLanguage());
  return (
    <div class={styles.status}>
      <span>{t(I18N_KEYS.STATS_KN_COMPUTED, { when: when() })}</span>
      <Show when={props.answer.partial}>
        <Pill tone={TONE.warn}>
          {t(I18N_KEYS.STATS_KN_PARTIAL, { count: props.answer.files_left_out })}
        </Pill>
      </Show>
      <Show when={props.answer.old}>
        <Pill tone={TONE.warn}>{t(I18N_KEYS.STATS_KN_OLD)}</Pill>
      </Show>
      <ReadButton project={props.project} again={true} />
    </div>
  );
}

function Empty(props: { project: number; answer: KnowledgeAnswer }) {
  return (
    <Show
      when={props.answer.enabled}
      fallback={
        <div class={styles.empty}>
          <p>{t(I18N_KEYS.STATS_KN_OFF)}</p>
          <Button onClick={() => openSettings(props.project)}>
            {t(I18N_KEYS.STATS_KN_OPEN_SETTINGS)}
          </Button>
        </div>
      }
    >
      <div class={styles.empty}>
        <p>{t(I18N_KEYS.STATS_KN_NONE)}</p>
        <ReadButton project={props.project} again={false} />
      </div>
    </Show>
  );
}

/** Reloads the answer when a reading starts, ends or fails. A load that a newer one or the end of
 * the view has outrun is dropped, and a failed load keeps what is shown. */
function reloadWithReadings(project: () => number): void {
  createEffect(
    on(
      () => knowledgeReadings(project()),
      () => {
        const control = new AbortController();
        onCleanup(() => control.abort());
        untrack(() => {
          void fetchKnowledge(project(), control.signal, () => !control.signal.aborted).catch(
            () => undefined,
          );
        });
      },
      { defer: true },
    ),
  );
}

/** The knowledge distribution of a project (ADR 0263, mock 125): for each module how its lines are
 * spread over persons, the bus factor and a hint. Persons are named only as the project shows
 * authors, at most five for a module; there is no list of persons and no ranking of them. */
export function KnowledgeView(props: { project: number; answer: KnowledgeAnswer }) {
  reloadWithReadings(() => props.project);
  const ready = () => props.answer.enabled && props.answer.state === KNOWLEDGE_STATE.ready;
  return (
    <>
      <p class={styles.subtitle}>{t(I18N_KEYS.STATS_KN_SUBTITLE)}</p>
      <Privacy project={props.project} />
      <Show when={ready()} fallback={<Empty project={props.project} answer={props.answer} />}>
        <Status project={props.project} answer={props.answer} />
        <div class={styles.tableCard}>
          <Table modules={props.answer.modules} />
        </div>
        <div class={styles.cards}>
          <Rules />
          <Legend />
        </div>
      </Show>
    </>
  );
}
