import { createMemo, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { isCritical, RowMarks } from "../annotations/RowMarks";
import { Icon } from "../../shared/ui/Icon";
import { InstructionDot } from "../instructions/Dot";
import {
  CARET,
  ICON_COLLAPSE,
  ICON_LOCATE,
  LAYER_TONES,
  NOT_FOUND,
  ROLE,
  ROW,
  ROW_HEIGHT_PX,
  ROW_ID_PREFIX,
  TRUE,
} from "./consts";
import {
  collapseAll,
  currentMember,
  currentType,
  explorerMarks,
  setTreeFilter,
  showOverview,
  setTreeScroll,
  treeFilter,
  treeScroll,
} from "./explorer";
import { countWidth, languagesWidth, treeWidth } from "./layout";
import { PIXEL_UNIT } from "../../shared/table/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { languageName } from "../projects/format";
import { BareButton, Button } from "../../shared/ui/Button";
import { LANGUAGE_SHORT, TREE_COUNT_VAR, TREE_LANGUAGES_VAR } from "./consts";
import { isBelow } from "./liveOutline";
import { LanguageChip } from "../../shared/ui/LanguageChip";
import { KindBadge } from "./KindBadge";
import { onTreeKey } from "./keys";
import { indent, siblingPlaces, type Place, type TreeRow } from "./tree";
import { useWindow } from "./useWindow";
import styles from "./TreePane.module.css";
import live from "../../shared/live/live.module.css";
import { MARK } from "../../shared/live/consts";
import { TextInput } from "../../shared/ui/TextInput";

/** Whether a row is the selected one: a member row by member, a type row by its type. */
function selected(row: TreeRow): boolean {
  if (row.kind === ROW.member) {
    return row.member === currentMember();
  }
  const ownsType = row.kind === ROW.type || (row.kind === ROW.namespace && row.type !== null);
  return ownsType && row.type === currentType() && currentMember() === null;
}

/** The class of the mark that the last scan left on a row (ADR 0275): a removed type, or the mark of
 * its qualified name. */
function markClass(row: TreeRow): string | undefined {
  if (row.removed === true) {
    return live[MARK.removed];
  }
  const mark = row.target === null ? undefined : explorerMarks.of(row.target.name);
  return mark === undefined ? undefined : live[mark];
}

/** The name of the mark of a row, for the tests and for anything that reads the marks from outside. */
function markName(row: TreeRow): string | undefined {
  return row.removed === true
    ? MARK.removed
    : row.target === null
      ? undefined
      : explorerMarks.of(row.target.name);
}

/** Whether a folded row hides something the last scan changed: a mark on a name at or below the
 * names it holds. Then a dot shows it; nothing opens by itself. */
function hidesChange(row: TreeRow): boolean {
  return (
    row.expandable &&
    !row.open &&
    row.within.some((name) => explorerMarks.keys().some((key) => isBelow(key, name)))
  );
}

/** What the tree reports to the screen. */
export interface TreeActions {
  /** A click, `Enter` or `Space` on a row. */
  onActivate: (row: TreeRow) => void;
  /** The caret, `Right` and `Left`: open or close a row, nothing else. */
  onToggle: (row: TreeRow) => void;
  onCursor: (key: string) => void;
  onReveal: () => void;
}

function Dot(props: { index: number | null }) {
  const tone = () => `layer${Math.min((props.index ?? 0) + 1, LAYER_TONES)}`;
  return <span class={cx(styles.dot, styles[tone()])} aria-hidden={true} />;
}

function Caret(props: { row: TreeRow; onToggle: (row: TreeRow) => void }) {
  return (
    <span
      class={styles.caret}
      aria-hidden={true}
      onClick={(event) => {
        event.stopPropagation();
        if (props.row.expandable) {
          props.onToggle(props.row);
        }
      }}
    >
      {props.row.expandable ? (props.row.open ? CARET.open : CARET.closed) : ""}
    </span>
  );
}

/** The short names of the languages of a row: the languages below a layer or namespace, or the
 * language of a type row; the title has the full names. */
function LanguageTag(props: { row: TreeRow }) {
  const ids = () => (props.row.languages.length > 0 ? props.row.languages : [props.row.language]);
  return (
    <For each={ids().filter((id): id is string => id !== null)}>
      {(id) => (
        <LanguageChip id={id} class={styles.language ?? ""} title={languageName(id)}>
          {LANGUAGE_SHORT[id] ?? id}
        </LanguageChip>
      )}
    </For>
  );
}

/** What a row says: the dot of a layer or the badge of a kind, the name, the language,
 * the marks of the annotations and the count at the right edge, and the signature of a member as tooltip of its name. In a narrow tree the
 * language and the marks give way first, whole, and the name stays readable. */
function RowContent(props: { row: TreeRow }) {
  const row = () => props.row;
  return (
    <>
      <Show when={row().layerIndex !== null}>
        <Dot index={row().layerIndex} />
      </Show>
      <Show when={row().symbolKind}>{(kind) => <KindBadge kind={kind()} />}</Show>
      <span class={styles.label} title={row().signature}>
        {row().label}
      </span>
      <Show when={row().description}>
        {(text) => (
          <span class={styles.description} title={text()}>
            {text()}
          </span>
        )}
      </Show>
      <span class={styles.tail}>
        <LanguageTag row={row()} />
        <InstructionDot row={row().target} />
        <RowMarks
          target={row().target}
          scope={row().scope}
          names={row().names}
          within={row().within}
          folded={row().expandable && !row().open}
        />
      </span>
      <span class={styles.meta}>{row().meta}</span>
    </>
  );
}

/** The dot of a folded row that hides a change of the last scan. */
function ChangeDot(props: { row: TreeRow }) {
  return (
    <Show when={hidesChange(props.row)}>
      <span class={styles.changeDot} data-change-dot aria-hidden={true} />
    </Show>
  );
}

/** A click on a row: the user has seen what the scan changed there, so its mark goes. */
function activate(row: TreeRow, actions: TreeActions): void {
  explorerMarks.seen(row.target?.name ?? "");
  actions.onActivate(row);
}

function Item(props: {
  row: TreeRow;
  place: Place | undefined;
  index: number;
  cursor: boolean;
  actions: TreeActions;
}) {
  const row = () => props.row;
  return (
    <div
      id={`${ROW_ID_PREFIX}${props.index}`}
      role={ROLE.item}
      class={cx(
        styles.row,
        selected(row()) && styles.selected,
        props.cursor && styles.cursor,
        row().kind === ROW.layer && styles.layer,
        row().kind === ROW.group && styles.group,
        isCritical(row().target) && styles.critical,
        markClass(row()),
      )}
      style={{
        top: `${props.index * ROW_HEIGHT_PX}px`,
        "padding-left": `${indent(row().depth)}px`,
      }}
      data-mark={markName(row())}
      aria-level={row().depth + 1}
      aria-setsize={props.place?.size}
      aria-posinset={props.place?.position}
      aria-description={row().signature}
      aria-selected={selected(row()) ? TRUE : undefined}
      aria-expanded={row().expandable ? row().open : undefined}
      onClick={() => activate(row(), props.actions)}
    >
      <ChangeDot row={row()} />
      <Caret row={row()} onToggle={props.actions.onToggle} />
      <RowContent row={row()} />
    </div>
  );
}

function Tools(props: { onReveal: () => void }) {
  return (
    <div class={styles.tools}>
      <TextInput
        class={styles.filter}
        value={treeFilter()}
        placeholder={t(I18N_KEYS.EXPLORER_FILTER_TREE)}
        aria-label={t(I18N_KEYS.EXPLORER_FILTER_TREE)}
        onInput={(event) => setTreeFilter(event.currentTarget.value)}
        spellcheck={false}
      />
      <Button
        icon
        title={t(I18N_KEYS.EXPLORER_COLLAPSE_ALL)}
        aria-label={t(I18N_KEYS.EXPLORER_COLLAPSE_ALL)}
        onClick={collapseAll}
      >
        <Icon name={ICON_COLLAPSE} />
      </Button>
      <Button
        icon
        title={t(I18N_KEYS.EXPLORER_REVEAL_SELECTION)}
        aria-label={t(I18N_KEYS.EXPLORER_REVEAL_SELECTION)}
        onClick={props.onReveal}
      >
        <Icon name={ICON_LOCATE} />
      </Button>
    </div>
  );
}

/** The fixed entry above the tree: it takes the selection away and shows the overview. It is the
 * highlighted one while nothing is selected. */
function OverviewEntry() {
  const here = () => currentType() === null;
  return (
    <BareButton
      class={cx(styles.overviewEntry, here() && styles.selected)}
      title={t(I18N_KEYS.EXPLORER_OVERVIEW_ENTRY_TIP)}
      aria-current={here() ? TRUE : undefined}
      onClick={showOverview}
    >
      {t(I18N_KEYS.EXPLORER_OVERVIEW_ENTRY)}
    </BareButton>
  );
}

/** The head of the two columns at the right edge. Each handle changes the width of the column on
 * its right (a double click goes back to the first width); the widths are remembered. */
function ColumnHead() {
  return (
    <div class={styles.head}>
      <span class={styles.headName} />
      <Splitter pane={languagesWidth} orientation={ORIENTATION.vertical} side={SIDE.after} />
      <span class={cx(styles.headCell, styles.headLanguages)}>
        {t(I18N_KEYS.EXPLORER_TREE_COLUMN_LANGUAGES)}
      </span>
      <Splitter pane={countWidth} orientation={ORIENTATION.vertical} side={SIDE.after} />
      <span class={styles.headCell}>{t(I18N_KEYS.EXPLORER_TREE_COLUMN_COUNT)}</span>
    </div>
  );
}

/** The tall window that holds the rows in view. */
function Window(props: {
  view: ReturnType<typeof useWindow<TreeRow>>;
  places: ReturnType<typeof siblingPlaces>;
  cursorIndex: number;
  actions: TreeActions;
}) {
  return (
    <div class={styles.window} style={{ height: `${props.view.total()}px` }}>
      <For each={props.view.visible()}>
        {(place) => (
          <Item
            row={place.item}
            place={props.places[place.index]}
            index={place.index}
            cursor={place.index === props.cursorIndex}
            actions={props.actions}
          />
        )}
      </For>
    </div>
  );
}

/** The width of the pane and, as custom properties, the widths of its two columns. */
function paneStyle() {
  return {
    width: `${treeWidth.size()}${PIXEL_UNIT}`,
    [TREE_LANGUAGES_VAR]: `${languagesWidth.size()}${PIXEL_UNIT}`,
    [TREE_COUNT_VAR]: `${countWidth.size()}${PIXEL_UNIT}`,
  };
}

/** The left column: filter, the two buttons and the tree (mock 2). The tree draws only the rows
 * in view (blueprint 15.5) and is one tab stop; its cursor moves with the arrow keys. */
export function TreePane(props: {
  rows: TreeRow[];
  cursor: string | null;
  actions: TreeActions;
  note: string | null;
}) {
  const cursorIndex = createMemo(() => props.rows.findIndex((row) => row.key === props.cursor));
  const view = useWindow(() => props.rows, cursorIndex, treeScroll());
  const places = createMemo(() => siblingPlaces(props.rows));
  return (
    <section
      class={styles.pane}
      style={paneStyle()}
      aria-label={t(I18N_KEYS.EXPLORER_STRUCTURE_LABEL)}
    >
      <Tools onReveal={props.actions.onReveal} />
      <OverviewEntry />
      <Show when={props.note}>{(note) => <p class={styles.note}>{note()}</p>}</Show>
      <ColumnHead />
      <div
        ref={view.attach}
        class={styles.rows}
        role={ROLE.tree}
        tabindex={0}
        aria-label={t(I18N_KEYS.EXPLORER_STRUCTURE_LABEL)}
        aria-activedescendant={
          cursorIndex() === NOT_FOUND ? undefined : `${ROW_ID_PREFIX}${cursorIndex()}`
        }
        onScroll={(event) => {
          view.onScroll(event);
          setTreeScroll(event.currentTarget.scrollTop);
        }}
        onKeyDown={(event) => onTreeKey(event, props.rows, cursorIndex(), props.actions)}
      >
        <Window view={view} places={places()} cursorIndex={cursorIndex()} actions={props.actions} />
      </div>
    </section>
  );
}
