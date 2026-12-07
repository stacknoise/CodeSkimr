import { For, Show } from "solid-js";
import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { Facts } from "../../../shared/ui/Facts";
import { Pill } from "../../../shared/ui/Pill";
import { TONE } from "../../../shared/ui/consts";
import { SidePanel, SidePanelHead } from "../../../shared/layout/SidePanel";
import { LinkButton } from "../../../shared/ui/Button";
import { ExplorerLink } from "../../explorer/ExplorerLink";
import type { ViolationOut } from "../../rules/types";
import { MARK, RULE_KIND } from "./consts";
import { panelWidth } from "./layout";
import type { Group } from "./types";
import styles from "./Picture.module.css";

/** What the group says as a rule: the layer rule, or the text of the `forbid` rule. */
function ruleText(group: Group): string {
  if (group.rule === RULE_KIND.forbid) {
    return t(I18N_KEYS.LAYERS_PICTURE_RULE_FORBID, {
      from: group.forbid?.from ?? group.from,
      to: group.forbid?.to ?? group.to,
    });
  }
  return group.rule === RULE_KIND.layers
    ? t(I18N_KEYS.LAYERS_PICTURE_RULE_LAYERS, { from: group.from, to: group.to })
    : t(I18N_KEYS.LAYERS_PICTURE_RULE_EDGES);
}

/** The title of a group: the two ends of the violation. */
export function groupTitle(group: Group): string {
  const [from, to] = group.forbid ? [group.forbid.from, group.forbid.to] : [group.from, group.to];
  return `${from} ${MARK.arrow} ${to}`;
}

/** The check of a group: "Checked" only where `rules.show` judged it; a break that only the
 * dependency map sees is "Presumed" (ADR 0171). */
function Verdict(props: { group: Group }) {
  const judged = () => props.group.rule !== RULE_KIND.edges;
  return (
    <Pill
      tone={judged() ? TONE.good : TONE.warn}
      title={t(
        judged()
          ? I18N_KEYS.LAYERS_PICTURE_PANEL_JUDGED_HINT
          : I18N_KEYS.LAYERS_PICTURE_PANEL_PRESUMED_HINT,
      )}
    >
      {t(
        judged() ? I18N_KEYS.LAYERS_PICTURE_PANEL_JUDGED : I18N_KEYS.LAYERS_PICTURE_PANEL_PRESUMED,
      )}
    </Pill>
  );
}

/** One place: the symbol that refers and the one it reaches, both as a jump to the explorer. */
function Place(props: { violation: ViolationOut }) {
  const one = () => props.violation;
  const link = (name: string, symbol: ViolationOut["from_symbol"], layer: string | null) =>
    symbol ? (
      <ExplorerLink place={{ id: symbol.id, qualified_name: name, kind: symbol.kind, layer }}>
        {name}
      </ExplorerLink>
    ) : (
      <span>{name}</span>
    );
  return (
    <li class={styles.place}>
      {link(one().from, one().from_symbol, one().from_layer)}
      <span class={styles.mark}>{MARK.arrow}</span>
      {link(one().to, one().to_symbol, one().to_layer)}
    </li>
  );
}

/** The label and value rows of a selected violation. */
function DetailFacts(props: { group: Group }) {
  const group = () => props.group;
  return (
    <Facts
      items={[
        {
          label: t(I18N_KEYS.LAYERS_PICTURE_PANEL_LAYERS),
          value: `${group().from} ${MARK.arrow} ${group().to}`,
        },
        { label: t(I18N_KEYS.LAYERS_PICTURE_PANEL_RULE), value: ruleText(group()) },
        { label: t(I18N_KEYS.LAYERS_PICTURE_PANEL_PLACES), value: group().places },
        {
          label: t(I18N_KEYS.LAYERS_PICTURE_PANEL_CHECK),
          value: <Verdict group={group()} />,
        },
      ]}
    />
  );
}

function Details(props: { group: Group }) {
  const group = () => props.group;
  return (
    <>
      <SidePanelHead
        kind={t(I18N_KEYS.LAYERS_PICTURE_PANEL_KIND)}
        title={groupTitle(group())}
        code
      />
      <DetailFacts group={group()} />
      <Show
        when={group().violations.length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.LAYERS_PICTURE_PANEL_EDGES_NOTE)}</p>}
      >
        <h3 class={styles.panelHead}>
          {t(I18N_KEYS.LAYERS_PICTURE_PANEL_PLACES_TITLE, { count: group().violations.length })}
        </h3>
        <ul class={styles.places}>
          <For each={group().violations}>{(violation) => <Place violation={violation} />}</For>
        </ul>
      </Show>
    </>
  );
}

function Others(props: {
  groups: Group[];
  selected: string | null;
  onSelect: (id: string) => void;
}) {
  const rest = () => props.groups.filter((group) => group.id !== props.selected);
  return (
    <Show when={rest().length > 0}>
      <h3 class={styles.panelHead}>{t(I18N_KEYS.LAYERS_PICTURE_PANEL_MORE_TITLE)}</h3>
      <ul class={styles.others}>
        <For each={rest()}>
          {(group) => (
            <li>
              <LinkButton class={styles.other} onClick={() => props.onSelect(group.id)}>
                {groupTitle(group)} ({group.places})
              </LinkButton>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
}

/** The side panel of the picture: the selected violation with its places, and the others. */
export function PicturePanel(props: {
  groups: Group[];
  selected: string | null;
  onSelect: (id: string | null) => void;
}) {
  const current = () => props.groups.find((group) => group.id === props.selected) ?? null;
  return (
    <SidePanel pane={panelWidth} label={t(I18N_KEYS.LAYERS_PICTURE_PANEL_TITLE)} sticky>
      <Show
        when={current()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.LAYERS_PICTURE_PANEL_HINT)}</p>}
      >
        {(group) => <Details group={group()} />}
      </Show>
      <Others groups={props.groups} selected={props.selected} onSelect={props.onSelect} />
      <p class={styles.note}>{t(I18N_KEYS.LAYERS_PICTURE_PANEL_HELP)}</p>
    </SidePanel>
  );
}
