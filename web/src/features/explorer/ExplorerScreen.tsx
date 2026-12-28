import { useLiveRefresh } from "../../shared/live/refresh";
import { createEffect, Match, on, onCleanup, Show, Switch, untrack } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { pendingFocus, showUsages } from "../../shared/navigation/navigation";
import { ORIENTATION, SIDE } from "../../shared/layout/consts";
import { Splitter } from "../../shared/layout/Splitter";
import { showInGraph } from "../graph/show";
import { annotationsAvailable, loadSummary, loadTexts } from "../annotations/store";
import { showAnnotationText } from "../annotations/flags";
import { loadInherited } from "../instructions/inheritedStore";
import { loadInstructions } from "../instructions/store";
import { noteOnSelection, taskOnSelection, toggleSelectionCritical } from "./annotate";
import { DetailPane } from "./DetailPane";
import {
  applyFocus,
  collapseAll,
  currentMember,
  currentType,
  explorerPlace,
  clearRemapped,
  endMarks,
  loadOutline,
  refreshLive,
  remappedSymbol,
  shownHasLayer,
  stepMember,
  outlineError,
  outlineLoading,
  symbolDetails,
  shownMember,
  symbolError,
  treeOutline,
  type Failure,
} from "./explorer";
import { openInEditor } from "./editor";
import { useExplorerKeys } from "./keys";
import { panelWidth, sourceWidth, treeWidth } from "./layout";
import { closeRename, renameTarget } from "../rename/rename";
import { RenameDialog } from "../rename/RenameDialog";
import { Overview } from "./Overview";
import { clearSource, loadSource, refreshSource } from "./source";
import { ExportMemberFacts, SidePanel } from "./SidePanel";
import { SourcePane } from "./SourcePane";
import { Button } from "../../shared/ui/Button";
import { codelessText } from "../../shared/api/failure";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { onExportPage } from "../../shared/ui/exportPage";
import { TreePane } from "./TreePane";
import { useExplorer } from "./useExplorer";
import styles from "./ExplorerScreen.module.css";

function Message(props: {
  title?: string;
  text: string;
  alert?: boolean;
  code?: ErrorCode | null;
}) {
  return <NoticeBox class={styles.message} {...props} />;
}

/** Reads the tree of the open project again after a failure. */
function retryOutline(): void {
  const project = activeProject();
  if (project !== null) {
    void loadOutline(project);
  }
}

/** The box that replaces the screen when the tree cannot be read: the reason and a new try. */
function OutlineFailure(props: { failure: Failure }) {
  return (
    <div class={styles.centered}>
      <NoticeBox
        class={styles.message}
        text={failureText(props.failure)}
        code={props.failure.code}
        alert
      >
        <Button small onClick={retryOutline}>
          {t(I18N_KEYS.APP_ERROR_RETRY)}
        </Button>
      </NoticeBox>
    </div>
  );
}

/** The text of a failure: the text of its code, or, without one, what is known about the reason. */
function failureText(failure: Failure): string {
  return failure.code === null
    ? codelessText(failure, I18N_KEYS.EXPLORER_LOAD_FAILED)
    : errorText(failure.code as ErrorCode);
}

/** The note under the filter while the tree has no rows: reading, or nothing to show. */
function treeNote(rowCount: number): string | null {
  if (outlineLoading()) {
    return t(I18N_KEYS.EXPLORER_LOADING);
  }
  return treeOutline() !== null && rowCount === 0 ? t(I18N_KEYS.EXPLORER_NO_TYPES) : null;
}

/** The middle column: the failure of a read, the selected type, or the overview. */
function Details(props: { onPickMember: ReturnType<typeof useExplorer>["pickMember"] }) {
  const info = () => {
    const type = currentType();
    return type === null ? null : (symbolDetails().get(type) ?? null);
  };
  return (
    <Switch>
      <Match when={symbolError()}>
        {(failure) => (
          <div class={styles.centered}>
            <Message text={failureText(failure())} code={failure().code} alert />
          </div>
        )}
      </Match>
      <Match when={info()}>
        {(detail) => (
          <DetailPane
            info={detail()}
            thresholds={treeOutline()?.thresholds ?? null}
            onPickMember={(row) => props.onPickMember(detail().id, row)}
            source={onExportPage() ? <ExportMemberFacts /> : <SourcePane shown wide />}
          />
        )}
      </Match>
      <Match when={true}>
        <div class={styles.centered}>
          <Show when={treeOutline()?.snapshot === null}>
            <Message text={t(I18N_KEYS.EXPLORER_NOT_SCANNED)} />
          </Show>
          <Overview outline={treeOutline()?.snapshot === null ? null : treeOutline()} />
        </div>
      </Match>
    </Switch>
  );
}

/** Reads the tree when the active project changes, and goes where another screen asked once the
 * tree is there. */
