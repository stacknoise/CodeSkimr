import { createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Button } from "../../shared/ui/Button";
import { Icon } from "../../shared/ui/Icon";
import { Pill } from "../../shared/ui/Pill";
import { cx } from "../../shared/ui/cx";
import { FRAME_COLUMNS, LIST_JOIN, RANKING_COLUMNS, ROW_ICON, STATS_COLUMN, TAB } from "./consts";
import { liftRule } from "./keep";
import { NameCell } from "./RankingTable";
import rows from "./RankingTable.module.css";
import styles from "./LeftOut.module.css";
import type { IgnoreRule, LeftOut } from "./types";

/** The entry of the exception list as a small list of its parts. */
function RuleView(props: { rule: IgnoreRule }) {
  const part = (label: string, values: string[] | undefined) => (
    <Show when={values !== undefined && values.length > 0}>
      <dt>{label}</dt>
      <dd>{values?.join(LIST_JOIN)}</dd>
    </Show>
  );
  return (
    <dl class={styles.rule}>
      {part(t(I18N_KEYS.STATS_LEFT_OUT_PATHS), props.rule.paths)}
      {part(t(I18N_KEYS.STATS_LEFT_OUT_SYMBOLS), props.rule.symbols)}
      <dt>{t(I18N_KEYS.STATS_LEFT_OUT_REASON)}</dt>
      <dd>{props.rule.reason}</dd>
    </dl>
  );
}

/** What a left-out row does with the project: lift the rule, and whether there is a project file. */
export interface LeftOutTarget {
  project: number;
  editable: boolean;
  selected: number | null;
  onSelect: (id: number) => void;
  onOpen: (item: LeftOut) => void;
}

/** The columns of the table of the unused symbols: the rank, the ranking's own and the actions. */
const COLUMN_COUNT = RANKING_COLUMNS[TAB.unused].length + FRAME_COLUMNS;

/** The icon buttons of a left-out row: show its rule, lift it. */
function Actions(props: {
  item: LeftOut;
  open: boolean;
  target: LeftOutTarget;
  onToggle: () => void;
}) {
  const showText = () =>
    t(props.open ? I18N_KEYS.STATS_LEFT_OUT_HIDE : I18N_KEYS.STATS_LEFT_OUT_SHOW);
  const liftText = () => t(I18N_KEYS.STATS_LIFT_BUTTON);
  return (
    <td class={styles.actions} data-column={STATS_COLUMN.keep} onClick={(e) => e.stopPropagation()}>
      <Button
        icon
        aria-expanded={props.open}
        title={showText()}
        aria-label={showText()}
        onClick={props.onToggle}
      >
        <Icon name={ROW_ICON.rule} />
      </Button>
      <Button
        icon
        disabled={!props.target.editable}
        title={props.target.editable ? liftText() : t(I18N_KEYS.STATS_KEEP_GIT)}
        aria-label={t(I18N_KEYS.STATS_LIFT_ROW, { name: props.item.row.name })}
        onClick={() => void liftRule(props.target.project, props.item.rule)}
      >
        <Icon name={ROW_ICON.lift} />
      </Button>
    </td>
  );
}

function LeftOutRow(props: { item: LeftOut; target: LeftOutTarget }) {
  const [open, setOpen] = createSignal(false);
  const row = () => props.item.row;
  return (
    <>
      <tr
        class={cx(styles.leftOut, row().id === props.target.selected && rows.selected)}
        aria-current={row().id === props.target.selected}
        onClick={() => props.target.onSelect(row().id)}
      >
        <td class={rows.rank}>{t(I18N_KEYS.STATS_VALUE_MISSING)}</td>
        <NameCell row={row()} onOpen={() => props.target.onOpen(props.item)} />
        <td class={rows.path} title={row().path}>
          {row().path}
        </td>
        <td>
          <Pill tone={TONE.good}>{t(I18N_KEYS.STATS_LEFT_OUT_PILL)}</Pill>
        </td>
        <td>{t(I18N_KEYS.STATS_LEFT_OUT_RULE, { reason: props.item.rule.reason })}</td>
        <Actions
          item={props.item}
          open={open()}
          target={props.target}
          onToggle={() => setOpen(!open())}
        />
      </tr>
      <Show when={open()}>
        <tr class={styles.detail}>
          <td colSpan={COLUMN_COUNT}>
            <RuleView rule={props.item.rule} />
          </td>
        </tr>
      </Show>
    </>
  );
}

/** The symbols that the exception list of the project leaves out of the ranking (ADR 0101), as the
 * first rows of the table of the unused symbols. */
export function LeftOutRows(props: { items: LeftOut[]; target: LeftOutTarget }) {
  return <For each={props.items}>{(item) => <LeftOutRow item={item} target={props.target} />}</For>;
}
