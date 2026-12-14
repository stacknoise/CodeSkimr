import { createSignal, For } from "solid-js";
import { Icon } from "../src/shared/ui/Icon";
import {
  BareButton,
  Button,
  DangerButton,
  DangerFilledButton,
  LinkButton,
  PrimaryButton,
} from "../src/shared/ui/Button";
import { CheckboxLabel } from "../src/shared/ui/CheckboxLabel";
import { ChoiceSelect } from "../src/shared/ui/ChoiceSelect";
import { SearchField } from "../src/shared/ui/SearchField";
import { Select } from "../src/shared/ui/Select";
import { sortedOptions } from "../src/shared/ui/sortedOptions";
import { ToggleGroup } from "../src/shared/ui/ToggleGroup";
import { ToggleSwitch } from "../src/shared/ui/ToggleSwitch";
import { Section } from "./Section";
import styles from "./Guide.module.css";

const NOT_NOW = "The reason why it cannot be used now";
const DEPTHS = ["1", "2", "3", "all"].map((id) => ({ id, text: id }));
const VIEWS = [
  { id: "map", text: "Map" },
  { id: "matrix", text: "Matrix" },
];
const LEVELS = [
  { id: "layers", text: "Layers" },
  { id: "namespaces", text: "Namespaces" },
  { id: "modules", text: "Modules" },
  { id: "focus", text: "Type focus", off: "Select a type first" },
];

/** Buttons: every variant, size and state. */
export function Buttons() {
  return (
    <Section
      id="button"
      title="Buttons"
      component="Button, PrimaryButton, DangerButton, DangerFilledButton, LinkButton, BareButton"
      importPath="shared/ui/Button.tsx"
      rule="4"
      usage={`<PrimaryButton onClick={save}>{t(I18N_KEYS.SAVE)}</PrimaryButton>
<Button small disabled={!ready()} title={ready() ? undefined : t(I18N_KEYS.WHY_OFF)}>...</Button>
<Button icon title={t(I18N_KEYS.REFRESH)} aria-label={t(I18N_KEYS.REFRESH)}><Icon name="refresh" /></Button>`}
      spec={[
        ["Height", "32; small 26; icon 26 by 26"],
        [
          "Look",
          "1 px --line, --radius-button, 13 px (small 12); main action --accent; destroying --bad",
        ],
        ["Off", "half strength; the reason that lasts is the tooltip"],
        ["BareButton", "only for a widget with a look of its own (tab, option card, column head)"],
      ]}
      dos={[
        "One PrimaryButton per screen or dialog.",
        "class only places a button (margin, width, flex).",
        'Write the action out ("Update baseline"); the label while it works is "Saving".',
      ]}
      donts={[
        'A raw <button> (ESLint refuses it), a .primary class in a feature file, a text ending in "…" or "...".',
      ]}
    >
      <Button>Button</Button>
      <PrimaryButton>PrimaryButton</PrimaryButton>
      <DangerButton>DangerButton</DangerButton>
      <DangerFilledButton>DangerFilledButton</DangerFilledButton>
      <LinkButton>LinkButton</LinkButton>
      <BareButton>BareButton</BareButton>
      <Button disabled title={NOT_NOW}>
        Off with reason
      </Button>
      <Button small>small</Button>
      <PrimaryButton small>small primary</PrimaryButton>
      <Button icon title="Refresh" aria-label="Refresh">
        <Icon name="refresh" size={14} />
      </Button>
      <Button icon disabled title={NOT_NOW} aria-label="Remove">
        <Icon name="bin" size={14} />
      </Button>
    </Section>
  );
}

