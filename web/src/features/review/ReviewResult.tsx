import { createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { Button } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { COPY, TONE } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { cx } from "../../shared/ui/cx";
import { Pill, type PillTone } from "../../shared/ui/Pill";
import { ReviewTaskDialog } from "../annotations/ReviewTaskDialog";
import type { Target } from "../annotations/types";
import { smallest } from "../explain/link";
import {
  COPY_GAP,
  LINE_BREAK,
  FACT_JOINER,
  MS_PER_SECOND,
  PROVIDER_KEY,
  RANGE_JOINER,
  SEVERITY,
  SEVERITY_KEY,
  type Severity,
} from "./consts";
import { ReviewCode } from "./ReviewCode";
import type { CodeLine, Finding, ReviewResult as Result, SentFile } from "./types";
import styles from "./Review.module.css";

/** The tone of the pill of a severity. */
const TONE_OF: Record<Severity, PillTone> = {
  [SEVERITY.high]: TONE.bad,
  [SEVERITY.medium]: TONE.warn,
  [SEVERITY.low]: TONE.neutral,
  [SEVERITY.note]: TONE.accent,
};

/** The lines that were sent for a finding: the code of the symbol, or for a unit the file the
 * finding names; a finding that names no sent file has none (ADR 0257 point 6). */
export function sentLinesOf(finding: Finding, result: Result): readonly CodeLine[] {
  const files = result.files ?? [];
  if (files.length === 0) {
    return result.code;
  }
  return files.find((file) => file.path === finding.file)?.code ?? [];
}

/** The first and the last line of a finding if they are a link into the sent text: the AI names
 * them, so a range outside the text, or without a number, has none (ADR 0257 point 6). */
export function rangeOf(finding: Finding, result: Result): [number, number] | null {
  const lines = sentLinesOf(finding, result);
  const first = lines[0]?.line;
  const last = lines[lines.length - 1]?.line;
  if (first === undefined || last === undefined) {
    return null;
  }
  const { first_line: from, last_line: to } = finding;
  const inside = from !== null && to !== null && from <= to && from >= first && to <= last;
  return inside ? [from, to] : null;
}

/** The lines of a finding as the text beside its title: "15–16", or "13" for one line. */
function rangeText(range: [number, number]): string {
  return range[0] === range[1] ? String(range[0]) : range.join(RANGE_JOINER);
}

/** The result as plain text for the clipboard (nothing is written to a file). */
export function resultText(result: Result): string {
  return result.findings
    .map((finding) => {
      const range = rangeOf(finding, result);
      const head = {
        severity: t(SEVERITY_KEY[finding.severity]),
        title:
          finding.file === null ? finding.title : [finding.title, finding.file].join(FACT_JOINER),
        lines: range === null ? "" : rangeText(range),
      };
      const title = t(
        range === null ? I18N_KEYS.REVIEW_COPY_HEAD : I18N_KEYS.REVIEW_COPY_HEAD_LINES,
        head,
      );
      return [title, finding.text].join(LINE_BREAK);
    })
    .join(COPY_GAP);
}

/** The line of facts above the result: the provider and model, the time, the tokens, the number of
 * findings (mock 113 B). */
function Summary(props: { result: Result }) {
  const parts = () => {
    const { result } = props;
    const seconds =
      result.finished_ms === null
        ? null
        : Math.max(0, Math.round((result.finished_ms - result.started_ms) / MS_PER_SECOND));
    return [
      seconds === null ? null : t(I18N_KEYS.REVIEW_SECONDS, { seconds }),
      result.tokens === null ? null : t(I18N_KEYS.REVIEW_TOKENS, { tokens: result.tokens }),
      t(I18N_KEYS.REVIEW_FINDINGS, { count: result.findings.length }),
    ].filter((part) => part !== null);
  };
  const provider = () => {
    const key = PROVIDER_KEY[props.result.provider];
    return [key === undefined ? props.result.provider : t(key), props.result.model].join(
      FACT_JOINER,
    );
  };
  return (
    <>
      <Pill tone={TONE.warn}>{t(I18N_KEYS.REVIEW_NOT_STORED)}</Pill>
      <Pill>{provider()}</Pill>
      <span class={styles.dim}>{parts().join(FACT_JOINER)}</span>
    </>
  );
}

/** The buttons of a finding: make a task of it, and mark its lines (only with a valid range). */
function FindingButtons(props: {
  range: [number, number] | null;
  onPick: () => void;
  onTask?: (() => void) | undefined;
}) {
  return (
    <div class={styles.row}>
      <Show when={props.onTask}>
        {(open) => (
          <Button
            small
            onClick={(event) => {
              event.stopPropagation();
              open()();
            }}
          >
            {t(I18N_KEYS.REVIEW_CREATE_TASK)}
          </Button>
        )}
      </Show>
      <Show when={props.range}>
        <Button small onClick={() => props.onPick()}>
          {t(I18N_KEYS.REVIEW_SHOW_LINES)}
        </Button>
      </Show>
    </div>
  );
}

/** One finding: severity, title, lines and text as plain text, and the button that marks its lines.
 * A finding without a valid range has no link and no button. */
function FindingCard(props: {
  finding: Finding;
  range: [number, number] | null;
  on: boolean;
  onPick: () => void;
  /** Opens the dialog that makes a task of the finding; absent where no symbol is known. */
  onTask?: () => void;
}) {
  return (
    <article
      class={cx(styles.finding, props.on && styles.findingOn)}
      aria-current={props.on ? true : undefined}
      onClick={() => props.range !== null && props.onPick()}
    >
      <div class={styles.findingHead}>
        <Pill tone={TONE_OF[props.finding.severity]} compact>
          {t(SEVERITY_KEY[props.finding.severity])}
        </Pill>
        <span class={styles.findingTitle}>{props.finding.title}</span>
        <Show when={props.range}>
          {(range) => <span class={styles.range}>{rangeText(range())}</span>}
        </Show>
      </div>
      <Show when={props.finding.file}>{(file) => <span class={styles.mono}>{file()}</span>}</Show>
      <p class={styles.findingText}>{props.finding.text}</p>
      <FindingButtons range={props.range} onPick={props.onPick} onTask={props.onTask} />
    </article>
  );
}

/** The code with the marked lines (mock 113 B, left). `lines` is the code of the symbol or of the
 * file that is shown; `ranges` hold only the findings of that code. */
function MarkedCode(props: {
  lines: readonly CodeLine[];
  ranges: ([number, number] | null)[];
  marked: [number, number] | null;
  onPick: (index: number | null) => void;
}) {
  return (
    <div class={styles.codeBox}>
      <ReviewCode
        lines={props.lines}
        links={{
          on: (line) => props.marked !== null && line >= props.marked[0] && line <= props.marked[1],
          head: () => false,
          pick: (line) => props.onPick(smallest(props.ranges, line, (range) => range)),
        }}
      />
    </div>
  );
}

/** The buttons above the result: copy as text and run again. */
function Toolbar(props: { result: Result; onAgain: () => void }) {
  const copier = createCopier();
  return (
    <div class={styles.row}>
      <Summary result={props.result} />
      <div class={cx(styles.row, styles.end)}>
        <Button onClick={() => copier.copy(resultText(props.result))}>
          {copier.state() === COPY.copied ? t(I18N_KEYS.REVIEW_COPIED) : t(I18N_KEYS.REVIEW_COPY)}
        </Button>
        <Button onClick={() => props.onAgain()}>{t(I18N_KEYS.REVIEW_AGAIN)}</Button>
      </div>
    </div>
  );
}

/** The dialog that makes a task of a finding (mock 114): only the task is stored, never the code
 * or the result of the review. */
function TaskDialog(props: {
  target?: Target | undefined;
  finding: Finding | null;
  onClose: () => void;
}) {
  const project = () => activeProject();
  return (
    <Show when={props.target !== undefined && props.finding !== null && project() !== null}>
      <ReviewTaskDialog
        project={project() as number}
        target={props.target as Target}
        finding={props.finding as Finding}
        onClose={props.onClose}
      />
    </Show>
  );
}

/** The findings on the right (mock 113 B). */
function FindingList(props: {
  result: Result;
  ranges: ([number, number] | null)[];
  picked: number | null;
  onPick: (index: number) => void;
  onTask?: (finding: Finding) => void;
}) {
  return (
    <Show
      when={props.result.findings.length > 0}
      fallback={<p class={styles.dim}>{t(I18N_KEYS.REVIEW_NO_FINDINGS)}</p>}
    >
      <div class={styles.findings}>
        <For each={props.result.findings}>
          {(finding, index) => (
            <FindingCard
              finding={finding}
              range={props.ranges[index()] ?? null}
              on={props.picked === index()}
              onPick={() => props.onPick(index())}
              {...(props.onTask === undefined ? {} : { onTask: () => props.onTask?.(finding) })}
            />
          )}
        </For>
      </div>
    </Show>
  );
}

/** Which file of a unit is shown: the one the user chose, else the first by path. */
function shownFileOf(result: Result, chosen: string | null): SentFile | null {
  const files = result.files ?? [];
  return files.find((file) => file.path === chosen) ?? files[0] ?? null;
}

/** The dropdown that chooses the file of a unit whose code is shown. */
function FilePick(props: {
  files: readonly SentFile[];
  value: string;
  onChange: (path: string) => void;
}) {
  return (
    <ChoiceSelect<string>
      label={t(I18N_KEYS.REVIEW_RESULT_FILE)}
      options={props.files.map((file) => ({ id: file.path, text: file.path }))}
      value={props.value}
      onChange={props.onChange}
    />
  );
}

/** What the result view holds: the finding that is marked, the file of a unit that is shown, and
 * the ranges that belong to the code on the screen. */
function useResultView(result: Result) {
  const [picked, setPicked] = createSignal<number | null>(null);
  const [chosen, setChosen] = createSignal<string | null>(null);
  const ranges = () => result.findings.map((finding) => rangeOf(finding, result));
  const file = () => shownFileOf(result, chosen());
  const lines = () => (file() === null ? result.code : (file()?.code ?? []));
  const here = () =>
    ranges().map((range, index) =>
      file() === null || result.findings[index]?.file === file()?.path ? range : null,
    );
  const marked = () => {
    const index = picked();
    return index === null ? null : (here()[index] ?? null);
  };
  const pick = (index: number | null) => {
    setPicked(index);
    const path = index === null ? null : (result.findings[index]?.file ?? null);
    if (path !== null && ranges()[index as number] !== null) {
      setChosen(path);
    }
  };
  return { picked, setChosen, ranges, file, lines, here, marked, pick };
}

/** The left column: the file of a unit to show, and the code with the marked lines. */
function CodeColumn(props: { result: Result; view: ReturnType<typeof useResultView> }) {
  return (
    <div class={styles.unit}>
      <Show when={props.view.file()}>
        {(current) => (
          <FilePick
            files={props.result.files ?? []}
            value={current().path}
            onChange={props.view.setChosen}
          />
        )}
      </Show>
      <MarkedCode
        lines={props.view.lines()}
        ranges={props.view.here()}
        marked={props.view.marked()}
        onPick={props.view.pick}
      />
    </div>
  );
}

/** The result (mock 113 B): the code with the marked lines on the left, the findings on the right.
 * A click on a finding marks its lines, a click on a line marks the finding with the fewest lines
 * that covers it. For a unit the code of one file is shown, chosen in a dropdown; a finding opens
 * its own file. "Run again" leads back to the preview. */
export function ReviewResultView(props: {
  result: Result;
  target?: Target | undefined;
  onAgain: () => void;
}) {
  const [taskFor, setTaskFor] = createSignal<Finding | null>(null);
  const view = useResultView(props.result);
  return (
    <>
      <Toolbar result={props.result} onAgain={props.onAgain} />
      <p class={styles.dim}>{t(I18N_KEYS.REVIEW_WARN)}</p>
      <div class={styles.grid}>
        <CodeColumn result={props.result} view={view} />
        <FindingList
          result={props.result}
          ranges={view.ranges()}
          picked={view.picked()}
          onPick={view.pick}
          {...(props.target === undefined ? {} : { onTask: setTaskFor })}
        />
      </div>
      <p class={styles.dim}>{t(I18N_KEYS.REVIEW_PICK_HINT)}</p>
      <TaskDialog target={props.target} finding={taskFor()} onClose={() => setTaskFor(null)} />
    </>
  );
}