function useReadingOfTheProject(): void {
  createEffect(
    on(activeProject, (id) => {
      if (id !== null) {
        void loadOutline(id);
        // The dots of the tree: where an instruction is written (the list, no call for each row).
        void loadInstructions(id);
        // The texts a sub project inherits show in the tab Instructions (ADR 0269, mock 162).
        void loadInherited(id);
      }
    }),
  );
  createEffect(() => {
    const tree = treeOutline();
    const project = activeProject();
    if (tree !== null && project !== null && pendingFocus() !== null) {
      void applyFocus(project, tree);
    }
  });
  // The counters of the annotations: one read for each snapshot (ADR 0068, no call for each row).
  createEffect(() => {
    const tree = treeOutline();
    const project = activeProject();
    if (tree !== null && project !== null) {
      void loadSummary(project, tree.snapshot);
      if (showAnnotationText()) {
        void loadTexts(project, tree.snapshot);
      }
    }
  });
}

/** The symbol whose source the right column shows: the member if one is picked, else the type. */
const shownSymbol = () => currentMember() ?? currentType();

/** Reads the source of the shown symbol, and forgets it when nothing is shown. */
function useReadingOfTheSource(): void {
  createEffect(() => {
    const project = activeProject();
    const symbol = shownSymbol();
    if (project === null || symbol === null) {
      clearSource();
    } else if (symbol !== untrack(remappedSymbol)) {
      // A symbol that only got a new id in a scan is read quietly by `refreshScreen`.
      void loadSource(project, symbol);
    }
  });
}

/** A key that does nothing on an export page, which has no server to keep a mark. */
function offOnExport(action: () => void): () => void {
  return () => {
    if (!onExportPage()) action();
  };
}

/** Binds the keys of the explorer to what they do with the shown symbol. */
function useShortcuts(explorer: ReturnType<typeof useExplorer>): void {
  useExplorerKeys({
    collapseAll,
    reveal: explorer.reveal,
    usages: () => {
      const symbol = shownSymbol();
      if (symbol !== null) {
        showUsages(symbol, explorerPlace());
      }
    },
    graph: () => {
      const symbol = shownSymbol();
      const project = activeProject();
      if (symbol !== null && project !== null && shownHasLayer()) {
        void showInGraph(project, symbol);
      }
    },
    member: (step) => {
      const project = activeProject();
      if (project !== null) {
        void stepMember(project, step);
      }
    },
    editor: () => {
      const symbol = shownSymbol();
      const project = activeProject();
      if (symbol !== null && project !== null && !onExportPage()) {
        void openInEditor(project, symbol);
      }
    },
    critical: offOnExport(toggleSelectionCritical),
    note: offOnExport(noteOnSelection),
    task: offOnExport(taskOnSelection),
  });
}

/** The three columns: tree, details and source. */
function Columns(props: { explorer: ReturnType<typeof useExplorer> }) {
  const { explorer } = props;
  return (
    <div class={styles.screen}>
      <TreePane
        rows={explorer.rows()}
        cursor={explorer.cursor()}
        actions={explorer.actions}
        note={treeNote(explorer.rows().length)}
      />
      <Splitter pane={treeWidth} orientation={ORIENTATION.vertical} side={SIDE.before} />
      <Details onPickMember={explorer.pickMember} />
      <Show when={!onExportPage()}>
        <Show
          when={shownMember() !== null}
          fallback={
            <Splitter pane={sourceWidth} orientation={ORIENTATION.vertical} side={SIDE.after} />
          }
        >
          <Show when={annotationsAvailable() !== false}>
            <Splitter pane={panelWidth} orientation={ORIENTATION.vertical} side={SIDE.after} />
          </Show>
        </Show>
        <SidePanel />
      </Show>
    </div>
  );
}

/** Reads the tree and the shown code again after a scan, and marks what changed in both. */
async function refreshScreen(project: number): Promise<void> {
  await refreshLive(project);
  const symbol = shownSymbol();
  if (symbol !== null) {
    await refreshSource(project, symbol);
  }
  clearRemapped();
}

/** Screen 2, the explorer: tree, details and source (blueprint B.2, mock `Explorer.dc.html`). */
export function ExplorerScreen() {
  const explorer = useExplorer();
  useReadingOfTheProject();
  // A scan that ends while the screen is open shows what it changed; leaving forgets the marks.
  useLiveRefresh(activeProject, refreshScreen);
  onCleanup(endMarks);
  useReadingOfTheSource();
  useShortcuts(explorer);
  // The check of a rename belongs to the screen: it goes when the screen does.
  onCleanup(closeRename);
  return (
    <Switch>
      <Match when={activeProject() === null}>
        <div class={styles.centered}>
          <Message
            title={t(I18N_KEYS.EXPLORER_NO_PROJECT_TITLE)}
            text={t(I18N_KEYS.EXPLORER_NO_PROJECT_TEXT)}
          />
        </div>
      </Match>
      <Match when={outlineError()}>{(failure) => <OutlineFailure failure={failure()} />}</Match>
      <Match when={true}>
        <Columns explorer={explorer} />
        <Show when={renameTarget()}>{(target) => <RenameDialog target={target()} />}</Show>
      </Match>
    </Switch>
  );
}
