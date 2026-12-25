import { createSignal, For, Match, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { ALWAYS_ON_GROUP, GROUP_LABELS, RULES_TOOL } from "./consts";
import type { ToolGroupState } from "./types";
import styles from "./ToolGroups.module.css";

/** The groups that are folded in; the fold is only how the page looks, nothing is stored. The big
 * group of reading starts folded in (mock 151). */
const [folded, setFolded] = createSignal<ReadonlySet<string>>(new Set([ALWAYS_ON_GROUP]));

function toggleFold(group: string): void {
  const next = new Set(folded());
  if (!next.delete(group)) {
    next.add(group);
  }
  setFolded(next);
}

/** The tools of the group that can be changed here. */
function changeable(group: ToolGroupState) {
  return group.tools.filter((tool) => tool.locked !== true && tool.name !== RULES_TOOL);
}

/** The words of a group. */
function nameOf(group: ToolGroupState): string {
  return t(GROUP_LABELS[group.group] ?? I18N_KEYS.MCP_TOOLS_GROUP_OTHER);
}

/** The switch of all the tools of a group that can be changed here; the group of reading stays on
 * and says so, and a group that the app switched off says that instead of showing a switch. */
function GroupSwitch(props: {
  group: ToolGroupState;
  onChange: (names: readonly string[], on: boolean) => void;
}) {
  const lockedAll = () => changeable(props.group).length === 0;
  const byApp = () => lockedAll() && props.group.tools.some((tool) => tool.locked === true);
  return (
    <Switch>
      <Match when={props.group.group === ALWAYS_ON_GROUP}>
        <Pill tone={TONE.neutral}>{t(I18N_KEYS.MCP_TOOLS_STAYS_ON)}</Pill>
      </Match>
      <Match when={byApp()}>
        <Pill tone={TONE.neutral}>{t(I18N_KEYS.MCP_TOOLS_LOCKED_BY_APP)}</Pill>
      </Match>
      <Match when={true}>
        <ToggleSwitch
          label={nameOf(props.group)}
          checked={props.group.tools.some((tool) => tool.on)}
          disabled={lockedAll()}
          onChange={(next) =>
            props.onChange(
              changeable(props.group).map((tool) => tool.name),
              next,
            )
          }
        />
      </Match>
    </Switch>
  );
}

/** The head of a group: the fold, the name, how many tools are on and the switch of all of them. */
function GroupHead(props: {
  group: ToolGroupState;
  onChange: (names: readonly string[], on: boolean) => void;
}) {
  const open = () => !folded().has(props.group.group);
  const on = () => props.group.tools.filter((tool) => tool.on).length;
  return (
    <div class={styles.head}>
      <span class={styles.title}>
        <DisclosureButton
          open={open()}
          title={t(open() ? I18N_KEYS.MCP_TOOLS_COLLAPSE : I18N_KEYS.MCP_TOOLS_EXPAND, {
            group: nameOf(props.group),
          })}
          classes={{ button: styles.fold ?? "", open: styles.open ?? "" }}
          onToggle={() => toggleFold(props.group.group)}
        />
        <b>{nameOf(props.group)}</b>
        <span class={styles.count}>
          {t(I18N_KEYS.MCP_TOOLS_COUNT, { on: on(), count: props.group.tools.length })}
        </span>
      </span>
      <GroupSwitch group={props.group} onChange={props.onChange} />
    </div>
  );
}

/** One tool of a group with its own switch. The tool of the rules cannot be switched off, and a
 * tool that the app switched off is greyed out where only a project is set. */
function ToolTile(props: {
  tool: ToolGroupState["tools"][number];
  onChange: (names: readonly string[], on: boolean) => void;
}) {
  const fixed = () => props.tool.name === RULES_TOOL;
  const locked = () => fixed() || props.tool.locked === true;
  const why = () => {
    if (fixed()) {
      return t(I18N_KEYS.MCP_TOOLS_RULES_ALWAYS_ON);
    }
    return props.tool.locked === true ? t(I18N_KEYS.MCP_TOOLS_LOCKED_BY_APP) : undefined;
  };
  return (
    <div class={styles.tile} classList={{ [styles.locked ?? ""]: locked() }}>
      <code>{props.tool.name}</code>
      <ToggleSwitch
        label={props.tool.name}
        checked={props.tool.on}
        disabled={locked()}
        title={why()}
        onChange={(next) => props.onChange([props.tool.name], next)}
      />
      <Show when={props.tool.older_off === true}>
        <span class={styles.note}>
          <Pill tone={TONE.warn}>{t(I18N_KEYS.MCP_TOOLS_OLDER_OFF_PILL)}</Pill>
        </span>
      </Show>
    </div>
  );
}

/** The groups of the tools, each with a switch for all of its tools and one switch for each tool;
 * a group folds in and out (ADR 0295, mocks 151 and 152). The page that shows it decides what a
 * change does, so the app and a project share it. */
export function ToolGroups(props: {
  groups: readonly ToolGroupState[];
  onChange: (names: readonly string[], on: boolean) => void;
}) {
  return (
    <div class={styles.groups}>
      <For each={props.groups}>
        {(group) => (
          <section class={styles.group} data-group={group.group}>
            <GroupHead group={group} onChange={props.onChange} />
            <Show when={!folded().has(group.group)}>
              <div class={styles.tiles}>
                <For each={group.tools}>
                  {(tool) => <ToolTile tool={tool} onChange={props.onChange} />}
                </For>
              </div>
            </Show>
          </section>
        )}
      </For>
    </div>
  );
}
