import { createEffect, For, on, onMount, Show } from "solid-js";
import { Code } from "../../shared/code/Code";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { TabBar } from "../../shared/ui/TabBar";
import { TextInput } from "../../shared/ui/TextInput";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { createCopier } from "../../shared/ui/copier";
import { COPY } from "../../shared/ui/consts";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { groupOf, mainOf, refreshGroups } from "../projects/groups";
import { projects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { SOURCE_KIND } from "../projects/consts";
import {
  loadSetup,
  setSetupCoreTools,
  setSetupFolder,
  setupCoreTools,
  setupFailure,
  setupFolder,
  setSetupChosenPart,
  setupChosenPart,
  setupParts,
} from "./setupStore";
import type { SetupPart } from "./types";
import setup from "./Setup.module.css";

/** The prefix of the ids of the tab buttons of the texts. */
const PART_TAB_PREFIX = "mcp-setup-part-";

/** The value of the choice that names no project. */
const NO_PROJECT = "";

/** The indent of a sub project in the dropdown (no-break spaces, a dropdown trims plain ones). */
const SUB_INDENT = "\u00a0\u00a0\u00a0";

/** The projects to choose: a folder project is named by its folder, a Git project (it has no
 * folder to start an agent in) by its number, which `codeskimr mcp --project` accepts. */
const keyOf = (row: ProjectRow) =>
  row.kind === SOURCE_KIND.folder ? row.location : String(row.id);

/** The choices in the order of the dropdown: each main project, its sub projects indented below. */
const setupProjects = () => {
  const rows = projects();
  const subIds = new Set(rows.filter((row) => mainOf(row.id) !== null).map((row) => row.id));
  const choice = (row: ProjectRow, indent: string) => ({
    value: keyOf(row),
    text: `${indent}${row.name}`,
  });
  return sortedOptions(
    rows.filter((row) => !subIds.has(row.id)),
    (row) => row.name,
  ).flatMap((row) => [
    choice(row, ""),
    ...sortedOptions(
      (groupOf(row.id)?.subs ?? []).flatMap((sub) => rows.filter((r) => r.id === sub.project)),
      (sub) => sub.name,
    ).map((sub) => choice(sub, SUB_INDENT)),
  ]);
};

/** The project whose key stands in the folder field, so the dropdown shows its name. */
const chosenProject = () =>
  setupProjects().find((option) => option.value === setupFolder())?.value ?? NO_PROJECT;

/** The dropdown of the projects and the field of the folder it fills. */
function FolderChoice() {
  return (
    <>
      <label class={setup.choice}>
        <span>{t(I18N_KEYS.MCP_SETUP_PROJECT)}</span>
        <Select
          value={chosenProject()}
          onChange={(event) => {
            if (event.currentTarget.value !== NO_PROJECT) setSetupFolder(event.currentTarget.value);
          }}
        >
          <option value={NO_PROJECT}>{t(I18N_KEYS.MCP_SETUP_PROJECT_PICK)}</option>
          <For each={setupProjects()}>
            {(option) => <option value={option.value}>{option.text}</option>}
          </For>
        </Select>
      </label>
      <label class={setup.folder}>
        <span>{t(I18N_KEYS.MCP_SETUP_FOLDER)}</span>
        <TextInput
          mono
          value={setupFolder()}
          placeholder={t(I18N_KEYS.MCP_SETUP_FOLDER_PLACEHOLDER)}
          onInput={(event) => setSetupFolder(event.currentTarget.value)}
        />
      </label>
    </>
  );
}

/** One text with the file it belongs into and the button that copies it. */
function Part(props: { part: SetupPart }) {
  const copier = createCopier();
  const label = () => {
    switch (copier.state()) {
      case COPY.copied:
        return t(I18N_KEYS.MCP_SETUP_COPIED);
      case COPY.failed:
        return t(I18N_KEYS.MCP_SETUP_NOT_COPIED);
      default:
        return t(I18N_KEYS.MCP_SETUP_COPY);
    }
  };
  return (
    <section class={setup.part}>
      <div class={setup.head}>
        <h3>{t(I18N_KEYS.MCP_SETUP_FILE, { file: props.part.file })}</h3>
        <Button small onClick={() => copier.copy(props.part.content)}>
          {label()}
        </Button>
      </div>
      <pre class={setup.json}>
        <Code path={props.part.file} text={props.part.content} />
      </pre>
    </section>
  );
}

/** Reads the texts when the tab opens and again when the folder or the tool list changes. */
function useSetupReading() {
  createEffect(on([setupFolder, setupCoreTools], () => void loadSetup(), { defer: true }));
  onMount(() => {
    void loadSetup();
    void refreshGroups();
  });
}

/** The texts as tabs, one file each, and the text of the chosen tab. */
function Parts() {
  const current = () =>
    setupParts().find((part) => part.id === setupChosenPart()) ?? (setupParts()[0] as SetupPart);
  return (
    <>
      <TabBar
        tabs={setupParts().map((part) => ({ id: part.id, label: part.file }))}
        current={current().id}
        idPrefix={PART_TAB_PREFIX}
        label={t(I18N_KEYS.MCP_SETUP_FILES_LABEL)}
        onSelect={setSetupChosenPart}
      />
      <Part part={current()} />
      <p class={setup.note}>{t(I18N_KEYS.MCP_SETUP_NOTE)}</p>
    </>
  );
}

/** The left box: the project, its folder and the switch of the short tool list. */
function Target() {
  return (
    <section class={setup.box}>
      <h2>{t(I18N_KEYS.MCP_SETUP_TARGET)}</h2>
      <p class={setup.note}>{t(I18N_KEYS.MCP_SETUP_INTRO)}</p>
      <p class={setup.note}>{t(I18N_KEYS.MCP_SETUP_PREPARE)}</p>
      <FolderChoice />
      <ToggleSwitch
        checked={setupCoreTools()}
        onChange={setSetupCoreTools}
        title={t(I18N_KEYS.MCP_SETUP_CORE_HINT)}
      >
        {t(I18N_KEYS.MCP_SETUP_CORE)}
      </ToggleSwitch>
      <p class={setup.note}>{t(I18N_KEYS.MCP_SETUP_CORE_HINT)}</p>
    </section>
  );
}

/** The right box: the texts, or the reason there are none yet. */
function Texts() {
  return (
    <section class={setup.box}>
      <Show when={setupFailure()}>
        {(failure) => (
          <div class={setup.alert} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.MCP_SETUP_FAILED)
              : errorText(failure().code as ErrorCode)}
          </div>
        )}
      </Show>
      <Show
        when={setupParts().length > 0}
        fallback={<p class={setup.note}>{t(I18N_KEYS.MCP_SETUP_EMPTY)}</p>}
      >
        <Parts />
      </Show>
    </section>
  );
}

/** The tab "Set up an agent" of the MCP settings (ADR 0248): the texts a person copies into the
 * files of an agent. The page writes no file; it only shows the answer of `agent_setup.get`. */
export function Setup() {
  useSetupReading();
  return (
    <div class={setup.columns}>
      <Target />
      <Texts />
    </div>
  );
}
