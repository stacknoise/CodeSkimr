import { Icon } from "../../shared/ui/Icon";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { DIALOG, ICON, ICON_SIZE, KIND } from "./consts";
import { indexOfRule, inputOf } from "./edit";
import { openDialog, saveRules } from "./editor";
import type { RuleOut, RulesOut } from "./types";
import styles from "./RulesScreen.module.css";

/** The dialog that changes a rule of this kind; the cycle rule is a switch and has none. */
function changeDialog(rule: RuleOut) {
  if (rule.kind === KIND.layers) {
    return DIALOG.layers;
  }
  return rule.kind === KIND.forbid ? DIALOG.forbid : DIALOG.publicApi;
}

/** The switch of the cycle rule: the rule has no setting but on and off, so it gets a switch in
 * place of the pen and the bin. Off, the card stays so that it can be switched on again. */
export function CyclesSwitch(props: { project: number; data: RulesOut }) {
  return (
    <ToggleSwitch
      checked={props.data.cycles}
      label={t(I18N_KEYS.RULES_CYCLES_SWITCH)}
      title={t(I18N_KEYS.RULES_CYCLES_SWITCH_HINT)}
      onChange={(on) => void saveRules({ ...inputOf(props.project, props.data), cycles: on })}
    />
  );
}

/** The pen and the bin at the right of a rule card (mock 41, ADR 0112): the pen opens the dialog
 * that changes the rule, the bin the one that asks before the rule is removed. */
export function RuleActions(props: { project: number; data: RulesOut; rule: RuleOut }) {
  const index = () => indexOfRule(props.data, props.rule);
  if (props.rule.kind === KIND.cycles) {
    return <CyclesSwitch project={props.project} data={props.data} />;
  }
  return (
    <span class={styles.ruleActions}>
      <Button
        icon
        title={t(I18N_KEYS.RULES_EDIT)}
        aria-label={`${t(I18N_KEYS.RULES_EDIT)} ${props.rule.id}`}
        onClick={() =>
          void openDialog(props.project, {
            kind: changeDialog(props.rule),
            index: index(),
            rule: props.rule,
          })
        }
      >
        <Icon name={ICON.pen} size={ICON_SIZE} />
      </Button>
      <Button
        icon
        title={t(I18N_KEYS.RULES_DELETE)}
        aria-label={`${t(I18N_KEYS.RULES_DELETE)} ${props.rule.id}`}
        onClick={() =>
          void openDialog(props.project, { kind: DIALOG.remove, index: index(), rule: props.rule })
        }
      >
        <Icon name={ICON.bin} size={ICON_SIZE} />
      </Button>
    </span>
  );
}
