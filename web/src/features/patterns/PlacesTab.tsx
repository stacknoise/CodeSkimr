import { createMemo, For, type JSX, type Resource, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { createTableColumns } from "../../shared/table/columns";
import { SortedHead } from "../../shared/table/SortedHead";
import { cx } from "../../shared/ui/cx";
import { Facts } from "../../shared/ui/Facts";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { showSymbolInExplorer } from "../change/jump";
import { splitName } from "../change/names";
import { failed } from "../explorer/failure";
import { count } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import { BareButton } from "../../shared/ui/Button";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { Select } from "../../shared/ui/Select";
import {
  ALL_PATTERNS,
  CERTAINTY,
  CERTAINTY_LABEL,
  LANGUAGE_JOIN,
  PLACE_COLUMN,
  PLACE_COLUMNS,
  PLACES_TABLE_KEY,
  ROLE_LABEL,
} from "./consts";
import { LESSONS } from "./lessons.generated";
import { panelWidth } from "./layout";
import {
  filterPlaces,
  patternFilter,
  pickedGroup,
  pickGroup,
  placesLanguage,
  placesSort,
  setPlacesLanguage,
  setPlacesSort,
} from "./patterns";
import { sortPlaces } from "./placesOrder";
import type { PatternPlace, PatternsAnswer } from "./types";
import styles from "./PatternsScreen.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  PLACES_TABLE_KEY,
  PLACE_COLUMNS.map((column) => column.id),
);

/** The name of a pattern as the lesson calls it; a pattern without a lesson keeps its id. */
export function patternName(id: string): string {
  const found = LESSONS.find((l) => l.id === id);
  return found === undefined ? id : t(found.title);
}

function roleName(role: string): string {
  const key = ROLE_LABEL[role];
  return key === undefined ? role : t(key);
}

function certaintyName(certainty: string): string {
  const key = CERTAINTY_LABEL[certainty];
  return key === undefined ? certainty : t(key);
}

/** The symbol of a place as the one link to the explorer; it is off while a scan runs, because the
 * list belongs to the scan before. */
function SymbolCell(props: { project: number; place: PatternPlace; running: boolean }) {
  return (
    <td title={props.place.qualified_name}>
      <BareButton
        class={styles.link}
        disabled={props.running}
        title={t(
          props.running ? I18N_KEYS.PATTERNS_PLACES_RUNNING : I18N_KEYS.PATTERNS_PLACES_OPEN,
          { name: props.place.qualified_name },
        )}
        onClick={() =>
          void showSymbolInExplorer(props.project, {
            id: props.place.symbol,
            name: props.place.qualified_name,
            kind: props.place.kind,
          })
        }
      >
        {splitName(props.place.qualified_name).short}
      </BareButton>
    </td>
  );
}

/** The row of one place. The symbol is the only link to the explorer; a press on the pattern picks
 * the place and shows its roles in the panel. */
function Row(props: { project: number; place: PatternPlace; running: boolean }) {
  const picked = () => pickedGroup() === props.place.group;
  return (
    <tr class={cx(picked() && styles.picked)}>
      <td>
        <BareButton
          class={styles.link}
          aria-pressed={picked()}
          title={t(I18N_KEYS.PATTERNS_PLACES_PICK)}
          onClick={() => pickGroup(props.place.group)}
        >
          {patternName(props.place.pattern)}
        </BareButton>
      </td>
      <SymbolCell project={props.project} place={props.place} running={props.running} />
      <td class={styles.path} title={props.place.path}>
        {props.place.path}
      </td>
      <td>{roleName(props.place.role)}</td>
      <td>
        <span
          class={cx(styles.chip, props.place.certainty === CERTAINTY.certain && styles.certain)}
        >
          {certaintyName(props.place.certainty)}
        </span>
        <Show when={props.place.experimental}>
          <span class={styles.chip} title={t(I18N_KEYS.PATTERNS_EXPERIMENTAL_TITLE)}>
            {t(I18N_KEYS.PATTERNS_EXPERIMENTAL)}
          </span>
        </Show>
      </td>
    </tr>
  );
}

