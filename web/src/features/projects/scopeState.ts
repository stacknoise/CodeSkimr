import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { SCOPE_COMMAND } from "./consts";
import { failed, rescanProject, type Failure } from "./projects";
import { differs, type ScopeAnswer, type ScopeChoice } from "./scope";
import { keepScopeDraft, scopeDraftOf } from "./scopeDraft";

/** Saves what a project leaves out. The unsaved choice is gone then. */
export async function saveScope(project: number, chosen: ScopeChoice): Promise<void> {
  await runCommand(SCOPE_COMMAND.set, { project, ...chosen });
  keepScopeDraft(project, null);
}

/** What the scope page of one project shows: the answer of the server, what the user chose so
 * far, and whether it is being read, saved or failed. */
export function useScopeState(project: () => number) {
  const [answer, setAnswer] = createSignal<ScopeAnswer | null>(null);
  const [choice, setChosen] = createSignal<ScopeChoice | null>(null);
  // An unsaved choice stays with the project, so a change of the tab does not lose it.
  const setChoice = (next: ScopeChoice) => {
    setChosen(next);
    const saved = answer()?.scope;
    keepScopeDraft(project(), saved !== undefined && differs(saved, next) ? next : null);
  };
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const [saving, setSaving] = createSignal(false);
  const load = async () => {
    setFailure(null);
    try {
      const read = await runCommand<ScopeAnswer>(SCOPE_COMMAND.get, { project: project() });
      setAnswer(read);
      setChosen(scopeDraftOf(project()) ?? read.scope);
    } catch (error) {
      setFailure(failed(error));
    }
  };
  const save = async () => {
    const chosen = choice();
    if (chosen === null || saving()) {
      return;
    }
    setSaving(true);
    setFailure(null);
    try {
      await saveScope(project(), chosen);
      await rescanProject(project());
      await load();
    } catch (error) {
      setFailure(failed(error));
    } finally {
      setSaving(false);
    }
  };
  return { answer, choice, setChoice, failure, saving, load, save };
}

/** The state of the scope page. */
export type ScopeState = ReturnType<typeof useScopeState>;
