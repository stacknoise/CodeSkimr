import { createEffect, For, type JSX, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Code } from "../../shared/code/Code";
import { ColumnHead } from "./ColumnHead";
import { crossShown, hasCross, setCrossShown, withoutHidden } from "./crossBridges";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { gridColumns, hitLayout, shownColumns } from "./columns";
import { HiddenBand } from "../../shared/table/ColumnsMenu";
import { hitsHeight } from "./layout";
import { Pill } from "../../shared/ui/Pill";
import { TONE as PILL_TONE } from "../../shared/ui/consts";
import { cx } from "../../shared/ui/cx";
import {
  HIT_COLUMN_ID,
  HIT_LIST_ATTRIBUTE,
  HIT_ROW_ATTRIBUTE,
  KEY,
  NO_HIT,
  LEVEL2_UNAVAILABLE,
  SCROLL_NEAREST,
  REF,
  ROLE,
  STATE,
  TRUE,
} from "./consts";
import {
  bridgeTotal,
  countKinds,
  listedPlace,
  placeKey,
  shortName,
  splitAt,
  stateOf,
} from "./hits";
import { kindText, location, STATE_LABEL } from "./hitText";
import {
  certaintyChoice,
  hitCode,
  hitFilter,
  selectedHit,
  setHitFilter,
  setSelectedHit,
} from "./usages";
import { PreliminaryChip } from "../../shared/certainty/CertaintyFilter";
import { hiddenByFilter, type CertaintyCounts } from "../../shared/certainty/filter";
import { splitName } from "../change/names";
import { ExplorerLink } from "../explorer/ExplorerLink";
import type { BridgeHit, Hit, Place, UsagesAnswer } from "./types";
import styles from "./HitList.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** The code line of a hit with the used symbol marked and the code in the syntax colours of its
 * file; empty while the code is not there. */
function CodeText(props: { hit: Hit }) {
  const text = () => hitCode().get(placeKey(props.hit.path, props.hit.line)) ?? "";
  const mark = () => {
    const parts = splitAt(text(), shortName(props.hit.to));
    return parts.word === ""
      ? undefined
      : { start: parts.before.length, end: parts.before.length + parts.word.length };
  };
  return (
    <Code
      path={props.hit.path}
      text={text()}
      class={styles.code}
      title={text()}
      mark={mark()}
      markClass={styles.mark}
    />
  );
}

/** The cell with the symbol of a row: its short name as the jump into the explorer and the place
 * it lives in, small and grey after it. */
function Where(props: { place: Place; project?: number | undefined }) {
  const where = () => splitName(props.place.qualified_name);
  return (
    <span class={styles.where} title={props.place.qualified_name}>
      <ExplorerLink place={props.place} project={props.project}>
        {where().short}
      </ExplorerLink>
      <Show when={where().owner !== ""}>
        <span class={styles.owner}>{where().owner}</span>
      </Show>
    </span>
  );
}

/** The cells of a hit row by column id; the row shows the ones the user chose in their order. */
function hitCells(hit: Hit, place: Place): Record<string, () => JSX.Element> {
  const state = stateOf(hit);
  return {
    [HIT_COLUMN_ID.kind]: () => (
      <span class={cx(styles.kind, hit.kind === REF.test && styles.test)}>{kindText(hit)}</span>
    ),
    [HIT_COLUMN_ID.where]: () => <Where place={{ ...place, line: hit.line }} />,
    [HIT_COLUMN_ID.code]: () => <CodeText hit={hit} />,
    [HIT_COLUMN_ID.place]: () => <span class={styles.place}>{location(hit)}</span>,
    [HIT_COLUMN_ID.state]: () => (
      <span
        class={cx(styles.state, styles[state])}
        title={state === STATE.unchecked ? t(I18N_KEYS.USAGES_UNCHECKED_TIP) : undefined}
      >
        {t(STATE_LABEL[state])}
      </span>
    ),
  };
}

