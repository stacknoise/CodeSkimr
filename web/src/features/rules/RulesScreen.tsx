import { useLiveRefresh } from "../../shared/live/refresh";
import { createEffect, createSignal, For, on, onCleanup, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { SlowLoad } from "../../shared/ui/SlowLoad";
import { Button } from "../../shared/ui/Button";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { projectLanguages } from "../projects/languages";
import { BaselineEntriesDialog } from "../conventions/BaselineEntriesDialog";
import { ENTRIES_TAB } from "../conventions/consts";
import { conventionsAnswer } from "../conventions/conventions";
import { JudgedOn } from "../../shared/certainty/JudgedOn";
import {
  heldNow,
  holdFailed,
  holdState,
  loadRules,
  openedNow,
  openFailed,
  offReason,
  openProjectFile,
  resetRules,
  rulesData,
  rulesFailure,
  rulesLanguage,
  setRulesLanguage,
} from "./rules";
import { closeDialog, dialogTarget } from "./editor";
import { AgentWriteSetting } from "./AgentWriteSetting";
import { RuleCard } from "./RuleCard";
import { PossibleViolations } from "./PossibleViolations";
import { CyclesSwitch, RuleActions } from "./RuleActions";
import { AddMenu } from "./AddMenu";
import { RuleDialog } from "./RuleDialog";
import { KIND } from "./consts";
import type { RuleOut, RulesOut } from "./types";
import styles from "./RulesScreen.module.css";

/** One number of the strip above the rules, with what it counts. */
function Figure(props: { value: string; label: string }) {
  return (
    <div class={styles.figure}>
      <span class={styles.figureValue}>{props.value}</span>
      <span class={styles.figureLabel}>{props.label}</span>
    </div>
  );
}

/** The four numbers: kept rules, new violations, old burdens, resolved ones. */
function Summary(props: { data: RulesOut }) {
  const kept = () => props.data.rules.filter((rule) => rule.violations.length === 0).length;
  const held = () => props.data.held_on;
  return (
    <div class={styles.summary}>
      <Figure
        value={t(I18N_KEYS.RULES_KEPT_COUNT, { count: kept() })}
        label={t(I18N_KEYS.RULES_KEPT_LABEL)}
      />
      <Figure
        value={t(I18N_KEYS.RULES_FAILING_COUNT, { count: props.data.new })}
        label={t(I18N_KEYS.RULES_FAILING_LABEL)}
      />
      <Show
        when={held()}
        fallback={
          <Figure value={t(I18N_KEYS.RULES_HELD_NONE)} label={t(I18N_KEYS.RULES_HELD_NONE_LABEL)} />
        }
      >
        {(date) => (
          <Figure
            value={t(I18N_KEYS.RULES_HELD_COUNT, { count: props.data.old, date: date() })}
            label={t(I18N_KEYS.RULES_HELD_LABEL)}
          />
        )}
      </Show>
      <Show when={held()}>
        <Figure
          value={t(I18N_KEYS.RULES_RESOLVED_COUNT, { count: props.data.resolved })}
          label={t(I18N_KEYS.RULES_RESOLVED_LABEL)}
        />
      </Show>
    </div>
  );
}

/** The card of the cycle rule while it is off: it has no violations to show, only the switch that
 * turns it on. Only a folder project has a project file to switch it in. */
const OFF_CYCLES: RuleOut = {
  id: KIND.cycles,
  kind: KIND.cycles,
  from: "",
  to: "",
  internal: [],
  reason: null,
  allowed: [],
  violations: [],
  new: 0,
};

/** Whether the card of the switched-off cycle rule is shown: the rule is off and the project file
 * can be written, so the switch has a place to act. */
const offCardShown = (data: RulesOut): boolean => !data.cycles && data.holdable;

/** The rules of an answer, or the reason why there are none to show. */
function Answer(props: { data: RulesOut; project: number | null }) {
  const project = (): number | null => props.project;
  return (
    <Show
      when={props.data.scanned}
      fallback={<p class={styles.note}>{t(I18N_KEYS.RULES_NOT_SCANNED)}</p>}
    >
      <Show
        when={props.data.rules.length > 0 || offCardShown(props.data)}
        fallback={<p class={styles.note}>{t(I18N_KEYS.RULES_NONE)}</p>}
      >
        <Summary data={props.data} />
        <Show when={offCardShown(props.data) ? project() : null}>
          {(id) => (
            <RuleCard
              rule={OFF_CYCLES}
              off
              actions={<CyclesSwitch project={id()} data={props.data} />}
            />
          )}
        </Show>
        <For each={props.data.rules}>
          {(rule) => (
            <RuleCard
              rule={rule}
              actions={
                <Show when={props.data.holdable ? project() : null}>
                  {(id) => <RuleActions project={id()} data={props.data} rule={rule} />}
                </Show>
              }
            />
          )}
        </For>
        <PossibleViolations data={props.data} />
        <JudgedOn project={props.project} />
      </Show>
    </Show>
  );
}

/** The button that holds the state, with what it did. A Git project has no project file to put
 * the file next to, so the button is off there. */
function HoldButton(props: { project: number; answer: RulesOut | null }) {
  const [busy, setBusy] = createSignal(false);
  const hold = async () => {
    setBusy(true);
    await holdState(props.project);
    setBusy(false);
  };
  return (
    <Button
      disabled={busy() || props.answer?.holdable !== true || props.answer.scanned !== true}
      title={
        offReason(props.answer, I18N_KEYS.RULES_HOLD_GIT) ??
        t(props.answer?.scanned === false ? I18N_KEYS.RULES_NOT_SCANNED : I18N_KEYS.RULES_HOLD_HINT)
      }
      onClick={hold}
    >
      {t(I18N_KEYS.RULES_HOLD)}
    </Button>
  );
}

/** The button that opens the entries of the baseline with the tab of the rules; off, with the
 * reason, for a project without a folder and while the baseline is empty. */
function EntriesButton(props: { project: number; answer: RulesOut | null }) {
  const [open, setOpen] = createSignal(false);
  const empty = () => (props.answer?.held_on ?? null) === null;
  const off = () => props.answer?.holdable !== true || empty();
  return (
    <>
      <Button
        disabled={off()}
        title={
          offReason(props.answer, I18N_KEYS.RULES_HOLD_GIT) ??
          t(empty() ? I18N_KEYS.RULES_ENTRIES_NONE : I18N_KEYS.CONVENTIONS_ENTRIES_OPEN_HINT)
        }
        onClick={() => setOpen(true)}
      >
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_OPEN)}
      </Button>
      <Show when={open()}>
        <BaselineEntriesDialog
          project={props.project}
          answer={conventionsAnswer()}
          tab={ENTRIES_TAB.rules}
          onClose={() => {
            setOpen(false);
            void loadRules(props.project);
          }}
        />
      </Show>
    </>
  );
}

