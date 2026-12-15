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
import { TextInput } from "../src/shared/ui/TextInput";
import { Select } from "../src/shared/ui/Select";
import { sortedOptions } from "../src/shared/ui/sortedOptions";
import { ToggleGroup } from "../src/shared/ui/ToggleGroup";
import { ToggleSwitch } from "../src/shared/ui/ToggleSwitch";
import {
  BUTTON_TEXT,
  DEPTH_START,
  DEPTHS,
  ICON_BIN,
  ICON_REFRESH,
  ICON_SEARCH,
  ICON_SIZE,
  INPUT_TEXT,
  LEVEL_START,
  LEVELS,
  NO_REASON,
  SECTIONS,
  SELECT_TEXT,
  VIEW_START,
  VIEWS,
} from "./consts";
import { Section } from "./Section";
import styles from "./Guide.module.css";

/** The icon buttons: one that works and one that is off with its reason. */
function IconButtons() {
  return (
    <>
      <Button icon title={BUTTON_TEXT.refresh} aria-label={BUTTON_TEXT.refresh}>
        <Icon name={ICON_REFRESH} size={ICON_SIZE} />
      </Button>
      <Button icon disabled title={NO_REASON} aria-label={BUTTON_TEXT.remove}>
        <Icon name={ICON_BIN} size={ICON_SIZE} />
      </Button>
    </>
  );
}

/** Buttons: every variant, size and state. */
export function Buttons() {
  return (
    <Section info={SECTIONS.button}>
      <Button>{BUTTON_TEXT.plain}</Button>
      <PrimaryButton>{BUTTON_TEXT.primary}</PrimaryButton>
      <DangerButton>{BUTTON_TEXT.danger}</DangerButton>
      <DangerFilledButton>{BUTTON_TEXT.dangerFilled}</DangerFilledButton>
      <LinkButton>{BUTTON_TEXT.link}</LinkButton>
      <BareButton>{BUTTON_TEXT.bare}</BareButton>
      <Button disabled title={NO_REASON}>
        {BUTTON_TEXT.off}
      </Button>
      <Button small>{BUTTON_TEXT.small}</Button>
      <PrimaryButton small>{BUTTON_TEXT.smallPrimary}</PrimaryButton>
      <IconButtons />
    </Section>
  );
}

/** Dropdowns and the choice of one out of several. */
export function Dropdowns() {
  const [depth, setDepth] = createSignal(DEPTH_START);
  const [view, setView] = createSignal(VIEW_START);
  const [level, setLevel] = createSignal(LEVEL_START);
  return (
    <Section info={SECTIONS.select}>
      <Select aria-label={SELECT_TEXT.select}>
        <For each={sortedOptions(VIEWS, (item) => item.text)}>
          {(item) => <option>{item.text}</option>}
        </For>
      </Select>
      <ChoiceSelect label={SELECT_TEXT.view} options={VIEWS} value={view()} onChange={setView} />
      <ChoiceSelect
        ordered
        label={SELECT_TEXT.depth}
        options={DEPTHS}
        value={depth()}
        onChange={setDepth}
      />
      <ChoiceSelect
        label={SELECT_TEXT.off}
        options={VIEWS}
        value={view()}
        onChange={setView}
        off={NO_REASON}
      />
      <ToggleGroup label={SELECT_TEXT.level} options={LEVELS} value={level()} onChange={setLevel} />
    </Section>
  );
}

/** Switches, checkboxes, text inputs and the search field. */
export function Inputs() {
  const [on, setOn] = createSignal(true);
  const [checked, setChecked] = createSignal(true);
  const [query, setQuery] = createSignal("");
  return (
    <Section info={SECTIONS.input}>
      <div class={styles.col}>
        <ToggleSwitch checked={on()} onChange={setOn}>
          {INPUT_TEXT.switchOn}
        </ToggleSwitch>
        <ToggleSwitch checked={false} onChange={setOn} disabled title={NO_REASON}>
          {INPUT_TEXT.switchOff}
        </ToggleSwitch>
        <CheckboxLabel class={undefined} checked={checked()} onChange={setChecked}>
          {INPUT_TEXT.checkbox}
        </CheckboxLabel>
        <TextInput aria-label={INPUT_TEXT.text} placeholder={INPUT_TEXT.text} />
        <TextInput mono aria-label={INPUT_TEXT.mono} placeholder={INPUT_TEXT.mono} />
        <TextInput disabled aria-label={INPUT_TEXT.text} placeholder={INPUT_TEXT.text} />
        <TextInput
          type="search"
          aria-label={INPUT_TEXT.withAction}
          placeholder={INPUT_TEXT.withAction}
          action={{
            icon: ICON_SEARCH,
            label: INPUT_TEXT.actionLabel,
            title: INPUT_TEXT.actionLabel,
            onClick: () => undefined,
          }}
        />
        <SearchField value={query()} label={INPUT_TEXT.search} onInput={setQuery} />
      </div>
    </Section>
  );
}
