import { REACH_COLUMN, SERVER_NAME_COLUMN } from "./consts";

/** The column of the command for a column of the table: the symbol column sorts by name. */
export function serverColumn(column: string): string {
  return column === REACH_COLUMN.symbol ? SERVER_NAME_COLUMN : column;
}
