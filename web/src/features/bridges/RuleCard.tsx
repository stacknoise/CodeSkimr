import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { languageName } from "../projects/format";
import { Button, DangerButton } from "../../shared/ui/Button";
import { GLOB_JOIN, KINDS, SIDE_JOIN, TOO_WIDE_CODE } from "./consts";
import { openDialog } from "./dialog";
import { nameOfFolder, Plaque, Waiting } from "./MainParts";
import type { RuleOut, SideOut } from "./types";
import styles from "./BridgesScreen.module.css";

/** A side in words: its language and its globs, as the file has them. */
export function sideText(side: SideOut): string {
  const language = side.language ? languageName(side.language) : null;
  const globs = [...(side.paths ?? []), ...(side.symbols ?? [])].join(GLOB_JOIN);
  return [language, globs].filter((part) => part !== null && part !== "").join(SIDE_JOIN);
}

/** One side of a rule: what it is called and what it names. */
function Side(props: { label: string; side: SideOut }) {
  return (
    <div class={styles.side}>
      <span class={styles.sideLabel}>{props.label}</span>
      <br />
      <Show when={props.side.project}>{(folder) => <Plaque name={nameOfFolder(folder())} />}</Show>
      <span class={styles.mono}>{sideText(props.side)}</span>
    </div>
  );
}

/** The buttons that change or delete the rule at `index`. They write only the project file, so
 * a scan that runs does not switch them off (docs/ui.md). */
function Buttons(props: { index: number }) {
  return (
    <div class={styles.buttons}>
      <Button onClick={() => openDialog({ index: props.index, draft: null, remove: false })}>
        {t(I18N_KEYS.BRIDGES_CHANGE)}
      </Button>
      <DangerButton onClick={() => openDialog({ index: props.index, draft: null, remove: true })}>
        {t(I18N_KEYS.BRIDGES_DELETE)}
      </DangerButton>
    </div>
  );
}

/** The name of the rule with its kind and how many links it made, or that it was too wide. */
function Title(props: { rule: RuleOut }) {
  const kind = () => KINDS.find((candidate) => candidate.id === props.rule.kind);
  const kindLabel = () => {
    const known = kind();
    return known ? t(known.label) : props.rule.kind;
  };
  const wide = () => props.rule.code === TOO_WIDE_CODE;
  return (
    <div class={styles.name}>
      {props.rule.name}
      <span class={styles.badge}>{kindLabel()}</span>
      <Show
        when={wide()}
        fallback={
          <span class={styles.badge}>
            {t(I18N_KEYS.BRIDGES_LINK_COUNT, { count: props.rule.links })}
          </span>
        }
      >
        <span class={styles.wide} title={t(I18N_KEYS.BRIDGES_TOO_WIDE_HINT)}>
          {t(I18N_KEYS.BRIDGES_TOO_WIDE, { code: props.rule.code ?? "" })}
        </span>
      </Show>
    </div>
  );
}

/** The rule with its kind, links, contract, both sides and the buttons that change or delete it.
 */
export function RuleCard(props: { rule: RuleOut; index: number }) {
  return (
    <div class={styles.rule}>
      <div class={styles.main}>
        <Title rule={props.rule} />
        <div class={styles.contract}>{props.rule.contract}</div>
        <div class={styles.sides}>
          <Side label={t(I18N_KEYS.BRIDGES_PROVIDER)} side={props.rule.provider} />
          <span class={styles.arrow}>←</span>
          <Side label={t(I18N_KEYS.BRIDGES_CONSUMER)} side={props.rule.consumer} />
        </div>
        <Waiting rule={props.rule} />
        <Show when={props.rule.reason}>
          <div class={styles.contract}>{props.rule.reason}</div>
        </Show>
      </div>
      <Buttons index={props.index} />
    </div>
  );
}