function Row(props: { hit: Hit; place: Place; index: number }) {
  const cells = () => hitCells(props.hit, props.place);
  let row: HTMLDivElement | undefined;
  createEffect(() => {
    if (selectedHit() === props.index) {
      row?.scrollIntoView?.(SCROLL_NEAREST);
    }
  });
  return (
    <div
      ref={row}
      {...{ [HIT_ROW_ATTRIBUTE]: TRUE }}
      class={cx(styles.hit, selectedHit() === props.index && styles.selected)}
      aria-current={selectedHit() === props.index ? TRUE : undefined}
      style={{ "grid-template-columns": gridColumns() }}
      onClick={() => setSelectedHit(props.index)}
    >
      <For each={shownColumns()}>{(column) => cells()[column.id]?.()}</For>
    </div>
  );
}

/** One symbol that uses the focus over a bridge rule: no code line and no verification, the rule and
 * its contract stand where the code stands. */
function BridgeRow(props: { link: BridgeHit }) {
  const cells: Record<string, () => JSX.Element> = {
    [HIT_COLUMN_ID.kind]: () => (
      <span class={cx(styles.kind, styles.bridge)}>
        {t(I18N_KEYS.USAGES_BRIDGE_KIND)}
        <Show when={props.link.project}>
          {(sub) => (
            <span
              class={styles.owner}
              title={t(I18N_KEYS.USAGES_BRIDGE_SUB_TIP, { name: sub().name })}
            >
              {t(I18N_KEYS.USAGES_BRIDGE_SUB, { name: sub().name })}
            </span>
          )}
        </Show>
      </span>
    ),
    [HIT_COLUMN_ID.where]: () => (
      <Where place={props.link.other} project={props.link.project?.id} />
    ),
    [HIT_COLUMN_ID.code]: () => (
      <span class={styles.code} title={props.link.contract}>
        {props.link.rule} · {props.link.contract}
      </span>
    ),
    [HIT_COLUMN_ID.place]: () => <span class={styles.place}>{props.link.path}</span>,
    [HIT_COLUMN_ID.state]: () => (
      <span class={cx(styles.state, styles.declared)} title={t(I18N_KEYS.USAGES_BRIDGE_TIP)}>
        {t(I18N_KEYS.USAGES_BRIDGE_STATE)}
      </span>
    ),
  };
  return (
    <div class={styles.hit} style={{ "grid-template-columns": gridColumns() }}>
      <For each={shownColumns()}>{(column) => cells[column.id]?.()}</For>
    </div>
  );
}

/** The links over bridge rules, below the hits and apart from them. The ones that reach into other
 * sub projects can be switched off. */
function Bridges(props: { links: BridgeHit[]; total: number }) {
  const shown = () => withoutHidden(props.links, crossShown());
  const total = () => props.total - (props.links.length - shown().length);
  return (
    <Show when={props.links.length > 0}>
      <div class={styles.bridges} role={ROLE.region}>
        <b>{t(I18N_KEYS.USAGES_BRIDGE_TITLE)}</b>
        <Show when={hasCross(props.links)}>
          <ToggleSwitch checked={crossShown()} onChange={setCrossShown}>
            {t(I18N_KEYS.USAGES_BRIDGE_CROSS)}
          </ToggleSwitch>
        </Show>
      </div>
      <For each={shown()}>{(link) => <BridgeRow link={link} />}</For>
      <Show when={total() > shown().length}>
        <p class={styles.cut}>
          {t(I18N_KEYS.USAGES_BRIDGE_CUT, { shown: shown().length, total: total() })}
        </p>
      </Show>
    </Show>
  );
}

/** The box that narrows the list to the rows that contain what the user types. */
function FilterBox() {
  return (
    <TextInput
      mono
      class={styles.filter}
      type="search"
      value={hitFilter()}
      placeholder={t(I18N_KEYS.USAGES_HITS_FILTER)}
      aria-label={t(I18N_KEYS.USAGES_HITS_FILTER)}
      onInput={(event) => {
        setHitFilter(event.currentTarget.value);
        setSelectedHit(NO_HIT);
      }}
    />
  );
}

/** The chips of the head: how many hits are not verified, how many are tests and how many are
 * presumed. */
