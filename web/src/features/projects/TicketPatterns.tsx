import { createEffect, createSignal, For, on, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { ICON_NAMES } from "../../shared/ui/consts";
import { Icon } from "../../shared/ui/Icon";
import { TextInput } from "../../shared/ui/TextInput";
import { GIT_ADD_KEY, GIT_TICKET_PATTERNS_MAX } from "./consts";
import styles from "./TicketPatterns.module.css";

/** One chip: the pattern and the button that takes it away. */
function PatternChip(props: { pattern: string; busy: boolean; onRemove: () => void }) {
  const label = () => t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERN_REMOVE, { pattern: props.pattern });
  return (
    <li class={styles.chip}>
      <code>{props.pattern}</code>
      <Button
        small
        icon
        disabled={props.busy}
        title={label()}
        aria-label={label()}
        onClick={props.onRemove}
      >
        <Icon name={ICON_NAMES.trash} />
      </Button>
    </li>
  );
}

/** The field and the button that add a pattern; they are off while it is empty, a repeat or the
 * list is full. */
function AddPattern(props: {
  patterns: string[];
  busy: boolean;
  onAdd: (pattern: string) => void;
}) {
  const [draft, setDraft] = createSignal("");
  const pattern = () => draft().trim();
  const canAdd = () =>
    !props.busy &&
    pattern() !== "" &&
    !props.patterns.includes(pattern()) &&
    props.patterns.length < GIT_TICKET_PATTERNS_MAX;
  const add = () => canAdd() && props.onAdd(pattern());
  // The field is emptied once the pattern is in the saved list; a refusal leaves what was typed.
  createEffect(
    on(
      () => props.patterns,
      () => props.patterns.includes(pattern()) && setDraft(""),
      { defer: true },
    ),
  );
  return (
    <div class={styles.add}>
      <TextInput
        mono
        value={draft()}
        aria-label={t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERN_NEW)}
        onInput={(event) => setDraft(event.currentTarget.value)}
        onKeyDown={(event) => event.key === GIT_ADD_KEY && add()}
      />
      <Button disabled={!canAdd()} onClick={add}>
        {t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERN_ADD)}
      </Button>
    </div>
  );
}

/** The own ticket patterns of a project as chips with a field to add one (mock 128). A pattern that
 * is added or taken away is handed to `onChange` at once as the whole new list; the program checks
 * it when it is saved. */
export function TicketPatterns(props: {
  patterns: string[];
  busy: boolean;
  onChange: (patterns: string[]) => void;
}) {
  return (
    <div class={styles.patterns}>
      <span class={styles.title}>{t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERNS)}</span>
      <Show when={props.patterns.length > 0}>
        <ul class={styles.chips} aria-label={t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERNS)}>
          <For each={props.patterns}>
            {(item) => (
              <PatternChip
                pattern={item}
                busy={props.busy}
                onRemove={() => props.onChange(props.patterns.filter((other) => other !== item))}
              />
            )}
          </For>
        </ul>
      </Show>
      <AddPattern
        patterns={props.patterns}
        busy={props.busy}
        onAdd={(pattern) => props.onChange([...props.patterns, pattern])}
      />
      <p class={styles.hint}>{t(I18N_KEYS.PROJECTS_GIT_TICKET_PATTERNS_HINT)}</p>
    </div>
  );
}
