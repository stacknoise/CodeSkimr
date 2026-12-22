import { createSignal, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, DangerButton } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { TextInput } from "../../shared/ui/TextInput";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import {
  GIT_DEPTH_ALL,
  GIT_TICKET_ROWS,
  GIT_DEPTH_MONTHS,
  GIT_DISPLAYS,
  GIT_DISPLAYS_WITHOUT_NAMES,
  NEW_LINE,
  type GitDisplay,
} from "./consts";
import { FailureDetails } from "./FailureDetails";
import { failureText } from "./failure";
import { createGitHistory, depthId, depthMonths, type GitHistory } from "./gitHistory";
import type { ProjectRow } from "./types";
import styles from "./GitHistoryTab.module.css";

/** The depths of the dropdown, in the language that is shown now. */
const depths = () => [
  ...GIT_DEPTH_MONTHS.map((months) => ({
    id: String(months),
    text: t(I18N_KEYS.PROJECTS_GIT_DEPTH_MONTHS, { months }),
  })),
  { id: GIT_DEPTH_ALL, text: t(I18N_KEYS.PROJECTS_GIT_DEPTH_ALL) },
];

type Git = ReturnType<typeof createGitHistory>;

/** A question in the page before something that cannot be taken back: what it means, the button
 * that does it and the button that drops it. */
function Question(props: {
  title: MessageKey;
  text: MessageKey;
  confirm: MessageKey;
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div class={styles.confirm} role="group" aria-label={t(props.title)}>
      <p class={styles.muted}>{t(props.text)}</p>
      <div class={styles.actions}>
        <DangerButton small disabled={props.busy} onClick={props.onConfirm}>
          {t(props.confirm)}
        </DangerButton>
        <Button small onClick={props.onCancel}>
          {t(I18N_KEYS.PROJECTS_GIT_CANCEL)}
        </Button>
      </div>
    </div>
  );
}

/** The question before names may leave the program: it is asked once and in words. */
function NamesQuestion(props: { git: Git; done: () => void }) {
  return (
    <Question
      title={I18N_KEYS.PROJECTS_GIT_NAMES_ASK_TITLE}
      text={I18N_KEYS.PROJECTS_GIT_NAMES_ASK}
      confirm={I18N_KEYS.PROJECTS_GIT_NAMES_ALLOW}
      busy={props.git.busy()}
      onConfirm={() => void props.git.save({ names_in_exports: true }, true).then(props.done)}
      onCancel={props.done}
    />
  );
}

/** The question before a display without names erases the stored names. */
function ErasesQuestion(props: { git: Git; next: GitDisplay; done: () => void }) {
  return (
    <Question
      title={I18N_KEYS.PROJECTS_GIT_ERASE_ASK_TITLE}
      text={I18N_KEYS.PROJECTS_GIT_ERASE_ASK}
      confirm={I18N_KEYS.PROJECTS_GIT_ERASE_CONFIRM}
      busy={props.git.busy()}
      onConfirm={() => void props.git.save({ display: props.next }).then(props.done)}
      onCancel={props.done}
    />
  );
}

/** Whether choosing `next` erases names that are stored now. */
function erasesNames(data: GitHistory, next: GitDisplay): boolean {
  return (
    data.authors > 0 &&
    !GIT_DISPLAYS_WITHOUT_NAMES.includes(data.display) &&
    GIT_DISPLAYS_WITHOUT_NAMES.includes(next)
  );
}

/** The dropdowns of the depth and of the display of the authors, with the hint of the display. A
 * display without names asks first when names are stored. */
