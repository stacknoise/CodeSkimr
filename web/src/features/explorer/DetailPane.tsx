// explorer-jump: the explorer itself
import { BackButton } from "../sequence/BackButton";
import { For, type JSX, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { TONE } from "../../shared/ui/consts";
import { cx } from "../../shared/ui/cx";
import { Pill } from "../../shared/ui/Pill";
import { CounterChips, CriticalLabel } from "../annotations/Marks";
import { countersFor } from "../annotations/store";
import { CRUMB_SEPARATOR, HOTKEY, PILL_SEPARATOR } from "./consts";
import { languageName } from "../projects/format";
import { LanguageChip } from "../../shared/ui/LanguageChip";
import { graphIsOffered, showInGraph } from "../graph/show";
import { onExportPage } from "../../shared/ui/exportPage";
import { showUsages } from "../../shared/navigation/navigation";
import { openInEditor } from "./editor";
import {
  explorerPlace,
  memberFromTable,
  selectType,
  shownHasLayer,
  shownMember,
  showOverview,
} from "./explorer";
import { CodeParts, TypeParts } from "../explain/ExplainView";
import { MemberTable } from "./MemberTable";
import { MetricStrip } from "./MetricStrip";
import { openRename } from "../rename/rename";
import { pickSecond } from "../compare/compare";
import { END } from "../path/consts";
import { startPath } from "../path/path";
import { ActionMenu } from "../../shared/ui/ActionMenu";
import { Button, LinkButton } from "../../shared/ui/Button";
import type { MemberRow, SymbolInfo, Thresholds } from "./types";
import styles from "./DetailPane.module.css";

/** The way to the shown symbol: the parents, and for a member its type, then the symbol. */
function Breadcrumb(props: { info: SymbolInfo; member: MemberRow | null }) {
  const trail = () => [
    ...props.info.breadcrumb.map((crumb) => crumb.name),
    ...(props.member === null ? [] : [props.info.name]),
  ];
  return (
    <div class={styles.crumbs}>
      <LinkButton title={t(I18N_KEYS.EXPLORER_OVERVIEW_ENTRY_TIP)} onClick={showOverview}>
        {t(I18N_KEYS.EXPLORER_OVERVIEW_ENTRY)}
      </LinkButton>
      <span class={styles.separator}>{CRUMB_SEPARATOR}</span>
      <For each={trail()}>
        {(name) => (
          <>
            <span>{name}</span>
            <span class={styles.separator}>{CRUMB_SEPARATOR}</span>
          </>
        )}
      </For>
      <span class={styles.here}>{props.member?.name ?? props.info.name}</span>
    </div>
  );
}

function Action(props: {
  label: string;
  hotkey: string;
  onClick: () => void;
  disabled?: boolean;
  /** Why the button is off. */
  reason?: string;
}) {
  return (
    <Button
      disabled={props.disabled}
      title={props.disabled ? props.reason : undefined}
      onClick={() => props.onClick()}
    >
      {props.label} <kbd class={styles.kbd}>{props.hotkey}</kbd>
    </Button>
  );
}

/** The button "Check a rename": it opens the dialog for the shown symbol and changes nothing. */
function RenameAction(props: { symbol: number; name: string; qualified: string; kind: string }) {
  return (
    <Button
      onClick={() => {
        const project = activeProject();
        if (project !== null) {
          openRename({
            project,
            symbol: props.symbol,
            name: props.name,
            qualified_name: props.qualified,
            kind: props.kind,
          });
        }
      }}
    >
      {t(I18N_KEYS.RENAME_ACTION)}
    </Button>
  );
}

/** The button "Compare": it opens the search to pick the second symbol (ADR 0154). */
function CompareAction(props: { symbol: number; qualified: string }) {
  return (
    <Button
      title={t(I18N_KEYS.SYMBOLCOMPARE_ACTION_TIP)}
      onClick={() => pickSecond({ id: props.symbol, name: props.qualified })}
    >
      {t(I18N_KEYS.SYMBOLCOMPARE_ACTION)}
    </Button>
  );
}

/** The dropdown button "Path" with the entries "From object" and "To object": each fills one
 * end of a call path with the shown symbol and opens the page "Path"
 * (ADR 0217). */
function PathActions(props: { symbol: number; qualified: string }) {
  const end = () => ({ id: props.symbol, name: props.qualified });
  return (
    <ActionMenu
      label={t(I18N_KEYS.CALLPATH_ACTION)}
      title={t(I18N_KEYS.CALLPATH_ACTION_TIP)}
      items={[
        {
          id: END.from,
          label: t(I18N_KEYS.CALLPATH_ACTION_FROM),
          title: t(I18N_KEYS.CALLPATH_ACTION_FROM_TIP),
          onSelect: () => startPath(END.from, end()),
        },
        {
          id: END.to,
          label: t(I18N_KEYS.CALLPATH_ACTION_TO),
          title: t(I18N_KEYS.CALLPATH_ACTION_TO_TIP),
          onSelect: () => startPath(END.to, end()),
        },
      ]}
    />
  );
}

/** The buttons that relate the shown symbol to another one: the comparison and the call path. */
function OtherSymbolActions(props: { symbol: number; qualified: string }) {
  return (
    <>
      <CompareAction symbol={props.symbol} qualified={props.qualified} />
      <PathActions symbol={props.symbol} qualified={props.qualified} />
    </>
  );
}

/** The button that shows the layer of the symbol on the dependency map; pages without a map have
 * no such button. */
function GraphAction(props: { symbol: number }) {
  return (
    <Show when={graphIsOffered()}>
      <Action
        label={t(I18N_KEYS.EXPLORER_ACTION_GRAPH)}
        hotkey={HOTKEY.graph}
        disabled={!shownHasLayer()}
        reason={t(I18N_KEYS.EXPLORER_ACTION_GRAPH_OFF)}
        onClick={() => {
          const project = activeProject();
          if (project !== null) {
            void showInGraph(project, props.symbol);
          }
        }}
      />
    </Show>
  );
}

/** The buttons that need the server and the source: the editor, the comparison, the call path and
 * the check of a rename. An export page has none of them. */
function WorkActions(props: { symbol: number; name: string; qualified: string; kind: string }) {
  return (
    <>
      <Action
        label={t(I18N_KEYS.EXPLORER_ACTION_EDITOR)}
        hotkey={HOTKEY.editor}
        onClick={() => {
          const project = activeProject();
          if (project !== null) {
            void openInEditor(project, props.symbol);
          }
        }}
      />
      <OtherSymbolActions symbol={props.symbol} qualified={props.qualified} />
      <RenameAction
        symbol={props.symbol}
        name={props.name}
        qualified={props.qualified}
        kind={props.kind}
      />
    </>
  );
}

/** The buttons of the header: usages, the layer on the dependency map, the editor, the
 * comparison with another symbol, the dropdown of the call path and the check of a rename (which
 * changes nothing). */
function Actions(props: { symbol: number; name: string; qualified: string; kind: string }) {
  return (
    <div class={styles.actions}>
      <Action
        label={t(I18N_KEYS.EXPLORER_ACTION_USES)}
        hotkey={HOTKEY.usages}
        onClick={() => showUsages(props.symbol, explorerPlace())}
      />
      <GraphAction symbol={props.symbol} />
      <Show when={!onExportPage()}>
        <WorkActions {...props} />
      </Show>
    </div>
  );
}

/** Name, kind and the buttons of the shown symbol: the member if one is selected, else the type. */
function Title(props: { info: SymbolInfo; member: MemberRow | null }) {
  const shown = () => props.member ?? props.info;
  const back = () => {
    const project = activeProject();
    if (project !== null) {
      void selectType(project, props.info.id);
    }
  };
  const kind = () => [shown().kind, shown().visibility].filter(Boolean).join(PILL_SEPARATOR);
  const counters = () => countersFor({ kind: shown().kind, name: shown().qualified_name });
  return (
    <div class={styles.title}>
      <BackButton />
      <Show when={props.member !== null && memberFromTable()}>
        <Button onClick={back}>{t(I18N_KEYS.EXPLORER_BACK_TO_MEMBERS)}</Button>
      </Show>
      <h1>{shown().name}</h1>
      <Show when={counters()?.critical}>
        <CriticalLabel shield />
      </Show>
      <CounterChips counters={counters()} />
      <Pill tone={TONE.accent}>{kind()}</Pill>
      <LanguageChip id={props.info.language}>{languageName(props.info.language)}</LanguageChip>
      <Actions
        symbol={shown().id}
        name={shown().name}
        qualified={shown().qualified_name}
        kind={shown().kind}
      />
    </div>
  );
}

/** The facts of a type: its documentation, metrics and member table (mock 2). */
function TypeOverview(props: {
  info: SymbolInfo;
  thresholds: Thresholds | null;
  onPickMember: (row: MemberRow) => void;
}) {
  return (
    <>
      <Show when={props.info.doc}>{(doc) => <p class={styles.doc}>{doc()}</p>}</Show>
      <MetricStrip info={props.info} thresholds={props.thresholds} />
      <MemberTable info={props.info} thresholds={props.thresholds} onPick={props.onPickMember} />
    </>
  );
}

/** The middle column: breadcrumb, name and buttons, and for a type its documentation, metrics and
 * member table (mock 2). With a member selected the source takes the place of the facts and the member table. */
export function DetailPane(props: {
  info: SymbolInfo;
  thresholds: Thresholds | null;
  onPickMember: (row: MemberRow) => void;
  /** The source, shown instead of the facts and the member table when a member is selected. */
  source: JSX.Element;
}) {
  const member = () => shownMember();
  return (
    <section
      class={cx(styles.pane, member() !== null && styles.compact)}
      aria-label={t(I18N_KEYS.EXPLORER_DETAILS_LABEL)}
    >
      <Breadcrumb info={props.info} member={member()} />
      <Title info={props.info} member={member()} />
      <Show
        when={member() === null}
        fallback={
          <CodeParts
            symbol={member()?.id ?? props.info.id}
            kind={member()?.kind ?? props.info.kind}
            target={{
              kind: member()?.kind ?? props.info.kind,
              name: member()?.qualified_name ?? props.info.qualified_name,
            }}
            source={props.source}
          />
        }
      >
        <TypeParts
          symbol={props.info.id}
          kind={props.info.kind}
          target={{ kind: props.info.kind, name: props.info.qualified_name }}
          overview={<TypeOverview {...props} />}
        />
      </Show>
    </section>
  );
}
