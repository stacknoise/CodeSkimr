import { createSignal } from "solid-js";
import { blockedBy, lastPart } from "./groupRows";
import type { BlockReason, SubChoice } from "./groupConsts";

/** The sub projects that the user chose in the tree: the folder and the name it will get. */
export function useChoice(taken: () => string[], rootName: () => string) {
  const [chosen, setChosen] = createSignal<SubChoice[]>([]);
  const paths = () => chosen().map((sub) => sub.path);
  const blocked = (path: string): BlockReason | null => blockedBy(path, [...taken(), ...paths()]);
  const has = (path: string) => paths().includes(path);
  const toggle = (path: string) => {
    if (has(path)) {
      setChosen((all) => all.filter((sub) => sub.path !== path));
    } else if (blocked(path) === null) {
      setChosen((all) => [...all, { path, name: lastPart(path, rootName()) }]);
    }
  };
  const rename = (path: string, name: string) =>
    setChosen((all) => all.map((sub) => (sub.path === path ? { ...sub, name } : sub)));
  const addAll = (wanted: string[]) =>
    setChosen((all) => [
      ...all,
      ...wanted
        .filter((path) => !all.some((sub) => sub.path === path))
        .map((path) => ({ path, name: lastPart(path, rootName()) })),
    ]);
  return { chosen, has, blocked, toggle, rename, addAll };
}

/** What the tree and the preview use of the choice. */
export type Choice = ReturnType<typeof useChoice>;
