import { STABILITY_ONE } from "./consts";
import type { FilesData, ModulesData, ModuleCycle } from "./types";

/** The stability of a row in thousandths, `null` without any dependency (as the server counts it
 * for modules: the share of the outgoing places). */
function stabilityOf(incoming: number, outgoing: number): number | null {
  const total = incoming + outgoing;
  return total === 0 ? null : Math.round((outgoing * STABILITY_ONE) / total);
}

/** One entry for every ring of files, so that the screens can count them; the members are not
 * listed by the server. */
function ringCount(count: number): ModuleCycle[] {
  return Array.from({ length: count }, () => ({ modules: [], edges: [], resolution: [] }));
}

/** The answer of `graph.modules` with the files in the place of the modules: the matrix and the
 * bundled view draw it unchanged. The layers (the `bands`) stay those of the modules, the rows and
 * the links come from the files (ADR 0193, point 7). */
export function filesAsModules(modules: ModulesData, files: FilesData): ModulesData {
  return {
    ...modules,
    links: files.links,
    modules: files.files.map((file) => ({
      name: file.path,
      layer: file.layer,
      incoming: file.incoming,
      outgoing: file.outgoing,
      stability: stabilityOf(file.incoming, file.outgoing),
      types: 0,
      files: 1,
      in_cycle: file.in_cycle,
      violations: file.violations,
      is_file: true,
    })),
    modules_more: files.files_more,
    cycles: ringCount(files.cycles),
    violations: [],
    risks: [],
  };
}