/** The button that opens the project file with the program of the system. Like holding the state
 * it needs a folder project. */
function OpenButton(props: { project: number; answer: RulesOut | null }) {
  const [busy, setBusy] = createSignal(false);
  const open = async () => {
    setBusy(true);
    await openProjectFile(props.project);
    setBusy(false);
  };
  return (
    <Button
      disabled={busy() || props.answer?.holdable !== true}
      title={offReason(props.answer, I18N_KEYS.RULES_OPEN_GIT) ?? t(I18N_KEYS.RULES_OPEN_HINT)}
      onClick={open}
    >
      {t(I18N_KEYS.RULES_OPEN)}
    </Button>
  );
}

/** What opening the project file did: that it was created, or why it failed. */
function OpenResult() {
  return (
    <>
      <Show when={openedNow()?.created}>
        <p class={styles.note} role="status">
          {t(I18N_KEYS.RULES_OPEN_CREATED, { file: openedNow()?.file ?? "" })}
        </p>
      </Show>
      <Show when={openFailed() !== undefined}>
        <div class={styles.alert} role="alert">
          {openFailed() === null
            ? t(I18N_KEYS.RULES_OPEN_FAILED)
            : errorText(openFailed() as ErrorCode)}
        </div>
      </Show>
    </>
  );
}

/** What holding the state did: the day and how many old burdens the file has now, or why it
 * failed. */
function HoldResult() {
  return (
    <>
      <Show when={heldNow()}>
        {(done) => (
          <p class={styles.note} role="status">
            {t(I18N_KEYS.RULES_HOLD_DONE, { date: done().held_on, count: done().entries })}
          </p>
        )}
      </Show>
      <Show when={holdFailed() !== undefined}>
        <div class={styles.alert} role="alert">
          {holdFailed() === null
            ? t(I18N_KEYS.RULES_HOLD_FAILED)
            : errorText(holdFailed() as ErrorCode)}
        </div>
      </Show>
    </>
  );
}

/** The dialog that changes a rule, while one is open. */
function Dialog() {
  return (
    <Show when={dialogTarget()}>
      {(target) => (
        <Show when={rulesData()}>
          {(data) => (
            <RuleDialog project={activeProject() as number} data={data()} target={target()} />
          )}
        </Show>
      )}
    </Show>
  );
}

/** The head of the screen: the title and the buttons. */
function Header() {
  return (
    <header class={styles.header}>
      <div>
        <h1>{t(I18N_KEYS.RULES_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.RULES_SUBTITLE)}</p>
      </div>
      <Show when={activeProject()}>
        {(project) => (
          <div class={styles.actions}>
            <LanguageSelect
              languages={projectLanguages(project())}
              value={rulesLanguage()}
              onChange={(language) => void setRulesLanguage(project(), language)}
            />
            <AddMenu project={project()} data={rulesData()} />
            <OpenButton project={project()} answer={rulesData()} />
            <EntriesButton project={project()} answer={rulesData()} />
            <HoldButton project={project()} answer={rulesData()} />
          </div>
        )}
      </Show>
    </header>
  );
}

/** Whether the rules are still being read: neither an answer nor a failure is there. */
const reading = (): boolean => rulesData() === null && rulesFailure() === null;

/** The head, the messages and the rules with their dialogs. */
function RulesBody() {
  return (
    <>
      <Header />
      <Show
        when={activeProject()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.RULES_NO_PROJECT)}</p>}
      >
        <Show when={rulesData()?.holdable}>
          <AgentWriteSetting project={activeProject() as number} />
        </Show>
        <LoadFailure failure={rulesFailure()} fallback={I18N_KEYS.RULES_LOAD_FAILED} />
        <Show when={reading()}>
          <SlowLoad waiting={reading} />
        </Show>
        <HoldResult />
        <OpenResult />
        <Show when={rulesData()}>
          {(data) => <Answer data={data()} project={activeProject()} />}
        </Show>
        <Dialog />
      </Show>
    </>
  );
}

/** The screen "Rules": every architecture rule of the project with its violations (ADR 0104), the
 * dialogs that create, change and delete them (ADR 0112). */
export function RulesScreen() {
  createEffect(
    on(activeProject, (id) => {
      resetRules();
      if (id !== null) {
        void loadRules(id);
      }
    }),
  );
  useLiveRefresh(activeProject, (id) => loadRules(id, true));
  onCleanup(() => {
    resetRules();
    closeDialog();
  });
  return <RulesBody />;
}
