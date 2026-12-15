import { projects } from "../projects/projects";

/** The name of a project as the list of projects knows it; an id that is gone stays a number. */
export const projectName = (id: number): string =>
  projects().find((row) => row.id === id)?.name ?? String(id);
