import { For } from "solid-js";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedHead } from "../../shared/table/SortedHead";
import { LANGUAGE_COLUMN, LANGUAGE_COLUMNS, LANGUAGE_TABLE_KEY } from "./consts";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { count, languageName, parseTime } from "../projects/format";
import type { LanguageInfo } from "../projects/types";
import styles from "./Languages.module.css";

const TIER_TEXT = {
  full: I18N_KEYS.SCAN_TIER_FULL,
  basic: I18N_KEYS.SCAN_TIER_BASIC,
} as const;

const columns = createTableColumns(
  LANGUAGE_TABLE_KEY,
  LANGUAGE_COLUMNS.map((column) => column.id),
);

/** The value of a language in a column: the name and the tier as the user reads them, the rest
 * numbers; a language without a tier or a parse time comes last. */
function valueOf(item: LanguageInfo, column: string): string | number | null {
  switch (column) {
    case LANGUAGE_COLUMN.tier:
      return item.tier === null ? null : t(TIER_TEXT[item.tier]);
    case LANGUAGE_COLUMN.files:
      return item.files;
    case LANGUAGE_COLUMN.lines:
      return item.loc;
    case LANGUAGE_COLUMN.symbols:
      return item.symbols;
    case LANGUAGE_COLUMN.parseTime:
      return item.parse_micros;
    default:
      return languageName(item.language);
  }
}

/** The languages of the project with tier, files, lines, symbols and the parse time of the last full
 * scan (mock 5, language table). Every column sorts the table and can be widened and narrowed. */
export function Languages(props: { languages: readonly LanguageInfo[] }) {
  const order = createSorting(() => props.languages, valueOf);
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={columns.style()}>
        <SortedHead
          columns={columns}
          heads={LANGUAGE_COLUMNS}
          order={order}
          numberClass={styles.number}
        />
        <tbody>
          <For each={order.sorted()}>
            {(item) => (
              <tr>
                <td class={styles.name}>{languageName(item.language)}</td>
                <td>
                  {item.tier === null ? t(I18N_KEYS.SCAN_UNAVAILABLE) : t(TIER_TEXT[item.tier])}
                </td>
                <td class={styles.number}>{count(item.files, currentLanguage())}</td>
                <td class={styles.number}>{count(item.loc, currentLanguage())}</td>
                <td class={styles.number}>{count(item.symbols, currentLanguage())}</td>
                <td class={styles.number}>
                  {item.parse_micros === null
                    ? t(I18N_KEYS.SCAN_UNAVAILABLE)
                    : parseTime(item.parse_micros, currentLanguage())}
                </td>
              </tr>
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}
