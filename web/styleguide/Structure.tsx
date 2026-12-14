import { createSignal } from "solid-js";
import { SidePanelHead } from "../src/shared/layout/SidePanel";
import syntax from "../src/shared/code/Syntax.module.css";
import { ActionMenu } from "../src/shared/ui/ActionMenu";
import { Button, DangerFilledButton } from "../src/shared/ui/Button";
import { Facts } from "../src/shared/ui/Facts";
import { FoldSummary } from "../src/shared/ui/FoldSummary";
import { SwitchMenu } from "../src/shared/ui/SwitchMenu";
import { TabBar } from "../src/shared/ui/TabBar";
import { CODE_TEXT as C, NAV_TEXT, NOTES_COUNT, PANEL_TEXT, SECTIONS } from "./consts";
import { Section } from "./Section";
import styles from "./Guide.module.css";

const TABS = [
  { id: NAV_TEXT.info, label: NAV_TEXT.info },
  { id: NAV_TEXT.notes, label: NAV_TEXT.notes, count: NOTES_COUNT },
  { id: NAV_TEXT.tasks, label: NAV_TEXT.tasks, off: NAV_TEXT.tasksOff },
];
const NO_ACTION = () => undefined;
const ACTIONS = [
  { id: NAV_TEXT.from, label: NAV_TEXT.from, onSelect: NO_ACTION },
  { id: NAV_TEXT.to, label: NAV_TEXT.to, onSelect: NO_ACTION },
];

/** The two menus: the switches of a diagram toolbar and a menu of actions. */
function Menus() {
  const [weights, setWeights] = createSignal(true);
  const [cycles, setCycles] = createSignal(false);
  const items = () => [
    { id: NAV_TEXT.weights, label: NAV_TEXT.weights, checked: weights(), onChange: setWeights },
    { id: NAV_TEXT.cycles, label: NAV_TEXT.cycles, checked: cycles(), onChange: setCycles },
    {
      id: NAV_TEXT.violations,
      label: NAV_TEXT.violations,
      checked: false,
      onChange: setCycles,
      off: NAV_TEXT.violationsOff,
    },
  ];
  return (
    <div class={styles.menus}>
      <SwitchMenu label={NAV_TEXT.display} items={items()} />
      <ActionMenu label={NAV_TEXT.path} items={ACTIONS} />
    </div>
  );
}

/** Tabs, menus and folding areas. */
export function Navigation() {
  const [tab, setTab] = createSignal(NAV_TEXT.info);
  return (
    <Section info={SECTIONS.tabs}>
      <div class={`${styles.col} ${styles.full}`}>
        <TabBar tabs={TABS} current={tab()} idPrefix={NAV_TEXT.tabPrefix} onSelect={setTab} />
        <Menus />
        <details>
          <FoldSummary>{NAV_TEXT.fold}</FoldSummary>
          <p>{NAV_TEXT.foldText}</p>
        </details>
      </div>
    </Section>
  );
}

const FACTS = [
  { label: PANEL_TEXT.layer, value: PANEL_TEXT.domain },
  { label: PANEL_TEXT.file, value: PANEL_TEXT.filePath },
  { label: PANEL_TEXT.lines, value: PANEL_TEXT.range },
];

/** The details of a selection and the dialog. */
export function Panels() {
  return (
    <Section info={SECTIONS.panel}>
      <div class={styles.panel}>
        <SidePanelHead kind={PANEL_TEXT.kind} title={PANEL_TEXT.title} code />
        <Facts items={FACTS} />
        <div>
          <Button small>{PANEL_TEXT.open}</Button>
        </div>
      </div>
      <div class={styles.scrim}>
        <div class={styles.dialog} role="dialog" aria-labelledby={PANEL_TEXT.dialogId}>
          <h3 id={PANEL_TEXT.dialogId}>{PANEL_TEXT.dialogTitle}</h3>
          <span>{PANEL_TEXT.dialogText}</span>
          <div class={styles.foot}>
            <Button>{PANEL_TEXT.cancel}</Button>
            <DangerFilledButton>{PANEL_TEXT.remove}</DangerFilledButton>
          </div>
        </div>
      </div>
    </Section>
  );
}

/** Syntax colours of code. */
export function CodeColours() {
  return (
    <Section info={SECTIONS.code}>
      <pre class={styles.pre}>
        <span class={syntax.comment}>{C.comment}</span>
        {C.newline}
        <span class={syntax.keyword}>{C.fn}</span>
        {C.space}
        <span class={syntax.function}>{C.name}</span>
        {C.params}
        <span class={syntax.type}>{C.item}</span>
        {C.open}
        {C.newline}
        {C.indent}
        <span class={syntax.attribute}>{C.attribute}</span>
        {C.newline}
        {C.indent}
        <span class={syntax.keyword}>{C.let}</span>
        {C.label}
        <span class={syntax.string}>{C.string}</span>
        {C.semi}
        {C.space}
        <span class={syntax.keyword}>{C.let}</span>
        {C.n}
        <span class={syntax.number}>{C.number}</span>
        {C.semi}
        {C.newline}
        {C.close}
      </pre>
    </Section>
  );
}
