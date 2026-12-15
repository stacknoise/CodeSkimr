import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { Button } from "../../shared/ui/Button";
import { TOOL_STATE } from "./consts";
import { ago } from "./format";
import { checkTools, toolsChecking, toolsOf } from "./projects";
import { useNow } from "./useNow";
import { languageList, problemsOf, readyLanguages, toolTexts } from "./tools";
import type { ProjectRow, ToolInfo } from "./types";
import styles from "./ToolsPanel.module.css";

/** What is wrong with a tool, in words. */
export function stateText(tool: ToolInfo): string {
  if (tool.state === TOOL_STATE.missing) {
    return t(I18N_KEYS.PROJECTS_TOOLS_STATE_MISSING);
  }
  const required = tool.required ?? "";
  const found = tool.found ?? "";
  if (tool.state === TOOL_STATE.notRunnable) {
    return found
      ? t(I18N_KEYS.PROJECTS_TOOLS_STATE_NOT_RUNNABLE, { found })
      : t(I18N_KEYS.PROJECTS_TOOLS_STATE_NOT_RUNNABLE_SILENT);
  }
  if (tool.state === TOOL_STATE.tooOld) {
    return t(I18N_KEYS.PROJECTS_TOOLS_STATE_TOO_OLD, { found, required });
  }
  if (tool.state === TOOL_STATE.notTested) {
    return t(I18N_KEYS.PROJECTS_TOOLS_STATE_NOT_TESTED, { found, required });
  }
  return tool.state === TOOL_STATE.tooNew
    ? t(I18N_KEYS.PROJECTS_TOOLS_STATE_TOO_NEW, { found, required })
    : t(I18N_KEYS.PROJECTS_TOOLS_STATE_UNKNOWN, { required });
}

function Problem(props: { tool: ToolInfo }) {
  const texts = () => toolTexts(props.tool);
  return (
    <li class={styles.problem}>
      <div class={styles.head}>
        <strong class={styles.tool}>{props.tool.tool}</strong>
        <Pill tone={TONE.warn}>{stateText(props.tool)}</Pill>
        <span class={styles.languages}>
          {t(I18N_KEYS.PROJECTS_TOOLS_FOR, { languages: languageList(props.tool.languages) })}
        </span>
      </div>
      <p>{t(I18N_KEYS.PROJECTS_TOOLS_PURPOSE, { text: texts().purpose })}</p>
      <p>{t(I18N_KEYS.PROJECTS_TOOLS_INSTALL, { text: texts().install })}</p>
    </li>
  );
}

/** The body of the panel once the tools were checked: problems and ready languages. */
function Findings(props: { row: ProjectRow }) {
  const info = () => toolsOf(props.row);
  const problems = () => problemsOf(info());
  const ready = () => readyLanguages(info());
  return (
    <>
      <Show when={problems().length > 0}>
        <div role="status" class={styles.warning}>
          <p>{t(I18N_KEYS.PROJECTS_TOOLS_WARNING)}</p>
          <ul class={styles.list}>
            <For each={problems()}>{(tool) => <Problem tool={tool} />}</For>
          </ul>
        </div>
      </Show>
      <Show when={ready().length > 0}>
        <p class={styles.ready}>
          {t(I18N_KEYS.PROJECTS_TOOLS_READY_LANGUAGES, { languages: languageList(ready()) })}
        </p>
      </Show>
      <Show when={problems().length === 0}>
        <p class={styles.muted}>
          {ready().length > 0
            ? t(I18N_KEYS.PROJECTS_TOOLS_ALL_READY)
            : t(I18N_KEYS.PROJECTS_TOOLS_NO_LEVEL2)}
        </p>
      </Show>
    </>
  );
}

/** When the tools were checked last, so that a new check shows even if nothing changed. */
function CheckedAt(props: { row: ProjectRow }) {
  const at = () => toolsOf(props.row)?.checked_at ?? null;
  const now = useNow(() => toolsChecking().has(props.row.id));
  return (
    <Show when={at()}>
      {(seconds) => (
        <span class={styles.checked}>
          {t(I18N_KEYS.PROJECTS_TOOLS_CHECKED, {
            when: ago(seconds(), now(), currentLanguage()),
          })}
        </span>
      )}
    </Show>
  );
}

/** The header of the panel with the button that checks the tools again. */
function PanelHeader(props: { row: ProjectRow }) {
  return (
    <header class={styles.header}>
      <h2>{t(I18N_KEYS.PROJECTS_TOOLS_TITLE, { name: props.row.name })}</h2>
      <CheckedAt row={props.row} />
      <Button
        disabled={toolsChecking().has(props.row.id)}
        onClick={() => void checkTools(props.row.id)}
      >
        {toolsChecking().has(props.row.id)
          ? t(I18N_KEYS.PROJECTS_TOOLS_CHECKING)
          : t(I18N_KEYS.PROJECTS_TOOLS_CHECK_AGAIN)}
      </Button>
    </header>
  );
}

/** What the check of the tools found for the project: a warning with each tool that is missing,
 * too old, too new or of unknown version, what it is for and how to install it (ADR 0033, decision 8). */
export function ToolsPanel(props: { row: ProjectRow }) {
  return (
    <section
      class={styles.panel}
      aria-label={t(I18N_KEYS.PROJECTS_TOOLS_TITLE, { name: props.row.name })}
    >
      <PanelHeader row={props.row} />
      <Show
        when={toolsOf(props.row)?.checked_at != null}
        fallback={<p class={styles.muted}>{t(I18N_KEYS.PROJECTS_TOOLS_UNCHECKED)}</p>}
      >
        <Findings row={props.row} />
      </Show>
    </section>
  );
}
