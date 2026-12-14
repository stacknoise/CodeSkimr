import { createSignal } from "solid-js";
import { I18N_KEYS } from "../src/shared/i18n/keys";
import { createSorting } from "../src/shared/table/createSorting";
import { createTableColumns } from "../src/shared/table/columns";
import { SortedHead } from "../src/shared/table/SortedHead";
import { KindBadge } from "../src/features/explorer/KindBadge";
import { Button, LinkButton } from "../src/shared/ui/Button";
import { Icon } from "../src/shared/ui/Icon";
import { Pill } from "../src/shared/ui/Pill";
import { TONE } from "../src/shared/ui/consts";
import { Section } from "./Section";
import styles from "./Guide.module.css";

interface Row {
  name: string;
  path: string;
  lines: number;
  state: "good" | "warn";
}
const ROWS: readonly Row[] = [
  { name: "OrderService", path: "Shop.Orders.Service", lines: 1204, state: "good" },
  { name: "PriceCalculator.Total", path: "Shop.Pricing.PriceCalculator", lines: 87, state: "warn" },
  { name: "Cart", path: "Shop.Cart", lines: 311, state: "good" },
];
const HEADS = [
  { id: "name", label: I18N_KEYS.CODES_COL_CODE },
  { id: "path", label: I18N_KEYS.CODES_COL_MESSAGE },
  { id: "lines", label: I18N_KEYS.CODES_COL_GROUP },
  { id: "state", label: I18N_KEYS.CODES_COL_SEVERITY },
];

/** A table as every list is built: sorted by the head, widths by handles, an action column. */
export function Tables() {
  const columns = createTableColumns(
    "styleguide",
    HEADS.map((head) => head.id),
    true,
  );
  const order = createSorting(
    () => ROWS,
    (row, column) => String(row[column as keyof Row]),
  );
  return (
    <Section
      id="table"
      title="Tables and lists"
      component="createSorting, createTableColumns, SortedHead, ActionHead, Pill, ExplorerLink"
      importPath="shared/table/*"
      rule="1, 6"
      usage={`const columns = createTableColumns("my-table", ids, true);    // true: the last column holds actions
const order = createSorting(rows, valueOf, "sort");              // remembered in the address
<table {...columns.attrs()}><SortedHead columns={columns} heads={heads} order={order} /> ...`}
      spec={[
        [
          "Head",
          'press sorts, the handle on the right edge changes only that column; the column of buttons is headed "Actions"',
        ],
        ["Alignment", "left for heads and values, numbers too"],
        ["Width", "first from the longest content, a cell at most 28 rem, then wrap or ellipsis"],
        [
          "Symbol",
          "name (the link) and place (grey) in two columns; only the name opens the explorer",
        ],
        ["Words", "Path = qualified symbol path, File = source file, Folder = folder on disk"],
      ]}
      dos={["A matrix that is no list says table-plain: with the reason."]}
      donts={[
        "A table without sorting and handles, right-aligned numbers, a click on the whole row that leaves the screen.",
      ]}
    >
      <div class={styles.box}>
        <table {...columns.attrs()}>
          <SortedHead columns={columns} heads={HEADS} order={order} />
          <tbody>
            {order.sorted().map((row) => (
              <tr>
                <td>
                  <LinkButton>{row.name}</LinkButton>
                </td>
                <td class={styles.place}>{row.path}</td>
                <td>{row.lines}</td>
                <td>
                  <Pill tone={TONE[row.state]}>{row.state}</Pill>
                </td>
                <td>
                  <Button small icon title="Open in editor" aria-label="Open in editor">
                    <Icon name="pen" size={14} />
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </Section>
  );
}

/** Pills and the badge of a symbol kind. */
export function Badges() {
  const [kinds] = createSignal(["class", "interface", "record", "struct", "enum", "other"]);
  return (
    <Section
      id="pill"
      title="Pills and KindBadge"
      component="Pill, KindBadge"
      importPath="shared/ui/Pill.tsx, features/explorer/KindBadge.tsx"
      rule="1, 8"
      usage={`<Pill tone={TONE.good} title={hint}>{t(I18N_KEYS.VERIFIED)}</Pill>
<KindBadge kind={symbol.kind} />   // always in front of the symbol name`}
      spec={[
        [
          "Pill",
          "tones neutral, accent (selected), good, warn, bad; compact for miniatures; in a cell it ends in an ellipsis",
        ],
        [
          "KindBadge",
          "16 by 16, bold letter on --kind-*; the letter repeats the kind, colour is never the only carrier",
        ],
      ]}
      donts={[
        "A new .chip, .badge or .pill class in a feature style file.",
        "Use --kind-* for any other meaning.",
      ]}
    >
      <Pill>neutral</Pill>
      <Pill tone={TONE.accent}>accent</Pill>
      <Pill tone={TONE.good}>good</Pill>
      <Pill tone={TONE.warn}>warn</Pill>
      <Pill tone={TONE.bad}>bad</Pill>
      <Pill compact>compact</Pill>
      {kinds().map((kind) => (
        <span>
          <KindBadge kind={kind === "other" ? "unknown" : kind} /> {kind}
        </span>
      ))}
    </Section>
  );
}
