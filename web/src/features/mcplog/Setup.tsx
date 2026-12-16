import { createEffect, For, on, onMount, Show } from "solid-js";
import { Code } from "../../shared/code/Code";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { TextInput } from "../../shared/ui/TextInput";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { createCopier } from "../../shared/ui/copier";
import { COPY } from "../../shared/ui/consts";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { projects } from "../projects/projects";
import { SOURCE_KIND } from "../projects/consts";
import {
  loadSetup,
  setSetupCoreTools,
  setSetupFolder,
  setupCoreTools,
  setupFailure,
  setupFolder,
  setupParts,
} from "./setupStore";
import type { SetupPart } from "./types";
import styles from "./McpLogScreen.module.css";
import setup from "./Setup.module.css";

/** The value of the choice that names no project. */
const NO_PROJECT = "";

/** The projects that lie in a folder: a Git source has no folder to start an agent in. */
const folderProjects = () =>
  projects()
    .filter((row) => row.kind === SOURCE_KIND.folder)
    .map((row) => ({ value: row.location, text: row.name }));

/** The dropdown of the projects and the field of the folder it fills. */
function FolderChoice() {
  return (
    <>
      <label class={styles.choice}>
        <span>{t(I18N_KEYS.MCP_SETUP_PROJECT)}</span>
        <Select
          value={NO_PROJECT}
          onChange={(event) => {
            if (event.currentTarget.value !== NO_PROJECT) setSetupFolder(event.currentTarget.value);
          }}
        >
          <option value={NO_PROJECT}>{t(I18N_KEYS.MCP_SETUP_PROJECT_PICK)}</option>
          <For each={sortedOptions(folderProjects(), (option) => option.text)}>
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
        <h2>{t(I18N_KEYS.MCP_SETUP_FILE, { file: props.part.file })}</h2>
        <Button small onClick={() => copier.copy(props.part.content)}>
          {label()}
        </Button>
      </div>
      <pre class={styles.json}>
        <Code path={props.part.file} text={props.part.content} />
      </pre>
    </section>
  );
}

/** Reads the texts when the tab opens and again when the folder or the tool list changes. */
function useSetupReading() {
  createEffect(on([setupFolder, setupCoreTools], () => void loadSetup(), { defer: true }));
  onMount(() => void loadSetup());
}

/** The tab "Set up an agent" of the MCP log (ADR 0248): the texts a person copies into the files
 * of an agent. The page writes no file; it only shows the answer of `agent_setup.get`. */
export function Setup() {
  useSetupReading();
  return (
    <>
      <p class={styles.note}>{t(I18N_KEYS.MCP_SETUP_INTRO)}</p>
      <div class={styles.filters}>
        <FolderChoice />
        <ToggleSwitch
          class={styles.check}
          checked={setupCoreTools()}
          onChange={setSetupCoreTools}
          title={t(I18N_KEYS.MCP_SETUP_CORE_HINT)}
        >
          {t(I18N_KEYS.MCP_SETUP_CORE)}
        </ToggleSwitch>
      </div>
      <Show when={setupFailure()}>
        {(failure) => (
          <div class={styles.alert} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.MCP_SETUP_FAILED)
              : errorText(failure().code as ErrorCode)}
          </div>
        )}
      </Show>
      <Show
        when={setupParts().length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.MCP_SETUP_EMPTY)}</p>}
      >
        <For each={setupParts()}>{(part) => <Part part={part} />}</For>
        <p class={styles.note}>{t(I18N_KEYS.MCP_SETUP_NOTE)}</p>
      </Show>
    </>
  );
}