function Table(props: { project: number; places: readonly PatternPlace[]; running: boolean }) {
  const sort = placesSort;
  const setSort = setPlacesSort;
  bindSortToAddress(PLACES_TABLE_KEY, sort, setSort);
  const sorted = createMemo(() => sortPlaces(props.places, currentLanguage(), sort(), patternName));
  return (
    <div class={styles.wrap}>
      <table class={styles.table} {...columns.attrs()}>
        <SortedHead columns={columns} heads={PLACE_COLUMNS} order={{ sort, setSort }} />
        <tbody>
          <For each={sorted()}>
            {(place) => <Row project={props.project} place={place} running={props.running} />}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The roles of the picked place: every symbol that takes part, with its role. It is a column of
 * its own over the full height, with the facts in rows like the side panel of the explorer. */
function Panel(props: { places: readonly PatternPlace[] }) {
  const group = () => props.places.filter((place) => place.group === pickedGroup());
  const items = () =>
    group().map((place) => ({
      label: roleName(place.role),
      value: <span title={place.qualified_name}>{splitName(place.qualified_name).short}</span>,
    }));
  return (
    <SidePanel pane={panelWidth} label={t(I18N_KEYS.PATTERNS_PANEL_TITLE)}>
      <SidePanelHead title={t(I18N_KEYS.PATTERNS_PANEL_TITLE)} />
      <Show
        when={group().length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.PATTERNS_PANEL_NONE)}</p>}
      >
        <Facts items={items()} />
      </Show>
    </SidePanel>
  );
}

/** The filter on one pattern, the patterns in the alphabetical order of their names. */
function Filter(props: { places: readonly PatternPlace[] }) {
  const ids = () => sortedOptions([...new Set(props.places.map((p) => p.pattern))], patternName);
  return (
    <label class={styles.filter}>
      {t(I18N_KEYS.PATTERNS_PLACES_FILTER)}
      <Select value={patternFilter()} onChange={(event) => filterPlaces(event.currentTarget.value)}>
        <option value={ALL_PATTERNS}>{t(I18N_KEYS.PATTERNS_PLACES_FILTER_ALL)}</option>
        <For each={ids()}>{(id) => <option value={id}>{patternName(id)}</option>}</For>
      </Select>
    </label>
  );
}

/** The choice of the language the places are cut to. */
function PlacesLanguage(props: { row: ProjectRow }) {
  return (
    <LanguageSelect
      languages={props.row.languages.map((info) => info.language)}
      value={placesLanguage()}
      onChange={setPlacesLanguage}
    />
  );
}

/** What the search could not do: the languages it does not judge and the places it left out. */
function Notes(props: { notJudged: readonly string[]; leftOut: number }) {
  return (
    <>
      <Show when={props.notJudged.length > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.PATTERNS_PLACES_NOT_JUDGED, {
            languages: props.notJudged.join(LANGUAGE_JOIN),
          })}
        </p>
      </Show>
      <Show when={props.leftOut > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.PATTERNS_PLACES_TRUNCATED, {
            count: count(props.leftOut, currentLanguage()),
          })}
        </p>
      </Show>
    </>
  );
}

/** The states of the answer: the failure, the loading note, the empty note and the list. */
function Results(props: {
  row: ProjectRow;
  answer: Resource<PatternsAnswer | undefined>;
  all: readonly PatternPlace[];
  shown: readonly PatternPlace[];
}) {
  const answer = props.answer;
  return (
    <>
      <Show when={answer.error}>
        {(error) => (
          <NoticeBox alert text={t(I18N_KEYS.PATTERNS_PLACES_FAILED)} code={failed(error()).code} />
        )}
      </Show>
      <Show when={answer.loading && answer.latest === undefined}>
        <p class={styles.note}>{t(I18N_KEYS.PATTERNS_PLACES_LOADING)}</p>
      </Show>
      <Show when={!answer.loading && !answer.error && props.all.length === 0}>
        <p class={styles.note}>{t(I18N_KEYS.PATTERNS_PLACES_NONE)}</p>
      </Show>
      <div class={styles.filters}>
        <Show when={props.all.length > 0}>
          <Filter places={props.all} />
        </Show>
        <PlacesLanguage row={props.row} />
      </div>
      <Show when={props.all.length > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.PATTERNS_PLACES_COUNT, { count: props.shown.length })}
        </p>
        <Table project={props.row.id} places={props.shown} running={props.row.running} />
      </Show>
    </>
  );
}

/** The tab "Patterns in the project" (ADR 0152, mock 69 D): the places that the newest scan
 * shows, a table that sorts by every column, and the roles of the picked place beside it. */
export function PlacesTab(props: {
  row: ProjectRow;
  answer: Resource<PatternsAnswer | undefined>;
  /** The head of the page, which stands above the list in the left part. */
  head: JSX.Element;
}) {
  const answer = props.answer;
  const all = () => (answer.error ? [] : (answer.latest?.places ?? []));
  const shown = () =>
    all().filter((p) => patternFilter() === ALL_PATTERNS || p.pattern === patternFilter());
  return (
    <div class={styles.places}>
      <div class={styles.placesMain}>
        {props.head}
        <p class={styles.note}>{t(I18N_KEYS.PATTERNS_PLACES_HINT)}</p>
        <Results row={props.row} answer={answer} all={all()} shown={shown()} />
        <Notes notJudged={answer.latest?.not_judged ?? []} leftOut={answer.latest?.left_out ?? 0} />
      </div>
      <Panel places={all()} />
    </div>
  );
}
