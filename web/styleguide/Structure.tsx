import { createSignal } from "solid-js";
import { SidePanelHead } from "../src/shared/layout/SidePanel";
import syntax from "../src/shared/code/Syntax.module.css";
import { ActionMenu } from "../src/shared/ui/ActionMenu";
import { Button, DangerFilledButton } from "../src/shared/ui/Button";
import { Facts } from "../src/shared/ui/Facts";
import { FoldSummary } from "../src/shared/ui/FoldSummary";
import { SwitchMenu } from "../src/shared/ui/SwitchMenu";
import { TabBar } from "../src/shared/ui/TabBar";
import { Section } from "./Section";
import styles from "./Guide.module.css";

const TABS = [
  { id: "info", label: "Info" },
  { id: "notes", label: "Notes", count: 3 },
  { id: "tasks", label: "Tasks", off: "Select a symbol first" },
];

/** Tabs, menus and folding areas. */
export function Navigation() {
  const [tab, setTab] = createSignal("info");
  const [weights, setWeights] = createSignal(true);
  const [cycles, setCycles] = createSignal(false);
  return (
    <Section
      id="tabs"
      title="Tabs, menus and folding areas"
      component="TabBar, SwitchMenu, ActionMenu, FoldSummary"
      importPath="shared/ui/TabBar.tsx, SwitchMenu.tsx, ActionMenu.tsx, FoldSummary.tsx"
      rule="4, 5, 5a"
      usage={`<TabBar tabs={[{ id, label, count, off: reason }]} current={tab()} idPrefix="x-tab-" onSelect={setTab} />
<SwitchMenu label={t(I18N_KEYS.DISPLAY)} items={[{ id, label, checked, onChange, off: reason }]} />  // one "Display (n)" per diagram toolbar
<details><FoldSummary>{title}</FoldSummary>...</details>`}
      dos={[
        "Every diagram toolbar has the same Display menu, also with a single option.",
        "A tab that cannot be shown is greyed out with the reason.",
      ]}
      donts={["Own tab buttons.", "A details area without the shared arrow."]}
    >
      <div class={styles.col} style={{ width: "100%" }}>
        <TabBar tabs={TABS} current={tab()} idPrefix="guide-tab-" onSelect={setTab} />
        <div class={styles.menuHost} style={{ display: "flex", gap: "var(--space-16)" }}>
          <SwitchMenu
            label="Display"
            items={[
              { id: "weights", label: "Show weights", checked: weights(), onChange: setWeights },
              { id: "cycles", label: "Show cycles", checked: cycles(), onChange: setCycles },
              {
                id: "off",
                label: "Only violations",
                checked: false,
                onChange: setCycles,
                off: "Needs layers",
              },
            ]}
          />
          <ActionMenu
            label="Path"
            items={[
              { id: "from", label: "From object", onSelect: () => undefined },
              { id: "to", label: "To object", onSelect: () => undefined },
            ]}
          />
        </div>
        <details>
          <FoldSummary>Folding area</FoldSummary>
          <p>The arrow points right when folded and down when open.</p>
        </details>
      </div>
    </Section>
  );
}

/** The details of a selection and the dialog. */
export function Panels() {
  return (
    <Section
      id="panel"
      title="Side panel, facts and dialogs"
      component="SidePanel, SidePanelHead, Facts, Modal"
      importPath="shared/layout/SidePanel.tsx, shared/ui/Facts.tsx, shared/ui/Modal.tsx"
      rule="3, 9"
      usage={`<SidePanel pane={pane} label={t(...)}><SidePanelHead kind={t(...)} title={name} code /><Facts items={[{ label, value }]} /></SidePanel>
.box { composes: sized from "../../shared/ui/Dialog.module.css"; width: 480px; }   /* preferred width only */
<Modal labelledBy="id" onClose={close} dialogRef={...} boxClass={styles.box} scrimClass={styles.scrim}>...</Modal>`}
      spec={[
        [
          "Side panel",
          "full height, divider left, --surface, resizable by a Splitter; width 300 (280 to 480); details of the selection only",
        ],
        [
          "Dialog",
          "width follows the content between 360 and 960, height up to 85 % then it scrolls inside; main action bottom right, Close or Cancel next to it; a destroying action asks first",
        ],
      ]}
      donts={[
        "Filters or global settings in a side panel.",
        "A fixed dialog height, window.confirm, a dialog without Esc.",
      ]}
    >
      <div class={styles.panel}>
        <SidePanelHead kind="Method" title="PriceCalculator.Total" code />
        <Facts
          items={[
            { label: "Layer", value: "Domain" },
            { label: "File", value: "src/pricing/price_calculator.rs" },
            { label: "Lines", value: "12 to 54" },
          ]}
        />
        <div>
          <Button small>Open in explorer</Button>
        </div>
      </div>
      <div class={styles.scrim}>
        <div class={styles.dialog} role="dialog" aria-labelledby="guide-dialog">
          <h3 id="guide-dialog">Remove baseline entries</h3>
          <span>The question names what is destroyed.</span>
          <div class={styles.foot}>
            <Button>Cancel</Button>
            <DangerFilledButton>Remove</DangerFilledButton>
          </div>
        </div>
      </div>
    </Section>
  );
}

/** Syntax colours of code. */
export function CodeColours() {
  return (
    <Section
      id="code"
      title="Code"
      component="Code"
      importPath="shared/code/Code.tsx"
      rule="7"
      usage={`<Code path={file} text={source} />   // syntax colours --syn-*, fixed-width font, always complete`}
      dos={["Always show the whole code, never cut after N lines."]}
      donts={["A plain <pre> for code (marker code-plain: with a reason)."]}
    >
      <pre style={{ margin: 0, font: "12px var(--font-mono)" }}>
        <span class={syntax.comment}>{"// Total of an order"}</span>
        {"\n"}
        <span class={syntax.keyword}>pub fn</span> <span class={syntax.function}>total</span>(items:
        &amp;[<span class={syntax.type}>Item</span>]) {"{"}
        {"\n"}
        {"    "}
        <span class={syntax.attribute}>#[allow(unused)]</span>
        {"\n"}
        {"    "}
        <span class={syntax.keyword}>let</span> label = <span class={syntax.string}>"sum"</span>;{" "}
        <span class={syntax.keyword}>let</span> n = <span class={syntax.number}>42</span>;{"\n"}
        {"}"}
      </pre>
    </Section>
  );
}
