import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { DB_ABOUT_INDEXES, DB_ABOUT_TABLES, DB_AUTOINDEX_PREFIX, DB_KIND } from "./consts";
import type { DatabaseSpace } from "./types";

/** The words of the tooltip that say what a table or index of the file is for, or `undefined` for
 * a name the program does not know. An index without words of its own is explained by its table. */
export function aboutText(space: DatabaseSpace): string | undefined {
  const own =
    space.kind === DB_KIND.index ? DB_ABOUT_INDEXES[space.name] : DB_ABOUT_TABLES[space.name];
  if (own !== undefined) return t(own);
  if (space.kind !== DB_KIND.index) return undefined;
  const table = DB_ABOUT_TABLES[space.table];
  const lead = space.name.startsWith(DB_AUTOINDEX_PREFIX)
    ? t(I18N_KEYS.PROJECTS_DB_ABOUT_AUTOINDEX, { table: space.table })
    : t(I18N_KEYS.PROJECTS_DB_ABOUT_INDEX_OF, { table: space.table });
  return table === undefined ? lead : `${lead} ${t(table)}`;
}
