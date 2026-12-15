import { createSignal } from "solid-js";

const [exportPage, setExportPage] = createSignal(false);

/** Whether this is the page of an HTML export: a file without a server that holds a fixed set of
 * answers. Screens leave out what cannot work there (the source text, the editor, the comparison,
 * the call path, the check of a rename, annotations), instead of greying it out: the page never
 * had it. */
export const onExportPage = exportPage;

/** Marks the page as an export page; the export script calls it before the first screen draws. */
export function markExportPage(): void {
  setExportPage(true);
}
