import { createEffect, createMemo, createSignal, For, on, onCleanup, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { runCommand } from "../../shared/api/commands";
import { createTableColumns } from "../../shared/table/columns";
import { bindSortToAddress } from "../../shared/table/addressSort";
import { SortedTable } from "../../shared/table/SortedTable";
import { sortedBy, type SortState } from "../../shared/table/sort";
import { Button } from "../../shared/ui/Button";
import { CheckboxLabel } from "../../shared/ui/CheckboxLabel";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { failed, type Failure } from "../explorer/failure";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { ReviewCode } from "./ReviewCode";
import { PROVIDER_KEY, REVIEW_COMMAND } from "./consts";
import { loadReviewPreview, reviewFocus, reviewPreview, reviewPreviewing } from "./review";
import type { CodeLine, ReviewFile, ReviewPreview } from "./types";
import {
  confirmUnit,
  resetReviewUnit,
  reviewUnitSelection,
  selectUnitFiles,
  setReviewUnitBlocked,
  setReviewUnitChoice,
  unitState,
} from "./unit";
import {
  BAR_FULL,
  FILE_STATUS,
  LEFT_OUT_REASON,
  PERCENT,
  UNIT_COLUMN,
  UNIT_COLUMNS,
  UNIT_HEADS,
  UNIT_SORT,
  UNIT_TABLE_KEY,
} from "./unitConsts";
import styles from "./Review.module.css";

const columns = createTableColumns(UNIT_TABLE_KEY, UNIT_COLUMNS, true);
const [sort, setSort] = createSignal<SortState | null>(UNIT_SORT);

/** The value of a file in a column, for the sort. */
function valueOf(file: ReviewFile, column: string): string | number {
  switch (column) {
    case UNIT_COLUMN.lines:
      return file.lines;
    case UNIT_COLUMN.status:
      return file.status;
    default:
      return file.path;
  }
}

/** The reason a file is left out or off, as a mark. */
function FileMark(props: { file: ReviewFile }) {
  return (
    <Show when={props.file.status !== FILE_STATUS.included}>
      <Pill tone={props.file.status === FILE_STATUS.leftOut ? TONE.bad : TONE.warn} compact>
        {props.file.status === FILE_STATUS.generated
          ? t(I18N_KEYS.REVIEW_UNIT_GENERATED)
          : t(
              props.file.reason === LEFT_OUT_REASON.content
                ? I18N_KEYS.REVIEW_UNIT_LEFT_OUT_CONTENT
                : I18N_KEYS.REVIEW_UNIT_LEFT_OUT_NAME,
            )}
      </Pill>
    </Show>
  );
}

/** One row: the tick, the relative path, the lines, the mark and the button that shows the text. */
function Row(props: {
  file: ReviewFile;
  ticked: boolean;
  onTick: (on: boolean) => void;
  onView: () => void;
}) {
  const fixed = () => props.file.status === FILE_STATUS.leftOut;
  return (
    <tr>
      <td title={props.file.path}>
        <label class={styles.fileLabel}>
          <input
            type="checkbox"
            checked={props.ticked}
            disabled={fixed()}
            aria-label={props.file.path}
            onChange={(event) => props.onTick(event.currentTarget.checked)}
          />
          <span class={styles.mono}>{props.file.path}</span>
        </label>
      </td>
      <td>{props.file.lines.toLocaleString(currentLanguage())}</td>
      <td>
        <FileMark file={props.file} />
      </td>
      <td>
        <Show when={!fixed()}>
          <Button onClick={() => props.onView()}>{t(I18N_KEYS.REVIEW_UNIT_VIEW)}</Button>
        </Show>
      </td>
    </tr>
  );
}

/** The exact text of one file as it is sent (`view_file` of the preview). */
function Viewed(props: { path: string; lines: readonly CodeLine[]; onClose: () => void }) {
  return (
    <div class={styles.viewed}>
      <div class={styles.head}>
        <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_UNIT_VIEWING, { path: props.path })}</h4>
        <Button onClick={() => props.onClose()}>{t(I18N_KEYS.REVIEW_UNIT_VIEW_CLOSE)}</Button>
      </div>
      <ReviewCode lines={props.lines} />
    </div>
  );
}

/** The size of what is sent as a bar against the limit (mock 116 A). */
function SizeBar(props: { preview: ReviewPreview; over: boolean }) {
  const percent = () => Math.round((props.preview.chars / props.preview.max_chars) * PERCENT);
  return (
    <>
      <div
        class={styles.bar}
        role="progressbar"
        aria-valuenow={percent()}
        aria-valuemin={0}
        aria-valuemax={PERCENT}
      >
        <div
          class={props.over ? styles.barOver : styles.barFill}
          style={{ width: `${Math.min(percent(), BAR_FULL)}%` }}
        />
      </div>
      <p class={props.over ? styles.warnText : styles.dim}>
        {t(props.over ? I18N_KEYS.REVIEW_UNIT_OVER : I18N_KEYS.REVIEW_UNIT_BAR_NOTE, {
          percent: percent(),
          chars: props.preview.chars,
          max: props.preview.max_chars,
        })}
      </p>
    </>
  );
}