/** Dropdowns and the choice of one out of several. */
export function Dropdowns() {
  const [depth, setDepth] = createSignal("1");
  const [view, setView] = createSignal("map");
  const [level, setLevel] = createSignal("layers");
  return (
    <Section
      id="select"
      title="Dropdowns and choices"
      component="Select, ChoiceSelect, ToggleGroup"
      importPath="shared/ui/Select.tsx, ChoiceSelect.tsx, ToggleGroup.tsx"
      rule="4"
      usage={`<ChoiceSelect label={t(I18N_KEYS.VIEW)} options={views} value={view()} onChange={setView} />
<ChoiceSelect ordered label={t(I18N_KEYS.DEPTH)} options={depths} ... />   // fixed order: numbers, "all" first
<Select small>{sortedOptions(items, (i) => i.text).map(...)}</Select>`}
      spec={[
        ["Select", "height of a button (32, small 26), --radius-button, padding 0 8"],
        [
          "ChoiceSelect",
          "label in front, vertically centred, values alphabetical; ordered keeps the given order",
        ],
        [
          "ToggleGroup",
          "the one named exception: the level switch of the dependency page, shown in every view",
        ],
      ]}
      dos={[
        "More than one choice is a ChoiceSelect.",
        "A choice that is not possible stays in the list, greyed out, with the reason.",
      ]}
      donts={[
        "A row of buttons for a choice (only the level switch is the exception).",
        "A raw <select>; options in the order of the data (marker dropdown-order: with a reason).",
      ]}
    >
      <Select aria-label="Select">
        <For each={sortedOptions(VIEWS, (view) => view.text)}>
          {(item) => <option>{item.text}</option>}
        </For>
      </Select>
      <ChoiceSelect label="View" options={VIEWS} value={view()} onChange={setView} />
      <ChoiceSelect ordered label="Depth" options={DEPTHS} value={depth()} onChange={setDepth} />
      <ChoiceSelect label="Off" options={VIEWS} value={view()} onChange={setView} off={NOT_NOW} />
      <ToggleGroup label="Level" options={LEVELS} value={level()} onChange={setLevel} />
    </Section>
  );
}

/** Switches, checkboxes and the search field. */
export function Inputs() {
  const [on, setOn] = createSignal(true);
  const [checked, setChecked] = createSignal(true);
  const [query, setQuery] = createSignal("");
  return (
    <Section
      id="input"
      title="Switches, checkboxes and input fields"
      component="ToggleSwitch, CheckboxLabel, SearchField"
      importPath="shared/ui/ToggleSwitch.tsx, CheckboxLabel.tsx, SearchField.tsx"
      rule="4"
      usage={`<ToggleSwitch checked={on()} onChange={setOn} title={reason}>{t(I18N_KEYS.LABEL)}</ToggleSwitch>
<CheckboxLabel class={styles.row} checked={c()} onChange={setC}>{name}</CheckboxLabel>   // a choice in a list or tree
<SearchField value={query()} label={t(I18N_KEYS.SEARCH)} onInput={setQuery} />          // above a list, left, at most 480 px`}
      spec={[
        [
          "Switch",
          "an option that is on or off: a setting, a filter, a form option; the text beside it is its name",
        ],
        [
          "Checkbox",
          "only for choosing items of a list or tree, or a confirmation sent with a button",
        ],
        [
          "Input field",
          "no shared component for a text field yet; SearchField is the reference: height 32, --radius-button, padding 0 10, 13 px. Known deviations are listed in the section below",
        ],
      ]}
      donts={[
        "A checkbox for an on/off option.",
        "A text field with its own height, radius or width.",
      ]}
    >
      <div class={styles.col}>
        <ToggleSwitch checked={on()} onChange={setOn}>
          Switch (on or off)
        </ToggleSwitch>
        <ToggleSwitch checked={false} onChange={setOn} disabled title={NOT_NOW}>
          Not available
        </ToggleSwitch>
        <CheckboxLabel class={undefined} checked={checked()} onChange={setChecked}>
          Checkbox (item of a list)
        </CheckboxLabel>
        <SearchField value={query()} label="Search" onInput={setQuery} />
      </div>
    </Section>
  );
}
