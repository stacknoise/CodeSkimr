import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import {
  ARROW,
  FACT_JOIN,
  PLACE_SEPARATOR,
  PLACES_JOIN,
  PLACES_MORE,
  VISIBLE_PLACES,
  VISIBLE_POSSIBLE,
} from "./consts";
import { possibleViolations } from "./possible";
import { titleAndSpec } from "./RuleCard";
import type { PossibleOut, RulesOut } from "./types";
import styles from "./PossibleViolations.module.css";

/** The title of the rule a possible violation would break; the id of the rule if the screen no
 * longer has it. */
function ruleTitle(data: RulesOut, found: PossibleOut): string {
  const rule = data.rules.find((candidate) => candidate.id === found.rule);
  return rule ? titleAndSpec(rule).title : found.rule;
}

/** The first places of a possible violation as `path:line`; the rest is cut. */
function placesText(found: PossibleOut): string {
  const named = found.places
    .slice(0, VISIBLE_PLACES)
    .map((place) => `${place.path}${PLACE_SEPARATOR}${place.line}`)
    .join(PLACES_JOIN);
  return found.places.length > VISIBLE_PLACES ? `${named}${PLACES_MORE}` : named;
}

/** One possible violation: the two symbols, the rule it would break, the places and the mark. */
function PossibleRow(props: { data: RulesOut; found: PossibleOut }) {
  const found = props.found;
  return (
    <li class={styles.row}>
      <span class={styles.symbol}>{found.from}</span>
      <span class={styles.muted} aria-hidden="true">
        {ARROW}
      </span>
      <span class={styles.symbol}>{found.to}</span>
      <span class={styles.muted}>
        {t(I18N_KEYS.RULES_POSSIBLE_RULE, { rule: ruleTitle(props.data, found) })}
        {FACT_JOIN}
        {t(I18N_KEYS.RULES_PLACES, { count: found.places.length })}
      </span>
      <span class={styles.places}>{placesText(found)}</span>
      <span class={styles.likely}>{t(I18N_KEYS.RULES_POSSIBLE_LIKELY)}</span>
    </li>
  );
}

/** The list of references that would break a rule if the resolver were sure (issue 1889). It is
 * set apart by a dashed border and the mark "not counted": it changes no number above it. */
export function PossibleViolations(props: { data: RulesOut }) {
  return (
    <Show when={possibleViolations().length > 0}>
      <section class={styles.box} aria-label={t(I18N_KEYS.RULES_POSSIBLE_TITLE)}>
        <div class={styles.head}>
          <span class={styles.title}>{t(I18N_KEYS.RULES_POSSIBLE_TITLE)}</span>
          <span class={styles.badge}>{t(I18N_KEYS.RULES_POSSIBLE_BADGE)}</span>
          <span class={styles.note}>{t(I18N_KEYS.RULES_POSSIBLE_NOTE)}</span>
        </div>
        <ul class={styles.rows}>
          <For each={possibleViolations().slice(0, VISIBLE_POSSIBLE)}>
            {(found) => <PossibleRow data={props.data} found={found} />}
          </For>
        </ul>
        <Show when={possibleViolations().length > VISIBLE_POSSIBLE}>
          <p class={styles.console}>
            {t(I18N_KEYS.RULES_POSSIBLE_MORE, {
              count: possibleViolations().length - VISIBLE_POSSIBLE,
            })}
          </p>
        </Show>
        <p class={styles.console}>{t(I18N_KEYS.RULES_POSSIBLE_CONSOLE)}</p>
      </section>
    </Show>
  );
}