function Chips(props: { hits: Hit[]; counts: CertaintyCounts }) {
  const kinds = () => countKinds(props.hits);
  return (
    <span class={styles.chips}>
      <PreliminaryChip counts={props.counts} title={t(I18N_KEYS.USAGES_UNCHECKED_TIP)} />
      <Show when={kinds().tests > 0}>
        <Pill tone={PILL_TONE.accent}>
          {t(I18N_KEYS.USAGES_REF_TEST)} {kinds().tests}
        </Pill>
      </Show>
      <Show when={kinds().presumed > 0}>
        <Pill>
          {t(I18N_KEYS.USAGES_PRESUMED)} {kinds().presumed}
        </Pill>
      </Show>
    </span>
  );
}

/** The head of the list: the count and the chips, the bridge chip, the cut note and the keys. */
function ListHead(props: {
  answer: UsagesAnswer;
  hits: Hit[];
  bridges: BridgeHit[];
  counts: CertaintyCounts;
}) {
  const walk = () => props.answer.incoming ?? props.answer.outgoing;
  return (
    <div class={styles.head}>
      <b>{t(I18N_KEYS.USAGES_HITS, { count: props.hits.length })}</b>
      <Chips hits={props.hits} counts={props.counts} />
      <Show when={props.bridges.length > 0}>
        <Pill tone={PILL_TONE.accent} title={t(I18N_KEYS.USAGES_BRIDGE_TIP)}>
          {t(I18N_KEYS.USAGES_BRIDGE_CHIP, { count: bridgeTotal(props.answer, props.bridges) })}
        </Pill>
      </Show>
      <Show when={(walk()?.total ?? 0) > (walk()?.hits.length ?? 0)}>
        <span class={styles.cut}>
          {t(I18N_KEYS.USAGES_HITS_CUT, {
            shown: walk()?.hits.length ?? 0,
            total: walk()?.total ?? 0,
          })}
        </span>
      </Show>
      <FilterBox />
      <span class={styles.keys}>
        <kbd>{KEY.next}</kbd>
        <span>{t(I18N_KEYS.USAGES_HITS_NEXT)}</span>
        <kbd>{KEY.open}</kbd>
        <span>{t(I18N_KEYS.USAGES_HITS_OPEN)}</span>
      </span>
    </div>
  );
}

/** The rows of the list, or the sentence that says why there are none. */
function Hits(props: {
  answer: UsagesAnswer;
  hits: Hit[];
  bridges: BridgeHit[];
  counts: CertaintyCounts;
}) {
  return (
    <Show
      when={props.hits.length > 0 || props.bridges.length > 0}
      fallback={
        <p class={styles.empty}>
          {t(hiddenByFilter(props.counts, certaintyChoice()) ?? I18N_KEYS.USAGES_HITS_EMPTY)}
          <Show when={props.answer.level2 === LEVEL2_UNAVAILABLE}>
            {t(I18N_KEYS.USAGES_HITS_EMPTY_UNCHECKED)}
          </Show>
        </p>
      }
    >
      <For each={props.hits}>
        {(hit, index) => <Row hit={hit} place={listedPlace(props.answer, hit)} index={index()} />}
      </For>
      <Bridges links={props.bridges} total={bridgeTotal(props.answer, props.bridges)} />
    </Show>
  );
}

/** The band above the head that says how many columns are hidden and shows them again. */
function HiddenColumns() {
  return (
    <div class={styles.hiddenBand}>
      <HiddenBand control={hitLayout} />
    </div>
  );
}

/** The hit list of screen 6 with the counts by kind and by certainty (mock 6). */
export function HitList(props: {
  answer: UsagesAnswer;
  hits: Hit[];
  bridges: BridgeHit[];
  counts: CertaintyCounts;
}) {
  return (
    <div
      {...{ [HIT_LIST_ATTRIBUTE]: TRUE }}
      class={styles.list}
      style={{ height: `${hitsHeight.size()}px` }}
      role={ROLE.region}
      aria-label={t(I18N_KEYS.USAGES_HITS_LABEL)}
    >
      <ListHead
        answer={props.answer}
        hits={props.hits}
        bridges={props.bridges}
        counts={props.counts}
      />
      <div class={styles.scroller}>
        <HiddenColumns />
        <ColumnHead />
        <div class={styles.rows}>
          <Hits
            answer={props.answer}
            hits={props.hits}
            bridges={props.bridges}
            counts={props.counts}
          />
        </div>
      </div>
    </div>
  );
}
