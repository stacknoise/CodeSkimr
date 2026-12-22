
/** A client as the log stores it: the name and, after the last space, a version that starts with a digit. */
const CLIENT_SEPARATOR = " ";
const VERSION_START = /^\d/;

/** Splits a stored client ("claude-code 2.1") into its name and version; the version is empty
 * when the text holds none (an HTTP `User-Agent` without one, or an old entry). */
export function splitClient(client: string): { name: string; version: string } {
  const cut = client.lastIndexOf(CLIENT_SEPARATOR);
  if (cut < 0 || !VERSION_START.test(client.slice(cut + 1))) {
    return { name: client, version: "" };
  }
  return { name: client.slice(0, cut), version: client.slice(cut + 1) };
}
import { projects } from "../projects/projects";

/** The name of a project as the list of projects knows it; an id that is gone stays a number. */
export const projectName = (id: number): string =>
  projects().find((row) => row.id === id)?.name ?? String(id);