function Choices(props: { git: Git; data: GitHistory }) {
  const [erasing, setErasing] = createSignal<GitDisplay | null>(null);
  const display = () => props.data.display;
  const choose = (next: GitDisplay) =>
    erasesNames(props.data, next) ? setErasing(next) : void props.git.save({ display: next });
  return (
    <>
      <div class={styles.choices}>
        <ChoiceSelect
          label={t(I18N_KEYS.PROJECTS_GIT_DEPTH)}
          options={depths()}
          ordered
          value={depthId(props.data.depth_months)}
          onChange={(id) => void props.git.save({ depth_months: depthMonths(id) })}
        />
        <ChoiceSelect
          label={t(I18N_KEYS.PROJECTS_GIT_DISPLAY)}
          options={GIT_DISPLAYS.map((option) => ({ id: option.id, text: t(option.text) }))}
          ordered
          value={display()}
          onChange={choose}
        />
      </div>
      <p class={styles.muted}>
        {GIT_DISPLAYS_WITHOUT_NAMES.includes(display())
          ? t(I18N_KEYS.PROJECTS_GIT_DISPLAY_ERASES)
          : t(I18N_KEYS.PROJECTS_GIT_DISPLAY_HINT)}
      </p>
      <Show when={erasing()}>
        {(next) => <ErasesQuestion git={props.git} next={next()} done={() => setErasing(null)} />}
      </Show>
    </>
  );
}

/** The switch for names in exports; switching it on asks first. */
function NamesSwitch(props: { git: Git; data: GitHistory }) {
  const [asking, setAsking] = createSignal(false);
  return (
    <>
      <ToggleSwitch
        checked={props.data.names_in_exports}
        disabled={props.git.busy()}
        onChange={(on) => (on ? setAsking(true) : void props.git.save({ names_in_exports: false }))}
      >
        {t(I18N_KEYS.PROJECTS_GIT_NAMES_IN_EXPORTS)}
      </ToggleSwitch>
      <Show when={asking() && !props.data.names_in_exports}>
        <NamesQuestion git={props.git} done={() => setAsking(false)} />
      </Show>
    </>
  );
}

/** The card with the settings: on or off, depth, display of the authors, names in exports. */
function SettingsCard(props: { git: Git; data: GitHistory }) {
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.PROJECTS_GIT_READ)}>
      <ToggleSwitch
        checked={props.data.enabled}
        disabled={props.git.busy()}
        onChange={(enabled) => void props.git.save({ enabled })}
      >
        <strong>{t(I18N_KEYS.PROJECTS_GIT_READ)}</strong>
      </ToggleSwitch>
      <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_GIT_READ_HINT)}</p>
      <Choices git={props.git} data={props.data} />
      <NamesSwitch git={props.git} data={props.data} />
    </section>
  );
}

/** The question before the history is deleted. */
function ClearQuestion(props: { git: Git; done: () => void }) {
  return (
    <Question
      title={I18N_KEYS.PROJECTS_GIT_CLEAR_ASK_TITLE}
      text={I18N_KEYS.PROJECTS_GIT_CLEAR_ASK}
      confirm={I18N_KEYS.PROJECTS_GIT_CLEAR_CONFIRM}
      busy={props.git.busy()}
      onConfirm={() => void props.git.clear().then(props.done)}
      onCancel={props.done}
    />
  );
}

/** The buttons of the stored history: read it now, delete it after a question. */
function Actions(props: { git: Git; enabled: boolean }) {
  const [asking, setAsking] = createSignal(false);
  return (
    <>
      <div class={styles.actions}>
        <Button
          small
          disabled={!props.enabled || props.git.busy()}
          title={props.enabled ? undefined : t(I18N_KEYS.PROJECTS_GIT_UPDATE_OFF)}
          onClick={() => void props.git.update()}
        >
          {t(I18N_KEYS.PROJECTS_GIT_UPDATE)}
        </Button>
        <DangerButton small disabled={props.git.busy()} onClick={() => setAsking(true)}>
          {t(I18N_KEYS.PROJECTS_GIT_CLEAR)}
        </DangerButton>
      </div>
      <Show when={asking()}>
        <ClearQuestion git={props.git} done={() => setAsking(false)} />
      </Show>
    </>
  );
}

