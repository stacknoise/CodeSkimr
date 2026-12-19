import { projects } from "../projects/projects";

/** The ids of the languages a project holds; empty while the project is not known. */
export function projectLanguages(project: number): string[] {
  const row = projects().find((entry) => entry.id === project);
  return (row?.languages ?? []).map((info) => info.language);
}
