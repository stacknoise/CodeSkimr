import {
  createEffect,
  createMemo,
  createSignal,
  For,
  onCleanup,
  onMount,
  Show,
  type JSX,
} from "solid-js";
import { Portal } from "solid-js/web";
import { t } from "../../shared/i18n/i18n";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { SETTINGS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import {
  DEFAULT_BRANCH,
  FOLDER_PATH,
  GIT_ADDRESS,
  NETWORK_PATH,
  NEW_PROJECT_TITLE_ID,
  PROJECT_TAB,
  SOURCE_KIND,
  SUGGEST_DELAY_MS,
  type SourceKind,
  RADIO_ROLE,
} from "./consts";
import { openProject } from "../../shared/project/active";
import { AbapGitHint } from "./AbapGitHint";
import { useInspected } from "./inspect";
import { OverlapHint } from "./OverlapHint";
import { overlapOf, type Overlap } from "./overlap";
import { selectProject } from "./page";
import { GroupDialog } from "./GroupDialog";
import { newGroup } from "./groups";
import { LayoutCards } from "./LayoutCards";
import { LAYOUT, type Layout } from "./groupConsts";
import { BrowseButton, BrowseWaiting, useBrowse } from "./BrowseButton";
import { failureText } from "./failure";
import { FailureDetails } from "./FailureDetails";
import { readFolderDialog } from "./folderDialog";
import { credentialNames, refreshCredentials } from "./credentials";
import {
  addProject,
  projectAdding,
  projects,
  projectsFailure,
  projectsLeftBehind,
  suggestNameRetrying,
  type Failure,
} from "./projects";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { BareButton, Button, LinkButton, PrimaryButton } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import styles from "./NewProjectForm.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** Props of the form: the source field belongs to the screen, which fills it on a drop and
 * focuses it on the key N. */
export interface NewProjectFormProps {
  source: string;
  onSource: (value: string) => void;
  setInput: (element: HTMLInputElement) => void;
  dragging: boolean;
  notice: string | null;
  /** Closes the window; absent while the list is empty, when the window stays. */
  onClose?: (() => void) | undefined;
}

/** The choice between a folder and a Git repository (mock 24); the other fields follow it. */
function KindSwitch(props: { kind: SourceKind; onKind: (kind: SourceKind) => void }) {
  const choices = [
    [SOURCE_KIND.folder, I18N_KEYS.PROJECTS_SOURCE_FOLDER],
    [SOURCE_KIND.git, I18N_KEYS.PROJECTS_SOURCE_GIT],
  ] as const;
  return (
    <div
      class={styles.segment}
      role="radiogroup"
      aria-label={t(I18N_KEYS.PROJECTS_FIELD_SOURCE_KIND)}
    >
      <For each={choices}>
        {([kind, text]) => (
          <BareButton
            role={RADIO_ROLE}
            aria-checked={props.kind === kind}
            class={cx(styles.choice, props.kind === kind && styles.chosen)}
            onClick={() => props.onKind(kind)}
          >
            {t(text)}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The source field with its label: "Folder" or "Repository address". */
function SourceField(props: NewProjectFormProps & { kind: SourceKind; children: JSX.Element }) {
  const git = () => props.kind === SOURCE_KIND.git;
  return (
    <div class={styles.field}>
      <label for="source" class={styles.label}>
        {t(git() ? I18N_KEYS.PROJECTS_FIELD_ADDRESS : I18N_KEYS.PROJECTS_SOURCE_FOLDER)}
      </label>
      <div class={styles.pair}>
        <TextInput
          mono
          id="source"
          ref={props.setInput}
          class={styles.source}
          value={props.source}
          placeholder={t(
            git()
              ? I18N_KEYS.PROJECTS_SOURCE_PLACEHOLDER_GIT
              : I18N_KEYS.PROJECTS_SOURCE_PLACEHOLDER_FOLDER,
          )}
          onInput={(event) => props.onSource(event.currentTarget.value)}
          spellcheck={false}
        />
        {props.children}
      </div>
    </div>
  );
}

/** The branch field; the form reads the value when it is sent. */
function BranchField(props: { onBranch: (value: string) => void }) {
  return (
    <div class={styles.field}>
      <label for="branch" class={styles.label}>
        {t(I18N_KEYS.PROJECTS_FIELD_BRANCH)}
      </label>
      <TextInput
        mono
        id="branch"
        class={styles.branch}
        value={DEFAULT_BRANCH}
        onInput={(event) => props.onBranch(event.currentTarget.value)}
        spellcheck={false}
      />
    </div>
  );
}

/** The choice of a stored credential (or none). */
function CredentialSelect(props: { value: string; onChange: (id: string) => void }) {
  return (
    <div class={styles.field}>
      <label for="credential" class={styles.label}>
        {t(I18N_KEYS.PROJECTS_CREDENTIAL_LABEL)}
      </label>
      <Select
        id="credential"
        class={styles.credential}
        value={props.value}
        onChange={(event) => props.onChange(event.currentTarget.value)}
      >
        <option value="">{t(I18N_KEYS.PROJECTS_CREDENTIAL_NONE)}</option>
        <For each={sortedOptions(credentialNames(), (id) => id)}>
          {(id) => <option value={id}>{id}</option>}
        </For>
      </Select>
    </div>
  );
}

/** The warning that a removed Git project left its clone behind: it names the folder, so the user
 * can delete it by hand. */
function LeftBehindNotice() {
  return (
    <Show when={projectsLeftBehind()}>
      {(folder) => (
        <div class={cx(styles.message, styles.warning)} role="alert">
          <p>{t(I18N_KEYS.PROJECTS_LEFT_BEHIND)}</p>
          <code class={styles.folder}>{folder()}</code>
        </div>
      )}
    </Show>
  );
}

/** The failure of the last call, in words, and the clone a removal left behind; the screen shows
 * them also while the form is closed. */
export function FailureNotice() {
  return (
    <>
      <Show when={projectsFailure()}>
        {(failure) => (
          <div class={cx(styles.message, styles.error)} role="alert">
            {failureText(failure())}
            <FailureDetails failure={failure()} />
          </div>
        )}
      </Show>
      <LeftBehindNotice />
    </>
  );
}

/** The notice of the screen and the failure of the last call. */
function Messages(props: { notice: string | null }) {
  return (
    <>
      <Show when={props.notice}>{(text) => <p class={styles.message}>{text()}</p>}</Show>
      <FailureNotice />
    </>
  );
}

/** The kind of source: a folder at first; a pasted or dropped text that is clearly an address or a
 * path chooses it, the select changes it. */
function useKind(source: () => string) {
  const [kind, setKind] = createSignal<SourceKind>(SOURCE_KIND.folder);
  createEffect(() => {
    if (GIT_ADDRESS.test(source())) {
      setKind(SOURCE_KIND.git);
    } else if (FOLDER_PATH.test(source())) {
      setKind(SOURCE_KIND.folder);
    }
  });
  return [kind, setKind] as const;
}

/** The fields that only a Git source has: branch, login and the way to manage logins. */
function GitFields(props: {
  onBranch: (value: string) => void;
  credential: string;
  onCredential: (id: string) => void;
}) {
  return (
    <>
      <div class={styles.pair}>
        <BranchField onBranch={props.onBranch} />
        <CredentialSelect value={props.credential} onChange={props.onCredential} />
      </div>
      <LinkButton class={styles.link} onClick={() => navigate(SETTINGS_ROUTE.path)}>
        {t(I18N_KEYS.PROJECTS_CREDENTIAL_SETTINGS)}
      </LinkButton>
    </>
  );
}

/** The display name: filled with the name that the source would get until the user types one.
 * Only a typed name is sent, so adding a known source again never resets its name. */
function useName(source: () => string) {
  const [name, setName] = createSignal("");
  const [typed, setTyped] = createSignal(false);
  let asked = 0;
  createEffect(() => {
    const text = source().trim();
    const ticket = ++asked;
    if (text === "") {
      setTyped(false);
    }
    // A network path (`\\server\share`) would make the server reach out for every pause in
    // typing; it gets its name when it is added.
    const wanted = text !== "" && !NETWORK_PATH.test(text);
    const timer = setTimeout(() => {
      void (
        wanted ? suggestNameRetrying(text, () => ticket === asked) : Promise.resolve(null)
      ).then((suggested) => {
        if (ticket === asked && !typed()) {
          setName(suggested ?? "");
        }
      });
    }, SUGGEST_DELAY_MS);
    onCleanup(() => clearTimeout(timer));
  });
  const type = (value: string) => {
    setTyped(value !== "");
    setName(value);
  };
  const sent = () => (typed() ? name().trim() : "");
  return { name, type, sent };
}

/** The optional display name next to the source. */
function NameField(props: { value: string; onType: (value: string) => void }) {
  return (
    <div class={styles.field}>
      <label for="project-name" class={styles.label}>
        {t(I18N_KEYS.PROJECTS_FIELD_NAME)}{" "}
        <span class={styles.optional}>({t(I18N_KEYS.PROJECTS_FIELD_OPTIONAL)})</span>
      </label>
      <TextInput
        id="project-name"
        class={styles.name}
        value={props.value}
        title={t(I18N_KEYS.PROJECTS_NAME_HINT)}
        onInput={(event) => props.onType(event.currentTarget.value)}
        spellcheck={false}
      />
    </div>
  );
}

/** Whether the window that calls this is still there. The window can close while the add runs on
 * (the first scan report of the new project selects it, which closes the window). A window opened
 * since then is another one and keeps what the user types; only a window that is still the one
 * that sent the form closes after it. */
function useAlive(): () => boolean {
  let alive = true;
  onCleanup(() => (alive = false));
  return () => alive;
}

/** The folder lies in a project that covers it: nothing is added, the tab Scope of that project
 * opens. */
function showCovering(props: NewProjectFormProps, inside: Overlap): void {
  props.onSource("");
  props.onClose?.();
  openProject(inside.project.id);
  selectProject(inside.project.id, PROJECT_TAB.scope);
}

/** Which way of adding the choice of the two cards names, and whether the tree of folders is open
 * for it (mock 106 B). */
function useLayout() {
  const [layout, setLayout] = createSignal<Layout>(LAYOUT.single);
  const [tree, setTree] = createSignal(false);
  return { layout, setLayout, tree, setTree };
}

/** What the form sends: the source, and for a Git source the branch and the stored login. */
function useValues(props: NewProjectFormProps, kind: () => SourceKind) {
  let branch = DEFAULT_BRANCH;
  const [credential, setCredential] = createSignal("");
  const git = () => kind() === SOURCE_KIND.git;
  const values = () => ({
    source: props.source.trim(),
    branch: git() ? branch.trim() : DEFAULT_BRANCH,
    credential: git() ? credential() : "",
  });
  const gitFields = () => (
    <GitFields
      onBranch={(value) => (branch = value)}
      credential={credential()}
      onCredential={setCredential}
    />
  );
  return { values, gitFields };
}

/** Sends the form: a project is added and scanned; with the choice "Several sub projects" the form
 * opens the tree of folders instead. */
function useSubmit(
  props: NewProjectFormProps,
  fields: ReturnType<typeof useValues>,
  steps: ReturnType<typeof useLayout>,
  [name, covered]: [() => string, () => Overlap | null],
) {
  const alive = useAlive();
  return async (event: SubmitEvent) => {
    event.preventDefault();
    if (props.source.trim() === "" || projectAdding()) {
      return;
    }
    if (steps.layout() === LAYOUT.group) {
      steps.setTree(true);
      return;
    }
    const inside = covered();
    if (inside !== null) {
      showCovering(props, inside);
      return;
    }
    const { source, branch, credential } = fields.values();
    if ((await addProject(source, branch, credential, name())) && alive()) {
      // The window closes (and empties the field) once the project is added.
      props.onSource("");
      props.onClose?.();
    }
  };
}

/** The text of the main button: it adds and scans, opens the folders of a main project, or shows
 * the project that covers the folder. */
function footText(props: { covered: boolean; group: boolean }): string {
  if (projectAdding()) {
    return t(I18N_KEYS.PROJECTS_ADDING);
  }
  if (props.group) {
    return t(I18N_KEYS.PROJECTS_LAYOUT_NEXT);
  }
  return t(props.covered ? I18N_KEYS.PROJECTS_SCOPE_HINT_NEXT : I18N_KEYS.PROJECTS_ADD_AND_SCAN);
}

/** The foot of the window: the keys, "Cancel" and the button that adds. */
function Foot(props: { onClose: (() => void) | undefined; covered: boolean; group: boolean }) {
  return (
    <div class={styles.foot}>
      <span class={styles.keys}>{t(I18N_KEYS.PROJECTS_NEW_KEYS)}</span>
      <Show when={props.onClose}>
        <Button onClick={() => props.onClose?.()}>{t(I18N_KEYS.PROJECTS_REMOVE_CANCEL)}</Button>
      </Show>
      <PrimaryButton type="submit" disabled={projectAdding()}>
        {footText(props)}
      </PrimaryButton>
    </div>
  );
}

/** What the window says about the folder: that a project covers it, the abapGit layout and the
 * notices of the screen. */
function Hints(props: {
  overlap: ReturnType<typeof useOverlap>;
  inspected: ReturnType<typeof useInspected>;
  notice: string | null;
}) {
  return (
    <>
      <Show when={props.overlap.overlap()}>
        {(found) => (
          <OverlapHint overlap={found()} own={props.overlap.own()} onOwn={props.overlap.setOwn} />
        )}
      </Show>
      <Show when={props.inspected()}>{(info) => <AbapGitHint info={info()} />}</Show>
      <Messages notice={props.notice} />
    </>
  );
}

/** The fields of the window: source with "Browse", name, and the Git fields of a Git source. */
function Body(props: {
  form: NewProjectFormProps;
  kind: SourceKind;
  name: ReturnType<typeof useName>;
  gitFields: () => JSX.Element;
  overlap: ReturnType<typeof useOverlap>;
  layout: { layout: () => Layout; setLayout: (layout: Layout) => void };
}) {
  const browse = useBrowse(props.form);
  const inspected = useInspected(
    () => props.form.source,
    () => props.kind === SOURCE_KIND.folder,
  );
  return (
    <div class={styles.body}>
      <SourceField {...props.form} onSource={browse.typed} kind={props.kind}>
        <Show when={props.kind === SOURCE_KIND.folder}>
          <BrowseButton onPicked={browse.picked} />
        </Show>
      </SourceField>
      <BrowseWaiting />
      <Show when={browse.taken()}>
        <p class={styles.message}>{t(I18N_KEYS.PROJECTS_BROWSE_DONE)}</p>
      </Show>
      <Show when={props.kind === SOURCE_KIND.git}>{props.gitFields()}</Show>
      <LayoutCards
        layout={props.layout.layout()}
        onLayout={props.layout.setLayout}
        mainName={props.name.name()}
      />
      <NameField value={props.name.name()} onType={props.name.type} />
      <Hints overlap={props.overlap} inspected={inspected} notice={props.form.notice} />
    </div>
  );
}

/** Whether the typed folder lies inside a project, and whether the user chose to add it anyway. */
function useOverlap(kind: () => SourceKind, source: () => string) {
  const [own, setOwn] = createSignal(false);
  const overlap = createMemo(() =>
    kind() === SOURCE_KIND.folder ? overlapOf(source(), projects()) : null,
  );
  const covered = () => (own() ? null : overlap());
  return { overlap, own, setOwn, covered };
}

/** The tree of folders for "Several sub projects" (mock 107 B), over the form; closing it closes the
 * whole window, "Back" returns to the form. */
function TreeStep(props: {
  form: NewProjectFormProps;
  fields: ReturnType<typeof useValues>;
  steps: ReturnType<typeof useLayout>;
  name: string;
}) {
  const close = () => {
    props.steps.setTree(false);
    props.form.onSource("");
    props.form.onClose?.();
  };
  return (
    <GroupDialog
      source={{ ...props.fields.values(), taken: [] }}
      target={newGroup(props.fields.values(), props.name)}
      mainName={props.name}
      onBack={() => props.steps.setTree(false)}
      onClose={close}
    />
  );
}

/** The title of the window and the choice between a folder and a Git repository. */
function Head(props: { kind: SourceKind; onKind: (kind: SourceKind) => void }) {
  return (
    <div class={styles.head}>
      <h2 id={NEW_PROJECT_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.PROJECTS_NEW_TITLE)}
      </h2>
      <KindSwitch kind={props.kind} onKind={props.onKind} />
    </div>
  );
}

/** The window itself: head, fields and foot in a form that is sent with the main button. */
function Window(props: {
  form: NewProjectFormProps;
  kind: [() => SourceKind, (kind: SourceKind) => void];
  parts: {
    name: ReturnType<typeof useName>;
    fields: ReturnType<typeof useValues>;
    steps: ReturnType<typeof useLayout>;
    overlap: ReturnType<typeof useOverlap>;
  };
  onSubmit: (event: SubmitEvent) => void;
}) {
  const { steps, overlap } = props.parts;
  let dialog: HTMLFormElement | undefined;
  useDialogFocus(() => dialog);
  return (
    <form
      ref={dialog}
      hidden={steps.tree()}
      class={cx(styles.form, props.form.dragging && styles.dragging)}
      role="dialog"
      aria-modal="true"
      aria-labelledby={NEW_PROJECT_TITLE_ID}
      onSubmit={props.onSubmit}
    >
      <Head kind={props.kind[0]()} onKind={props.kind[1]} />
      <Body
        form={props.form}
        kind={props.kind[0]()}
        {...props.parts}
        gitFields={props.parts.fields.gitFields}
        layout={steps}
      />
      <Foot
        onClose={props.form.onClose}
        covered={overlap.covered() !== null}
        group={steps.layout() === LAYOUT.group}
      />
    </form>
  );
}

/** The modal window "New project" (mock 24, variant C as a centred dialog, mock 106 B): source,
 * the choice between one project and several sub projects, name, and for a Git source branch and
 * login. Esc and "Cancel" close it; with no project it stays open. */
export function NewProjectForm(props: NewProjectFormProps) {
  const [kind, setKind] = useKind(() => props.source);
  const name = useName(() => props.source);
  const overlap = useOverlap(kind, () => props.source);
  const fields = useValues(props, kind);
  const steps = useLayout();
  const submit = useSubmit(props, fields, steps, [name.sent, overlap.covered]);
  onMount(() => {
    void refreshCredentials();
    void readFolderDialog();
  });
  return (
    <Portal>
      <Show when={steps.tree()}>
        <TreeStep form={props} fields={fields} steps={steps} name={name.name()} />
      </Show>
      <div class={styles.scrim} hidden={steps.tree()} />
      <Window
        form={props}
        kind={[kind, setKind]}
        parts={{ name, fields, steps, overlap }}
        onSubmit={submit}
      />
    </Portal>
  );
}
