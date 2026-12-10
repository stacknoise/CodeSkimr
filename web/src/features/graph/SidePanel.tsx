import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { count } from "../projects/format";
import type { Neighbours } from "./neighbours";
import { sortLinkPairs, sortLinks } from "./order";
import type { LayerLink } from "./types";
import { SidePanel as Frame, SidePanelHead } from "../../shared/layout/SidePanel";
import { BareButton, LinkButton, PrimaryButton } from "../../shared/ui/Button";
import { panelWidth } from "./layout";
import { ambiguousShorts, QualifiedName } from "./QualifiedName";
import styles from "./SidePanel.module.css";

function Stat(props: { value: number; label: string; tone?: string | undefined }) {
  return (
    <div class={styles.stat}>
      <div class={cx(styles.number, props.tone)}>{count(props.value, currentLanguage())}</div>
      <div class={styles.label}>{props.label}</div>
    </div>
  );
}

function LinkList(props: {
  title: string;
  links: readonly LayerLink[];
  pick: (link: LayerLink) => string;
  onSelect: (name: string) => void;
  tone: string | undefined;
}) {
  const unclear = () => ambiguousShorts(props.links.map(props.pick));
  return (
    <Show when={props.links.length > 0}>
      <section class={styles.group}>
        <h3 class={cx(styles.groupTitle, props.tone)}>{props.title}</h3>
        <For each={sortLinks(props.links, props.pick, currentLanguage())}>
          {(link) => (
            <div class={styles.link}>
              <BareButton class={styles.name} onClick={() => props.onSelect(props.pick(link))}>
                <QualifiedName name={props.pick(link)} withPath={unclear().has(props.pick(link))} />
              </BareButton>
              <span class={styles.detail}>
                {t(I18N_KEYS.GRAPH_LINK_REFERENCES, { count: link.count })}
              </span>
            </div>
          )}
        </For>
      </section>
    </Show>
  );
}

function Violations(props: { links: readonly LayerLink[]; onSelect: (name: string) => void }) {
  return (
    <Show when={props.links.length > 0}>
      <div class={styles.violation} role="note">
        <strong>{t(I18N_KEYS.GRAPH_VIOLATION_TITLE, { count: props.links.length })}</strong>
        <For each={sortLinkPairs(props.links, currentLanguage())}>
          {(link) => (
            <div>
              {t(I18N_KEYS.GRAPH_VIOLATION_PAIR, {
                from: link.from,
                to: link.to,
                count: link.count,
              })}{" "}
              <LinkButton onClick={() => props.onSelect(link.from)}>
                {t(I18N_KEYS.GRAPH_VIOLATION_SHOW)}
              </LinkButton>
            </div>
          )}
        </For>
      </div>
    </Show>
  );
}

/** The three counts at the top of the panel. */
function Stats(props: { neighbours: Neighbours }) {
  return (
    <div class={styles.stats}>
      <Stat value={props.neighbours.references} label={t(I18N_KEYS.GRAPH_STAT_REFERENCES)} />
      <Stat
        value={props.neighbours.uses.length}
        label={t(I18N_KEYS.GRAPH_STAT_USES)}
        tone={styles.out}
      />
      <Stat
        value={props.neighbours.usedBy.length}
        label={t(I18N_KEYS.GRAPH_STAT_USED_BY)}
        tone={styles.in}
      />
    </div>
  );
}

/** The lists of what the selection uses and what uses it. */
function Lists(props: { neighbours: Neighbours; onSelect: (name: string) => void }) {
  return (
    <>
      <LinkList
        title={t(I18N_KEYS.GRAPH_USES_TITLE, { count: props.neighbours.uses.length })}
        links={props.neighbours.uses}
        pick={(link) => link.to}
        onSelect={props.onSelect}
        tone={styles.out}
      />
      <LinkList
        title={t(I18N_KEYS.GRAPH_USED_BY_TITLE, { count: props.neighbours.usedBy.length })}
        links={props.neighbours.usedBy}
        pick={(link) => link.from}
        onSelect={props.onSelect}
        tone={styles.in}
      />
    </>
  );
}

/** The panel while nothing is selected: the frame stays, so that the map does not move when a box is picked or
 * dropped, and one line says what to do (docs/design.md, section 3). */
export function EmptyPanel() {
  return (
    <Frame pane={panelWidth} label={t(I18N_KEYS.GRAPH_ARIA_SELECTION)}>
      <p class={styles.empty}>{t(I18N_KEYS.GRAPH_PANEL_EMPTY)}</p>
    </Frame>
  );
}

/** The panel at the right (mock 3): the selected layer with its counts, what it uses and what
 * uses it, the breaks of the layering of the project, and the way to the explorer. */
export function SidePanel(props: {
  layer: string;
  neighbours: Neighbours;
  violations: readonly LayerLink[];
  onSelect: (name: string) => void;
  onOpen: () => void;
  /** What the selection is: a layer or namespace, or a type on the type level. */
  kind: string;
}) {
  return (
    <Frame pane={panelWidth} label={t(I18N_KEYS.GRAPH_ARIA_SELECTION)}>
      <SidePanelHead
        kind={props.kind}
        title={<QualifiedName name={props.layer} withPath />}
        label={props.layer}
        code
      />
      <Stats neighbours={props.neighbours} />
      <Lists neighbours={props.neighbours} onSelect={props.onSelect} />
      <Violations links={props.violations} onSelect={props.onSelect} />
      <PrimaryButton onClick={props.onOpen}>
        {t(I18N_KEYS.APP_ACTION_OPEN_IN_EXPLORER)} <kbd>{t(I18N_KEYS.GRAPH_OPEN_KEY)}</kbd>
      </PrimaryButton>
    </Frame>
  );
}
