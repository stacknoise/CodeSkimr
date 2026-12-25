import { For } from "solid-js";
import { I18N_KEYS } from "../src/shared/i18n/keys";
import { createSorting } from "../src/shared/table/createSorting";
import { createTableColumns } from "../src/shared/table/columns";
import { SortedHead } from "../src/shared/table/SortedHead";
import { Spinner } from "../src/shared/ui/Spinner";
import { KindBadge } from "../src/features/explorer/KindBadge";
import { Button, LinkButton } from "../src/shared/ui/Button";
import { Icon } from "../src/shared/ui/Icon";
import { Pill } from "../src/shared/ui/Pill";
import { TONE } from "../src/shared/ui/consts";
import {
  COMPACT_TEXT,
  ICON_PEN,
  ICON_SIZE,
  KIND_OTHER,
  KIND_UNKNOWN,
  KINDS,
  OPEN_IN_EDITOR,
  PILL_TEXT,
  ROWS,
  SECTIONS,
  TABLE_KEY,
  EMPTY_TABLE_KEY,
  type Row,
} from "./consts";
import { Section } from "./Section";
import styles from "./Guide.module.css";

const HEADS = [
  { id: "name", label: I18N_KEYS.CODES_COL_CODE },
  { id: "path", label: I18N_KEYS.CODES_COL_MESSAGE },
  { id: "lines", label: I18N_KEYS.CODES_COL_GROUP },
  { id: "state", label: I18N_KEYS.CODES_COL_SEVERITY },
];
const HEAD_IDS = HEADS.map((head) => head.id);

/** One row of the sample table: name as the link, place in grey, state as a pill, one action. */
function SampleRow(props: { row: Row }) {
  return (
    <tr>
      <td>
        <LinkButton>{props.row.name}</LinkButton>
      </td>
      <td class={styles.place}>{props.row.path}</td>
      <td>{props.row.lines}</td>
      <td>
        <Pill tone={TONE[props.row.state]}>{props.row.state}</Pill>
      </td>
      <td>
        <Button small icon title={OPEN_IN_EDITOR} aria-label={OPEN_IN_EDITOR}>
          <Icon name={ICON_PEN} size={ICON_SIZE} />
        </Button>
      </td>
    </tr>
  );
}

/** A table as every list is built: sorted by the head, widths by handles, an action column. */
export function Tables() {
  const columns = createTableColumns(TABLE_KEY, HEAD_IDS, true);
  const emptyColumns = createTableColumns(EMPTY_TABLE_KEY, HEAD_IDS, true);
  const order = createSorting(
    () => ROWS,
    (row, column) => String(row[column as keyof Row]),
  );
  return (
    <Section info={SECTIONS.table}>
      <div class={styles.box}>
        <table {...columns.attrs()}>
          <SortedHead columns={columns} heads={HEADS} order={order} />
          <tbody>
            <For each={order.sorted()}>{(row) => <SampleRow row={row} />}</For>
          </tbody>
        </table>
      </div>
      <div class={styles.box}>
        <table {...emptyColumns.attrs()}>
          <thead>
            <tr>
              <For each={HEAD_IDS}>{(id) => <th>{id}</th>}</For>
            </tr>
          </thead>
          <tbody />
        </table>
      </div>
    </Section>
  );
}

/** Pills and the badge of a symbol kind. */
export function Badges() {
  return (
    <Section info={SECTIONS.pill}>
      <For each={PILL_TEXT}>{(tone) => <Pill tone={TONE[tone]}>{tone}</Pill>}</For>
      <Pill compact>{COMPACT_TEXT}</Pill>
      <Spinner />
      <For each={KINDS}>
        {(kind) => (
          <span class={styles.sample}>
            <KindBadge kind={kind === KIND_OTHER ? KIND_UNKNOWN : kind} />
            {kind}
          </span>
        )}
      </For>
    </Section>
  );
}