/** The card with what is stored and where it comes from. Switching the reading off deletes
 * nothing, and the card says so. */
function StoredCard(props: { git: Git; data: GitHistory }) {
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.PROJECTS_GIT_STORED)}>
      <h3 class={styles.label}>{t(I18N_KEYS.PROJECTS_GIT_STORED)}</h3>
      <p class={styles.numbers}>
        {t(I18N_KEYS.PROJECTS_GIT_COUNTS, {
          commits: props.data.commits,
          authors: props.data.authors,
        })}
      </p>
      <Actions git={props.git} enabled={props.data.enabled} />
      <Show when={props.git.started() !== null}>
        <p role="status" class={styles.muted}>
          {props.git.started() === true
            ? t(I18N_KEYS.PROJECTS_GIT_STARTED)
            : t(I18N_KEYS.PROJECTS_GIT_NOT_STARTED)}
        </p>
      </Show>
      <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_GIT_OFF_KEEPS)}</p>
      <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_GIT_HASHES)}</p>
    </section>
  );
}

/** The lines of a text as the list it holds: trimmed, without empty lines. */
function linesOf(text: string): string[] {
  return text
    .split(NEW_LINE)
    .map((line) => line.trim())
    .filter((line) => line !== "");
}

/** The card with the own ticket patterns (one expression per line, none means the built-in rule)
 * and the link template with `{id}`. Nothing is asked of a tracker. */
function TicketsCard(props: { git: Git; data: GitHistory }) {
  const [patterns, setPatterns] = createSignal(props.data.ticket_patterns.join(NEW_LINE));
  const [link, setLink] = createSignal(props.data.ticket_link);
  const unchanged = () =>
    linesOf(patterns()).join(NEW_LINE) === props.data.ticket_patterns.join(NEW_LINE) &&
    link().trim() === props.data.ticket_link;
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.PROJECTS_GIT_TICKETS)}>
      <h3 class={styles.label}>{t(I18N_KEYS.PROJECTS_GIT_TICKETS)}</h3>
      <label class={styles.field}>
        <span>{t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERNS)}</span>
        <textarea
          class={styles.lines}
          rows={GIT_TICKET_ROWS}
          spellcheck={false}
          value={patterns()}
          onInput={(event) => setPatterns(event.currentTarget.value)}
        />
      </label>
      <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERNS_HINT)}</p>
      <label class={styles.field}>
        <span>{t(I18N_KEYS.PROJECTS_GIT_TICKET_LINK)}</span>
        <TextInput mono value={link()} onInput={(event) => setLink(event.currentTarget.value)} />
      </label>
      <p class={styles.muted}>{t(I18N_KEYS.PROJECTS_GIT_TICKET_LINK_HINT)}</p>
      <Button
        disabled={props.git.busy() || unchanged()}
        onClick={() =>
          void props.git.save({
            ticket_patterns: linesOf(patterns()),
            ticket_link: link().trim(),
          })
        }
      >
        {t(I18N_KEYS.PROJECTS_GIT_TICKETS_SAVE)}
      </Button>
    </section>
  );
}

/** The tab "Git history" of the project page (mock 128, ADR 0263): the reading is off by default
 * and per project; what is stored stays when it is switched off. */
export function GitHistoryTab(props: { row: ProjectRow }) {
  const git = createGitHistory(() => props.row.id);
  return (
    <div class={styles.tab}>
      <Show when={git.data()}>
        {(data) => (
          <>
            <SettingsCard git={git} data={data()} />
            <TicketsCard git={git} data={data()} />
            <StoredCard git={git} data={data()} />
          </>
        )}
      </Show>
      <Show when={git.failure()}>
        {(failure) => (
          <div role="alert" class={styles.card}>
            <p>{failureText(failure())}</p>
            <FailureDetails failure={failure()} />
          </div>
        )}
      </Show>
    </div>
  );
}
