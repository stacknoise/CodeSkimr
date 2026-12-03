import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { splitName } from "../change/names";
import { languageName } from "../projects/format";
import { openInExplorer } from "../usages/usages";
import { LinkButton } from "../../shared/ui/Button";
import { LINK_COLUMNS, LINKS_TABLE_KEY, SORT_KEY } from "./consts";
import type { LinkedSymbol, RuleOut } from "./types";
import styles from "./BridgesScreen.module.css";

const columns = createTableColumns(
  LINKS_TABLE_KEY,
  LINK_COLUMNS.map((column) => column.id),
);

/** One row of the table: a link with the rule that made it. */
interface Row {
  rule: string;
  kind: string;
  consumer: LinkedSymbol;
  consumerLanguage: string | null;
  provider: LinkedSymbol;
  providerLanguage: string | null;
}

/** The links the rules show as samples, one row each. */
export function rowsOf(rules: readonly RuleOut[]): Row[] {
  return rules.flatMap((rule) =>
    rule.sample.map((link) => ({
      rule: rule.name,
      kind: rule.kind,
      consumer: link.from,
      consumerLanguage: rule.consumer.language ?? null,
      provider: link.to,
      providerLanguage: rule.provider.language ?? null,
    })),
  );
}

/** The value a row has in a column, for the sort. */
function valueOf(row: Row, column: string): string {
  const values: Record<string, string> = {
    rule: row.rule,
    kind: row.kind,
    consumer: splitName(row.consumer.qualified_name).short,
    consumerPath: row.consumer.path,
    provider: splitName(row.provider.qualified_name).short,
    providerPath: row.provider.path,
  };
  return values[column] ?? "";
}

/** The name of a symbol as the one button that shows it in the explorer; it is off while a scan
 * runs, because the symbol belongs to the scan before. */
function Jump(props: { symbol: LinkedSymbol; language: string | null; running: boolean }) {
  const project = () => activeProject();
  return (
    <>
      <LinkButton
        class={styles.link}
        disabled={props.running || project() === null}
        title={
          props.running
            ? t(I18N_KEYS.BRIDGES_RUNNING)
            : t(I18N_KEYS.BRIDGES_SYMBOL_EXPLORER, { name: props.symbol.qualified_name })
        }
        onClick={() =>
          void openInExplorer(project() as number, {
            id: props.symbol.id,
            qualified_name: props.symbol.qualified_name,
            kind: props.symbol.kind,
            layer: null,
          })
        }
      >
        {splitName(props.symbol.qualified_name).short}
      </LinkButton>
      <Show when={props.language}>
        {(language) => <span class={styles.language}>{languageName(language())}</span>}
      </Show>
    </>
  );
}

/** One row: the rule, its kind and the two symbols of the link. */
function LinkRow(props: { row: Row; running: boolean }) {
  return (
    <tr>
      <td>{props.row.rule}</td>
      <td>{props.row.kind}</td>
      <td title={props.row.consumer.qualified_name}>
        <Jump
          symbol={props.row.consumer}
          language={props.row.consumerLanguage}
          running={props.running}
        />
      </td>
      <td class={styles.path} title={props.row.consumer.path}>
        {props.row.consumer.path}
      </td>
      <td title={props.row.provider.qualified_name}>
        <Jump
          symbol={props.row.provider}
          language={props.row.providerLanguage}
          running={props.running}
        />
      </td>
      <td class={styles.path} title={props.row.provider.path}>
        {props.row.provider.path}
      </td>
    </tr>
  );
}

/** The links of all rules as a table: sortable, with handles for the widths of the columns. */
export function LinksTable(props: { rules: readonly RuleOut[]; running: boolean }) {
  const rows = () => rowsOf(props.rules);
  const sorting = createSorting(rows, valueOf, SORT_KEY);
  const total = () => props.rules.reduce((sum, rule) => sum + rule.links, 0);
  return (
    <div class={styles.card}>
      <div class={styles.wrap}>
        <table class={styles.table} {...columns.attrs()}>
          <ColumnWidths columns={columns} />
          <thead>
            <SortHeads
              columns={columns}
              heads={LINK_COLUMNS}
              sort={sorting.sort()}
              onSort={sorting.setSort}
            />
          </thead>
          <tbody>
            <For each={sorting.sorted()}>
              {(row) => <LinkRow row={row} running={props.running} />}
            </For>
          </tbody>
        </table>
      </div>
      <div class={styles.foot}>
        {t(I18N_KEYS.BRIDGES_LINKS_FOOT, { shown: rows().length, total: total() })}
      </div>
    </div>
  );
}
