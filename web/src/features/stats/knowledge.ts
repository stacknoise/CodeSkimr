import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { isOpen, jobList } from "../scan/jobs";
import { COMMAND, KNOWLEDGE_JOB, KNOWLEDGE_PART, KNOWLEDGE_RANKS } from "./consts";
import type { KnowledgeAnswer, KnowledgeModule } from "./types";

const [answer, setAnswer] = createSignal<KnowledgeAnswer | null>(null);

/** The knowledge distribution that was loaded last, `null` until the first answer. */
export const knowledge = answer;

/** Loads the stored knowledge distribution of a project; only the newest load (`current`) counts. */
export async function fetchKnowledge(
  project: number,
  signal: AbortSignal,
  current: () => boolean,
): Promise<void> {
  const found = await runCommand<KnowledgeAnswer>(COMMAND.knowledge, { project }, signal);
  if (current()) {
    setAnswer(found);
  }
}

/** Starts the reading; `false` if one runs already or there is nothing to read. */
export async function startKnowledge(project: number): Promise<boolean> {
  const started = await runCommand<{ started: boolean }>(COMMAND.knowledgeRead, { project });
  return started.started;
}

function readingsOf(project: number) {
  return jobList().filter((job) => job.kind === KNOWLEDGE_JOB && job.project === project);
}

/** What the register says about the readings of `project`, as one text that changes when a reading
 * starts, ends or fails (a short one may be over before it is seen). */
export function knowledgeReadings(project: number): string {
  return readingsOf(project)
    .map((job) => `${job.id}${job.status}`)
    .join("");
}

/** Whether a reading of the project runs or waits just now. */
export function knowledgeRunning(project: number): boolean {
  return readingsOf(project).some(isOpen);
}

/** A part of the bar of a module: which part it is and its share in percent. */
export interface BarPart {
  part: (typeof KNOWLEDGE_PART)[keyof typeof KNOWLEDGE_PART];
  share: number;
}

/** The parts of the bar of a module, the persons by rank first. The colours stand for the rank in
 * this module and never for a person, because a person is not followed from module to module. */
export function barParts(module: KnowledgeModule): BarPart[] {
  const parts: BarPart[] = module.persons.map((person, index) => ({
    part: KNOWLEDGE_RANKS[index] ?? KNOWLEDGE_PART.rest,
    share: person.share,
  }));
  parts.push({ part: KNOWLEDGE_PART.rest, share: module.others });
  parts.push({ part: KNOWLEDGE_PART.nobody, share: module.nobody });
  return parts.filter((one) => one.share > 0);
}
