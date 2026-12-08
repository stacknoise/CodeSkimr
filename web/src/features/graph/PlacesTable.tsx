import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { activeProject } from "../../shared/project/active";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { BareButton, LinkButton } from "../../shared/ui/Button";
import { clearJump, jumpFailure, jumpMissing, showInExplorer } from "../change/jump";
import { splitName } from "../change/names";
import {
  PLACES_SORT_KEY,
  PLACES_TABLE_KEY,
  PLACE_COLUMNS,
  PLACE_KIND,
  PLACE_LINE_PAD,
} from "./consts";
import type { ModuleEdge, ModulePlace } from "./types";
import styles from "./PlacesTable.module.css";

const columns = createTableColumns(
  PLACES_TABLE_KEY,
  PLACE_COLUMNS.map((column) => column.id),
);

/** The two parts of a path: the file name and the folder before it (empty for a file in the root). */
export function splitPath(path: string): { file: string; folder: string } {
  const cut = path.lastIndexOf("/");
  return cut < 0
    ? { file: path, folder: "" }
    : { file: path.slice(cut + 1), folder: path.slice(0, cut) };
}

/** A symbol without the name of its module in front: `Class.Method` instead of the whole name. A
 * name that does not start with the module keeps only its last part. */
export function shortIn(name: string, module: string): string {
  const prefix = `${module}.`;
  return name.startsWith(prefix) && name.length > prefix.length
    ? name.slice(prefix.length)
    : splitName(name).short;
}

/** The value a place has in a column, for the sort. */
function valueOf(edge: ModuleEdge) {
  return (place: ModulePlace, column: string): string => {
    const values: Record<string, string> = {
      file: `${splitPath(place.path).file}${String(place.line).padStart(PLACE_LINE_PAD, "0")}`,
      from: shortIn(place.from, edge.from),
      to: shortIn(place.to, edge.to),
      folder: splitPath(place.path).folder,
    };
    return values[column] ?? "";
  };
}

/** The name of a symbol as the one button that shows it in the explorer; the full name is its
 * tooltip. The line of the place is only handed to the symbol that holds it. */
function Jump(props: { name: string; short: string; line: number | null }) {
  const project = () => activeProject();
  return (
    <LinkButton
      class={styles.link}
      disabled={project() === null}
      title={props.name}
      onClick={() => void showInExplorer(project() as number, props.name, PLACE_KIND, props.line)}
    >
      {props.short}
    </LinkButton>
  );
}

/** One row: where the reference stands and the two symbols it joins. */
function PlaceRow(props: { place: ModulePlace; edge: ModuleEdge }) {
  const path = () => splitPath(props.place.path);
  return (
    <tr>
      <td title={`${props.place.path}:${props.place.line}`}>
        {path().file}:{props.place.line}
      </td>
      <td>
        <Jump
          name={props.place.from}
          short={shortIn(props.place.from, props.edge.from)}
          line={props.place.line}
        />
      </td>
      <td>
        <Jump name={props.place.to} short={shortIn(props.place.to, props.edge.to)} line={null} />
      </td>
      <td class={styles.folder} title={props.place.path}>
        {path().folder}
      </td>
    </tr>
  );
}

/** The note under the table when the last jump found no symbol or failed. */
function JumpNote() {
  return (
    <Show when={jumpMissing() ?? jumpFailure()}>
      <p class={styles.note} role="status">
        <BareButton class={styles.noteButton} onClick={clearJump}>
          {jumpMissing() === null
            ? t(I18N_KEYS.CHANGE_JUMP_FAILED)
            : t(I18N_KEYS.CHANGE_JUMP_MISSING, { name: moduleLabel(jumpMissing() ?? "") })}
        </BareButton>
      </p>
    </Show>
  );
}

/** The places of a dependency as a table: sortable, with handles for the widths of the columns, the
 * file name and line first and the folder in grey after the symbols. */
export function PlacesTable(props: { places: readonly ModulePlace[]; edge: ModuleEdge }) {
  const sorting = createSorting(() => props.places, valueOf(props.edge), PLACES_SORT_KEY);
  return (
    <>
      <div class={styles.wrap}>
        <table class={styles.table} {...columns.attrs()}>
          <ColumnWidths columns={columns} />
          <thead>
            <SortHeads
              columns={columns}
              heads={PLACE_COLUMNS}
              sort={sorting.sort()}
              onSort={sorting.setSort}
            />
          </thead>
          <tbody>
            <For each={sorting.sorted()}>
              {(place) => <PlaceRow place={place} edge={props.edge} />}
            </For>
          </tbody>
        </table>
      </div>
      <JumpNote />
    </>
  );
}
