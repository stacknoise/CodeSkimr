import { createEffect, createSignal, For, on, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { compareValues, type SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { Icon } from "../../shared/ui/Icon";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { SOURCE_KIND } from "../projects/consts";
import { projects } from "../projects/projects";
import { BareButton } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import {
  CODE,
  LIMIT_UNIT,
  OPEN_ICON,
  RULE_COLUMN,
  RULE_COLUMNS,
  RULE_NUMBER_COLUMNS,
  RULES_TABLE_KEY,
  type RuleColumn,
} from "./consts";
import { LiteralsDialog, sameEntries } from "./LiteralsDialog";
import { RuleLimitDialog } from "./RuleLimitDialog";
import { limitText, meaningOf, nameOf } from "./ruleTexts";
import {
  clearRuleSaveFailure,
  loadRuleSettings,
  ruleLoadFailed,
  ruleSaveFailed,
  ruleSettingsOf,
  saveRuleChanges,
} from "./ruleSettings";
import { SEVERITIES, SEVERITY_LABEL } from "./severity";
import type { RuleSetting, RuleSettingsOut, Severity } from "./types";
import { sortOfRules, sortRulesBy } from "./view";
import styles from "./ConventionsScreen.module.css";
import { ActionHead } from "../../shared/table/ActionHead";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";

const columns = createTableColumns(RULES_TABLE_KEY, RULE_COLUMNS, true);

/** The value of a rule in a column, for sorting. */
function valueOf(rule: RuleSetting, column: string): string | number | null {
  switch (column) {
    case RULE_COLUMN.on:
      return Number(rule.enabled);
    case RULE_COLUMN.meaning:
      return meaningOf(rule.id);
    case RULE_COLUMN.limit:
      return rule.value;
    case RULE_COLUMN.severity:
      return SEVERITIES.indexOf(rule.severity);
    default:
      return rule.id;
  }
}

function sorted(rules: readonly RuleSetting[]): RuleSetting[] {
  const by = sortOfRules();
  if (by === null) return [...rules];
  return [...rules].sort((a, b) =>
    compareValues(valueOf(a, by.column), valueOf(b, by.column), by.direction, currentLanguage()),
  );
}

const LABELS: Readonly<Record<RuleColumn, MessageKey>> = {
  [RULE_COLUMN.on]: I18N_KEYS.CONVENTIONS_RULES_COL_ON,
  [RULE_COLUMN.rule]: I18N_KEYS.CONVENTIONS_RULES_COL_RULE,
  [RULE_COLUMN.meaning]: I18N_KEYS.CONVENTIONS_RULES_COL_MEANING,
  [RULE_COLUMN.limit]: I18N_KEYS.CONVENTIONS_RULES_COL_LIMIT,
  [RULE_COLUMN.severity]: I18N_KEYS.CONVENTIONS_RULES_COL_SEVERITY,
};

function Heads() {
  return (
    <thead>
      <tr>
        <For each={RULE_COLUMNS}>
          {(column) => (
            <SortHead
              columns={columns}
              id={column}
              label={t(LABELS[column])}
              sort={sortOfRules()}
              numeric={RULE_NUMBER_COLUMNS.includes(column)}
              onSort={sortRulesBy}
            />
          )}
        </For>
        <ActionHead />
      </tr>
    </thead>
  );
}

/** Why a rule cannot be changed here, `null` if it can. */
function lockedReason(rule: RuleSetting, git: boolean): MessageKey | null {
  if (git) return I18N_KEYS.CONVENTIONS_RULES_GIT;
  return rule.fixed ? I18N_KEYS.CONVENTIONS_RULES_FIXED : null;
}

/** How many numbers and texts the project lists; none while the lists are the standard ones. */
function changedEntries(settings: RuleSettingsOut): number {
  const standard =
    sameEntries(settings.allowed_numbers, settings.default_allowed_numbers) &&
    sameEntries(settings.allowed_strings, settings.default_allowed_strings);
  return standard ? 0 : settings.allowed_numbers.length + settings.allowed_strings.length;
}

/** The limit of a rule; one that is not the default is marked, with the default in its tooltip. */
function Limit(props: { rule: RuleSetting; allowed: number }) {
  const changed = () => props.rule.value !== props.rule.default;
  return (
    <Show
      when={props.rule.unit !== LIMIT_UNIT.none}
      fallback={
        <span class={styles.note}>
          {props.allowed > 0
            ? t(I18N_KEYS.CONVENTIONS_RULES_ALLOWED, { count: props.allowed })
            : "–"}
        </span>
      }
    >
      <span
        class={`${styles.limit} ${changed() ? styles.limitChanged : ""}`}
        title={
          changed()
            ? t(I18N_KEYS.CONVENTIONS_RULES_CHANGED, {
                default: limitText(props.rule, props.rule.default),
              })
            : undefined
        }
      >
        {limitText(props.rule, props.rule.value)}
      </span>
    </Show>
  );
}

/** The switch of a rule: it writes at once, and is off for a rule that follows the layers. */
function SwitchCell(props: { project: number; rule: RuleSetting; locked: MessageKey | null }) {
  return (
    <ToggleSwitch
      checked={props.rule.enabled}
      disabled={props.locked !== null}
      title={props.locked === null ? undefined : t(props.locked)}
      label={t(I18N_KEYS.CONVENTIONS_RULES_SWITCH, { code: nameOf(props.rule) })}
      onChange={() =>
        void saveRuleChanges(props.project, [{ id: props.rule.id, enabled: !props.rule.enabled }])
      }
    />
  );
}

/** The severity of a rule as a choice (mock 71, variant A); it writes at once, and the rows of one
 * code share it. The rule that follows the layers has one too (ADR 0161); only a project from Git
 * has none to change. */
function SeverityCell(props: { project: number; rule: RuleSetting; git: boolean }) {
  const choices = () => sortedOptions([...SEVERITIES], (severity) => t(SEVERITY_LABEL[severity]));
  return (
    <Select
      disabled={props.git}
      title={props.git ? t(I18N_KEYS.CONVENTIONS_RULES_GIT) : undefined}
      aria-label={t(I18N_KEYS.CONVENTIONS_RULES_SEVERITY, { code: nameOf(props.rule) })}
      onChange={(event) =>
        void saveRuleChanges(props.project, [
          {
            id: props.rule.id,
            enabled: props.rule.enabled,
            severity: event.currentTarget.value as Severity,
          },
        ])
      }
    >
      <For each={choices()}>
        {(severity) => (
          <option value={severity} selected={severity === props.rule.severity}>
            {t(SEVERITY_LABEL[severity])}
          </option>
        )}
      </For>
    </Select>
  );
}

/** The pen that opens the dialog of the limit; off, with the reason, where there is nothing to change. */
function EditButton(props: { rule: RuleSetting; locked: MessageKey | null; onEdit: () => void }) {
  const literals = () => props.rule.code === CODE.literals;
  const reason = (): MessageKey | null =>
    props.locked ??
    (props.rule.unit === LIMIT_UNIT.none && !literals()
      ? I18N_KEYS.CONVENTIONS_RULES_NO_LIMIT
      : null);
  const label = () =>
    literals() ? I18N_KEYS.CONVENTIONS_RULES_EDIT_LITERALS : I18N_KEYS.CONVENTIONS_RULES_EDIT;
  return (
    <BareButton
      class={styles.iconButton}
      disabled={reason() !== null}
      aria-label={t(label(), { code: nameOf(props.rule) })}
      title={t(reason() ?? label(), { code: nameOf(props.rule) })}
      onClick={props.onEdit}
    >
      <Icon name={OPEN_ICON} />
    </BareButton>
  );
}

function Row(props: {
  project: number;
  rule: RuleSetting;
  allowed: number;
  git: boolean;
  onEdit: (rule: RuleSetting) => void;
}) {
  const locked = () => lockedReason(props.rule, props.git);
  return (
    <tr class={props.rule.enabled ? undefined : styles.off}>
      <td>
        <SwitchCell project={props.project} rule={props.rule} locked={locked()} />
      </td>
      <td>
        <Pill tone={TONE.neutral} compact title={errorText(props.rule.code as ErrorCode)}>
          {props.rule.code}
        </Pill>
        <div class={styles.detail}>{errorText(props.rule.code as ErrorCode)}</div>
      </td>
      <td>{meaningOf(props.rule.id)}</td>
      <td>
        <Limit rule={props.rule} allowed={props.rule.code === CODE.literals ? props.allowed : 0} />
      </td>
      <td>
        <SeverityCell project={props.project} rule={props.rule} git={props.git} />
      </td>
      <td>
        <EditButton rule={props.rule} locked={locked()} onEdit={() => props.onEdit(props.rule)} />
      </td>
    </tr>
  );
}

/** The failure of reading or saving, with its code. */
function Failures() {
  const text = (code: ErrorCode | null, fallback: MessageKey) =>
    code === null ? t(fallback) : errorText(code);
  return (
    <>
      <Show when={ruleLoadFailed() !== undefined}>
        <div class={styles.alert} role="alert">
          {text(ruleLoadFailed() ?? null, I18N_KEYS.CONVENTIONS_RULES_FAILED)}
        </div>
      </Show>
      <Show when={ruleSaveFailed() !== undefined}>
        <div class={styles.alert} role="alert">
          {text(ruleSaveFailed() ?? null, I18N_KEYS.CONVENTIONS_RULES_SAVE_FAILED)}
        </div>
      </Show>
    </>
  );
}

/** The table itself: the heads and one row per rule. */
function Table(props: {
  project: number;
  settings: RuleSettingsOut;
  git: boolean;
  onEdit: (rule: RuleSetting) => void;
}) {
  return (
    <div class={styles.wrap}>
      <table
        class={styles.table}
        {...columns.attrs()}
        aria-label={t(I18N_KEYS.CONVENTIONS_RULES_TABLE_LABEL)}
      >
        <ColumnWidths columns={columns} />
        <Heads />
        <tbody>
          <For each={sorted(props.settings.rules)}>
            {(rule) => (
              <Row
                project={props.project}
                rule={rule}
                allowed={changedEntries(props.settings)}
                git={props.git}
                onEdit={props.onEdit}
              />
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** Reads the rules of the project when it is shown or changes; a Git project has no file. */
function useRulesOf(project: () => number, git: () => boolean): void {
  createEffect(
    on(project, (id) => {
      clearRuleSaveFailure();
      if (!git()) void loadRuleSettings(id);
    }),
  );
}

/** The dialog of a rule: the numbers and texts that the literal rule allows, or the limit. */
function EditDialog(props: { project: number; rule: RuleSetting; onClose: () => void }) {
  return (
    <Show
      when={props.rule.code === CODE.literals}
      fallback={
        <RuleLimitDialog project={props.project} rule={props.rule} onClose={props.onClose} />
      }
    >
      <LiteralsDialog
        project={props.project}
        rule={props.rule}
        numbers={ruleSettingsOf(props.project)?.allowed_numbers ?? []}
        strings={ruleSettingsOf(props.project)?.allowed_strings ?? []}
        defaultNumbers={ruleSettingsOf(props.project)?.default_allowed_numbers ?? []}
        defaultStrings={ruleSettingsOf(props.project)?.default_allowed_strings ?? []}
        onClose={props.onClose}
      />
    </Show>
  );
}

/** The rules of the convention check as a table under the findings (mock 55, variant A, ADR
 * 0134): each rule has a switch, what it checks and its limit, and a pen opens the dialog of the
 * limit. What is saved goes into the `.codeskimr.toml` of the project. */
export function RulesTable(props: { project: number }) {
  const [editing, setEditing] = createSignal<string | null>(null);
  const git = () => projects().find((row) => row.id === props.project)?.kind === SOURCE_KIND.git;
  useRulesOf(() => props.project, git);
  const editedRule = () =>
    ruleSettingsOf(props.project)?.rules.find((rule) => rule.id === editing());
  return (
    <section>
      <div class={styles.rulesHead}>
        <h2>{t(I18N_KEYS.CONVENTIONS_RULES_TITLE)}</h2>
        <span class={styles.note}>{t(I18N_KEYS.CONVENTIONS_RULES_SAVED_IN)}</span>
      </div>
      <Failures />
      <Show when={git()}>
        <p class={styles.note}>{t(I18N_KEYS.CONVENTIONS_RULES_GIT)}</p>
      </Show>
      <Show when={ruleSettingsOf(props.project)}>
        {(settings) => (
          <Table
            project={props.project}
            settings={settings()}
            git={git()}
            onEdit={(rule) => setEditing(rule.id)}
          />
        )}
      </Show>
      <p class={styles.note}>{t(I18N_KEYS.CONVENTIONS_RULES_FOOTNOTE)}</p>
      <Show when={editedRule()}>
        {(rule) => (
          <EditDialog project={props.project} rule={rule()} onClose={() => setEditing(null)} />
        )}
      </Show>
    </section>
  );
}
