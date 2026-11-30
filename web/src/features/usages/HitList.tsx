import { createEffect, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Code } from "../../shared/code/Code";
import { ColumnHead } from "./ColumnHead";
import { gridColumns } from "./columns";
import { hitsHeight } from "./layout";
import { Pill } from "../../shared/ui/Pill";
import { TONE as PILL_TONE } from "../../shared/ui/consts";
import { cx } from "../../shared/ui/cx";
import { KEY, NO_HIT, LEVEL2_UNAVAILABLE, SCROLL_NEAREST, REF, ROLE, STATE, TRUE } from "./consts";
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
import { hitCode, hitFilter, selectedHit, setHitFilter, setSelectedHit } from "./usages";
import { splitName } from "../change/names";
import { ExplorerLink } from "../explorer/ExplorerLink";
import type { BridgeHit, Hit, Place, UsagesAnswer } from "./types";
import styles from "./HitList.module.css";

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

function Row(props: { hit: Hit; place: Place; index: number }) {
  const state = () => stateOf(props.hit);
  const where = () => splitName(props.place.qualified_name);
  let row: HTMLDivElement | undefined;
  createEffect(() => {
    if (selectedHit() === props.index) {
      row?.scrollIntoView?.(SCROLL_NEAREST);
    }
  });
  return (
    <div
      ref={row}
      class={cx(styles.hit, selectedHit() === props.index && styles.selected)}
      aria-current={selectedHit() === props.index ? TRUE : undefined}
      style={{ "grid-template-columns": gridColumns() }}
      onClick={() => setSelectedHit(props.index)}
    >
      <span class={cx(styles.kind, props.hit.kind === REF.test && styles.test)}>
        {kindText(props.hit)}
      </span>
      <span class={styles.where} title={props.place.qualified_name}>
        <ExplorerLink place={props.place}>{where().short}</ExplorerLink>
        <Show when={where().owner !== ""}>
          <span class={styles.owner}>{where().owner}</span>
        </Show>
      </span>
      <CodeText hit={props.hit} />
      <span class={styles.place}>{location(props.hit)}</span>
      <span
        class={cx(styles.state, styles[state()])}
        title={state() === STATE.unchecked ? t(I18N_KEYS.USAGES_UNCHECKED_TIP) : undefined}
      >
        {t(STATE_LABEL[state()])}
      </span>
    </div>
  );
}

/** One symbol that uses the focus over a bridge rule: no code line and no verification, the rule and
 * its contract stand where the code stands. */
function BridgeRow(props: { link: BridgeHit }) {
  const where = () => splitName(props.link.other.qualified_name);
  return (
    <div class={styles.hit} style={{ "grid-template-columns": gridColumns() }}>
      <span class={cx(styles.kind, styles.bridge)}>{t(I18N_KEYS.USAGES_BRIDGE_KIND)}</span>
      <span class={styles.where} title={props.link.other.qualified_name}>
        <ExplorerLink place={props.link.other}>{where().short}</ExplorerLink>
        <Show when={where().owner !== ""}>
          <span class={styles.owner}>{where().owner}</span>
        </Show>
      </span>
      <span class={styles.code} title={props.link.contract}>
        {props.link.rule} · {props.link.contract}
      </span>
      <span class={styles.place}>{props.link.path}</span>
      <span class={cx(styles.state, styles.declared)} title={t(I18N_KEYS.USAGES_BRIDGE_TIP)}>
        {t(I18N_KEYS.USAGES_BRIDGE_STATE)}
      </span>
    </div>
  );
}

/** The links over bridge rules, below the hits and apart from them. */
function Bridges(props: { links: BridgeHit[]; total: number }) {
  return (
    <Show when={props.links.length > 0}>
      <div class={styles.bridges} role={ROLE.region}>
        <b>{t(I18N_KEYS.USAGES_BRIDGE_TITLE)}</b>
      </div>
      <For each={props.links}>{(link) => <BridgeRow link={link} />}</For>
      <Show when={props.total > props.links.length}>
        <p class={styles.cut}>
          {t(I18N_KEYS.USAGES_BRIDGE_CUT, { shown: props.links.length, total: props.total })}
        </p>
      </Show>
    </Show>
  );
}

/** The box that narrows the list to the rows that contain what the user types. */
function FilterBox() {
  return (
    <input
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

/** The head of the list: the count and the counts by kind, the cut note and the keys. */
function ListHead(props: { answer: UsagesAnswer; hits: Hit[]; bridges: BridgeHit[] }) {
  const kinds = () => countKinds(props.hits);
  const walk = () => props.answer.incoming ?? props.answer.outgoing;
  return (
    <div class={styles.head}>
      <b>{t(I18N_KEYS.USAGES_HITS, { count: props.hits.length })}</b>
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
function Hits(props: { answer: UsagesAnswer; hits: Hit[]; bridges: BridgeHit[] }) {
  return (
    <Show
      when={props.hits.length > 0 || props.bridges.length > 0}
      fallback={
        <p class={styles.empty}>
          {t(I18N_KEYS.USAGES_HITS_EMPTY)}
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

/** The hit list of screen 6 with the counts by kind and by certainty (mock 6). */
export function HitList(props: { answer: UsagesAnswer; hits: Hit[]; bridges: BridgeHit[] }) {
  return (
    <div
      class={styles.list}
      style={{ height: `${hitsHeight.size()}px` }}
      role={ROLE.region}
      aria-label={t(I18N_KEYS.USAGES_HITS_LABEL)}
    >
      <ListHead answer={props.answer} hits={props.hits} bridges={props.bridges} />
      <div class={styles.scroller}>
        <ColumnHead />
        <div class={styles.rows}>
          <Hits answer={props.answer} hits={props.hits} bridges={props.bridges} />
        </div>
      </div>
    </div>
  );
}