/** The choice of files of a module or a namespace on the start page (ADR 0257 point 3, mock 116 A):
 * the files with ticks, the size against the limit, the exact text per file and the confirmation
 * that the code of these files is sent. The ticks go to the server as ids of its own list. */
export function ReviewUnit(props: { project: number; symbol: number }) {
  bindSortToAddress(UNIT_TABLE_KEY, sort, setSort, UNIT_SORT);
  const [viewed, setViewed] = createSignal<{ path: string; lines: CodeLine[] } | null>(null);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const preview = () => {
    const read = reviewPreview();
    return read?.symbol === props.symbol && read.unit === true ? read : null;
  };
  const files = () => preview()?.files ?? [];
  const chosen = createMemo(
    () => reviewUnitSelection(props.symbol) ?? files().filter((f) => f.selected).map((f) => f.id),
  );
  const over = () => {
    const read = preview();
    return read !== null && read.chars > read.max_chars;
  };
  const count = () => preview()?.confirm_needed_files ?? chosen().length;
  const confirmed = () => unitState(props.symbol).confirmed;
  const provider = () => {
    const key = PROVIDER_KEY[preview()?.provider ?? ""];
    return key === undefined ? (preview()?.provider ?? "") : t(key);
  };

  createEffect(() => {
    if (preview() === null) {
      setReviewUnitChoice(null);
      setReviewUnitBlocked(false);
      return;
    }
    setReviewUnitChoice({ files: [...chosen()], confirm_files: confirmed() ? count() : 0 });
    setReviewUnitBlocked(!confirmed() || chosen().length === 0 || over());
  });
  createEffect(on(() => props.symbol, () => setViewed(null), { defer: true }));
  onCleanup(resetReviewUnit);

  function tick(file: ReviewFile, on: boolean): void {
    const rest = chosen().filter((id) => id !== file.id);
    selectUnitFiles(props.symbol, on ? [...rest, file.id] : rest);
    void loadReviewPreview(props.project, props.symbol);
  }

  async function view(file: ReviewFile): Promise<void> {
    setFailure(null);
    try {
      const read = await runCommand<{ file_text?: CodeLine[] }>(REVIEW_COMMAND.preview, {
        project: props.project,
        symbol: props.symbol,
        focus: reviewFocus(),
        answer_language: currentLanguage(),
        files: chosen(),
        view_file: file.id,
      });
      setViewed({ path: file.path, lines: read.file_text ?? [] });
    } catch (error) {
      setFailure(failed(error));
    }
  }

  return (
    <Show when={preview()}>
      {(read) => (
        <div class={styles.unit}>
          <p class={styles.warning}>
            <strong>{t(I18N_KEYS.REVIEW_UNIT_WARNING_TITLE)}</strong>{" "}
            {t(I18N_KEYS.REVIEW_UNIT_WARNING, { provider: provider() })}
          </p>
          <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_UNIT_FILES, { count: files().length })}</h4>
          <SortedTable
            class={styles.fileTable}
            columns={columns}
            heads={UNIT_HEADS}
            sort={sort()}
            onSort={setSort}
          >
            <For each={sortedBy(files(), sort(), valueOf, currentLanguage())}>
              {(file) => (
                <Row
                  file={file}
                  ticked={chosen().includes(file.id)}
                  onTick={(on) => tick(file, on)}
                  onView={() => void view(file)}
                />
              )}
            </For>
          </SortedTable>
          <LoadFailure failure={failure()} fallback={I18N_KEYS.REVIEW_FAILED} />
          <Show when={viewed()}>
            {(text) => (
              <Viewed path={text().path} lines={text().lines} onClose={() => setViewed(null)} />
            )}
          </Show>
          <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_UNIT_SCOPE)}</h4>
          <SizeBar preview={read()} over={over()} />
          <Show when={chosen().length === 0}>
            <p class={styles.warnText}>{t(I18N_KEYS.REVIEW_UNIT_NONE)}</p>
          </Show>
          <CheckboxLabel
            class={styles.confirm}
            checked={confirmed()}
            onChange={(on) => confirmUnit(props.symbol, on)}
          >
            <span>{t(I18N_KEYS.REVIEW_UNIT_CONFIRM, { count: count(), provider: provider() })}</span>
          </CheckboxLabel>
          <Show when={reviewPreviewing()}>
            <p class={styles.dim}>{t(I18N_KEYS.REVIEW_UNIT_UPDATING)}</p>
          </Show>
        </div>
      )}
    </Show>
  );
}
