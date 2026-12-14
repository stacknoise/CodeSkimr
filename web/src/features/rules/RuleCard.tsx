import { createSignal, For, type JSX, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { showModuleInGraph } from "../graph/show";
import { showInExplorer } from "./jump";
import {
  ARROW,
  INTERNAL_JOIN,
  INTERNAL_SUFFIX,
  KIND,
  LAYERS_JOIN,
  MARK,
  MORE_JOIN,
  PLACE_SEPARATOR,
  PLACES_JOIN,
  PLACES_MORE,
  USES_JOIN,
  VISIBLE_PLACES,
  VISIBLE_VIOLATIONS,
} from "./consts";
import { certainPercent, type Judged, totalOf } from "../../shared/certainty/judged";
import { ShareBar } from "../../shared/certainty/ShareBar";
import { ruleShares } from "./coverage";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { BareButton, Button, LinkButton } from "../../shared/ui/Button";
import type { PlaceOut, RingOut, RuleOut, SymbolRef, ViolationOut } from "./types";
import styles from "./RulesScreen.module.css";

/** `path:line` of a place, as an editor takes it. */
function placeText(place: PlaceOut): string {
  return `${place.path}${PLACE_SEPARATOR}${place.line}`;
}

/** The first places of a violation; the rest is counted in its own text. */
function placesText(violation: ViolationOut): string {
  const named = violation.places.slice(0, VISIBLE_PLACES).map(placeText).join(PLACES_JOIN);
  return violation.places.length > VISIBLE_PLACES ? `${named}${PLACES_MORE}` : named;
}

/** The badge that says whether a violation is an old burden or new. */
function Age(props: { old: boolean }) {
  return (
    <span class={props.old ? styles.badgeOld : styles.badgeNew}>
      {props.old ? t(I18N_KEYS.RULES_VIOLATION_OLD) : t(I18N_KEYS.RULES_VIOLATION_NEW)}
    </span>
  );
}

/** A name of a violation. It opens the symbol in the explorer; a name the last scan does not know
 * is a button that is off, with the reason. */
function SymbolLink(props: { name: string; symbol: SymbolRef | null; line?: number | undefined }) {
  const project = () => activeProject();
  return (
    <Show when={props.symbol && project() !== null} fallback={<GoneName name={props.name} />}>
      <LinkButton
        class={styles.link}
        title={t(I18N_KEYS.RULES_SYMBOL_EXPLORER, { name: props.name })}
        onClick={() =>
          void showInExplorer(
            project() as number,
            props.name,
            props.symbol as SymbolRef,
            props.line ?? null,
          )
        }
      >
        {props.name}
      </LinkButton>
    </Show>
  );
}

/** A name that the explorer cannot show: off, with the reason as its tooltip. */
function GoneName(props: { name: string }) {
  return (
    <LinkButton disabled title={t(I18N_KEYS.RULES_SYMBOL_GONE)}>
      {props.name}
    </LinkButton>
  );
}

/** The button of a ring that shows the end of its weakest edge in the explorer. Without a symbol
 * of the last scan it is off, with the reason. */
function ExplorerButton(props: { name: string; symbol: SymbolRef | null }) {
  const project = () => activeProject();
  const ready = () => (props.symbol !== null && project() !== null ? props.symbol : null);
  return (
    <Button
      disabled={ready() === null}
      title={ready() === null ? t(I18N_KEYS.RULES_SYMBOL_GONE) : undefined}
      onClick={() => {
        const symbol = ready();
        const id = project();
        if (symbol !== null && id !== null) {
          void showInExplorer(id, props.name, symbol);
        }
      }}
    >
      {t(I18N_KEYS.RULES_RING_EXPLORER)}
    </Button>
  );
}

/** One cycle: the way round the ring, its size, the weakest edge and where to cut it. */
function CycleRow(props: { violation: ViolationOut; ring: RingOut }) {
  return (
    <li class={styles.violation}>
      <span class={styles.symbol}>{props.ring.chain.join(` ${ARROW} `)}</span>
      <ExplorerButton name={props.violation.from} symbol={props.violation.from_symbol} />
      <span class={styles.advice}>
        {t(I18N_KEYS.RULES_RING_ADVICE, {
          edges: props.ring.resolution_edges,
          places: props.violation.places.length,
        })}
      </span>
      <Button onClick={() => showModuleInGraph(props.violation.from)}>
        {t(I18N_KEYS.RULES_RING_SHOW)}
      </Button>
      <Age old={props.violation.old} />
    </li>
  );
}

/** One violation: who reaches whom, how often, where, and whether it is an old burden. */
function ViolationRow(props: { rule: RuleOut; violation: ViolationOut }) {
  return (
    <Show
      when={props.violation.ring}
      fallback={<ReferenceRow rule={props.rule} violation={props.violation} />}
    >
      {(ring) => <CycleRow violation={props.violation} ring={ring()} />}
    </Show>
  );
}

/** What the layer rule says about one violation: the layer of the referring symbol, what it may
 * use and the layer the other one sits in. Without the layers of both ends the line of the rule
 * itself says it. */
function whyText(rule: RuleOut, violation: ViolationOut): string {
  const allowed = rule.allowed.find((entry) => entry.layer === violation.from_layer);
  if (rule.kind !== KIND.layers || !allowed || !violation.to_layer) {
    return titleAndSpec(rule).spec;
  }
  return t(I18N_KEYS.RULES_WHY_LAYERS, {
    from: allowed.layer,
    uses:
      allowed.may_use.length > 0
        ? allowed.may_use.join(USES_JOIN)
        : t(I18N_KEYS.RULES_LAYERS_NOTHING),
    to: violation.to,
    to_layer: violation.to_layer,
  });
}

/** The arrow in front of a violation that folds its explanation open and shut (mock 63 b). */
function ExplainToggle(props: { open: boolean; onToggle: () => void }) {
  const title = () => t(props.open ? I18N_KEYS.RULES_EXPLAIN_HIDE : I18N_KEYS.RULES_EXPLAIN_SHOW);
  return (
    <DisclosureButton
      open={props.open}
      title={title()}
      classes={{ button: styles.toggle ?? "", open: styles.open ?? "" }}
      onToggle={props.onToggle}
    />
  );
}

/** The explanation under an open violation: why the rule forbids it and every place of it. */
function Explanation(props: { rule: RuleOut; violation: ViolationOut }) {
  return (
    <div class={styles.explain}>
      <div class={styles.explainTitle}>{t(I18N_KEYS.RULES_WHY_TITLE)}</div>
      <p class={styles.explainText}>{whyText(props.rule, props.violation)}</p>
      <div class={styles.explainTitle}>{t(I18N_KEYS.RULES_WHY_PLACES)}</div>
      <ul class={styles.explainPlaces}>
        <For each={props.violation.places}>
          {(place) => (
            <li>{`${place.path}${PLACE_SEPARATOR}${place.line}${PLACE_SEPARATOR}${place.column}`}</li>
          )}
        </For>
      </ul>
    </div>
  );
}

/** A reference that a rule forbids, from the symbol that refers to the one it reaches. */
function ReferenceRow(props: { rule: RuleOut; violation: ViolationOut }) {
  const [open, setOpen] = createSignal(false);
  return (
    <li class={styles.violation}>
      <ExplainToggle open={open()} onToggle={() => setOpen(!open())} />
      <SymbolLink
        name={props.violation.from}
        symbol={props.violation.from_symbol}
        line={props.violation.places[0]?.line}
      />
      <span class={styles.arrow} aria-hidden="true">
        {ARROW}
      </span>
      <SymbolLink name={props.violation.to} symbol={props.violation.to_symbol} />
      <span class={styles.count}>
        {t(I18N_KEYS.RULES_PLACES, { count: props.violation.places.length })}
      </span>
      <span class={styles.places}>{placesText(props.violation)}</span>
      <Age old={props.violation.old} />
      <Show when={open()}>
        <Explanation rule={props.rule} violation={props.violation} />
      </Show>
    </li>
  );
}

/** What each layer may use, as the layer rule states it: `Api → Domain; Data → nothing`. */
function layersSpec(rule: RuleOut): string {
  return rule.allowed
    .map((entry) =>
      t(I18N_KEYS.RULES_LAYERS_ALLOWED, {
        layer: entry.layer,
        uses:
          entry.may_use.length > 0
            ? entry.may_use.join(USES_JOIN)
            : t(I18N_KEYS.RULES_LAYERS_NOTHING),
      }),
    )
    .join(LAYERS_JOIN);
}

/** The title of the rule and the line under the badge that says what it demands. */
function titleAndSpec(rule: RuleOut): { title: string; spec: string } {
  if (rule.kind === KIND.layers) {
    return { title: t(I18N_KEYS.RULES_LAYERS_TITLE), spec: layersSpec(rule) };
  }
  if (rule.kind === KIND.cycles) {
    return { title: t(I18N_KEYS.RULES_CYCLES_TITLE), spec: t(I18N_KEYS.RULES_CYCLES_SPEC) };
  }
  if (rule.kind === KIND.forbid) {
    return {
      title: t(I18N_KEYS.RULES_FORBID_TITLE, { from: rule.from, to: rule.to }),
      spec: rule.reason ?? t(I18N_KEYS.RULES_FORBID_SPEC, { from: rule.from, to: rule.to }),
    };
  }
  return {
    title: t(I18N_KEYS.RULES_PUBLIC_API_TITLE),
    spec: t(I18N_KEYS.RULES_PUBLIC_API_SPEC, {
      module: rule.from,
      internal: rule.internal.map((prefix) => `${prefix}${INTERNAL_SUFFIX}`).join(INTERNAL_JOIN),
    }),
  };
}

/** The title and the line of the rule as the project file says it. The layers are no new kind
 * of rule, so they carry no badge. */
function Heading(props: { rule: RuleOut }) {
  const text = () => titleAndSpec(props.rule);
  return (
    <>
      <span class={styles.title}>{text().title}</span>
      <Show when={props.rule.kind !== KIND.layers}>
        <span class={styles.kindBadge}>{t(I18N_KEYS.RULES_KIND_NEW)}</span>
      </Show>
      <span class={styles.spec}>{text().spec}</span>
    </>
  );
}

/** The badges at the right of the heading: new violations, old burdens, or "kept". */
function Badges(props: { rule: RuleOut; off?: boolean | undefined }) {
  const old = () => props.rule.violations.length - props.rule.new;
  return (
    <span class={styles.badges}>
      <Show when={props.off === true}>
        <span class={styles.badgeOff}>{t(I18N_KEYS.RULES_STATE_OFF)}</span>
      </Show>
      <Show when={props.off !== true && props.rule.violations.length === 0}>
        <span class={styles.badgeKept}>{t(I18N_KEYS.RULES_STATE_KEPT)}</span>
      </Show>
      <Show when={props.rule.new > 0}>
        <span class={styles.badgeNew}>
          {t(I18N_KEYS.RULES_BADGE_NEW, { count: props.rule.new })}
        </span>
      </Show>
      <Show when={old() > 0}>
        <span class={styles.badgeOld}>{t(I18N_KEYS.RULES_BADGE_OLD, { count: old() })}</span>
      </Show>
    </span>
  );
}

/** How much the rule stood on: a bar of the references it is about, certain and presumed (ADR 0184).
 * Absent while the server counts, and for a rule it is about nothing. */
function Share(props: { rule: RuleOut }) {
  const share = () => ruleShares()[props.rule.id];
  return (
    <Show when={share()?.certain !== undefined && totalOf(share() as Judged) > 0}>
      <span
        class={styles.share}
        title={t(I18N_KEYS.RULES_SHARE_HINT, { checked: share()?.certain ?? 0 })}
      >
        <ShareBar
          thin
          shares={share() as Judged}
          label={t(I18N_KEYS.CERTAINTY_JUDGED_BAR, { percent: certainPercent(share() as Judged) })}
        />
        <span class={styles.shareText}>
          {t(share()?.presumed === 0 ? I18N_KEYS.RULES_SHARE_ALL : I18N_KEYS.RULES_SHARE, {
            checked: share()?.certain ?? 0,
            presumed: share()?.presumed ?? 0,
          })}
        </span>
      </span>
    </Show>
  );
}

/** The violations of a rule, the first few at first and a button for the rest. */
function Violations(props: { rule: RuleOut }) {
  const [all, setAll] = createSignal(false);
  const shown = () =>
    all() ? props.rule.violations : props.rule.violations.slice(0, VISIBLE_VIOLATIONS);
  const hidden = () => props.rule.violations.length - VISIBLE_VIOLATIONS;
  return (
    <>
      <ul class={styles.violations}>
        <For each={shown()}>
          {(violation) => <ViolationRow rule={props.rule} violation={violation} />}
        </For>
      </ul>
      <Show when={hidden() > 0}>
        <BareButton class={styles.more} onClick={() => setAll(!all())}>
          {all()
            ? t(I18N_KEYS.RULES_SHOW_LESS)
            : `${t(I18N_KEYS.RULES_MORE, { count: hidden() })}${MORE_JOIN}${t(I18N_KEYS.RULES_SHOW_ALL)}`}
        </BareButton>
      </Show>
    </>
  );
}

/** One rule: its state mark, heading, badges and violations. */
export function RuleCard(props: { rule: RuleOut; actions?: JSX.Element; off?: boolean }) {
  const broken = () => props.rule.violations.length > 0;
  return (
    <section class={styles.card} aria-label={props.rule.id}>
      <div class={styles.head}>
        <Show when={props.off !== true}>
          <span class={broken() ? styles.markBroken : styles.markKept} aria-hidden="true">
            {broken() ? MARK.broken : MARK.kept}
          </span>
        </Show>
        <Heading rule={props.rule} />
        <Show when={props.off !== true}>
          <Share rule={props.rule} />
        </Show>
        <Badges rule={props.rule} off={props.off} />
        {props.actions}
      </div>
      <Show when={broken()}>
        <Violations rule={props.rule} />
      </Show>
    </section>
  );
}
