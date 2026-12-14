import { createEffect, onMount, Show } from "solid-js";
import { activeProject } from "../../shared/project/active";
import { hasPathAddress, readPathAddress, writePathAddress } from "./address";
import { PathView } from "./PathView";
import { applyPathAddress, pathAddress } from "./path";

/** The page "Path" of the rail, directly under the dependencies (ADR 0217): the shortest call path
 * between two symbols of the open project. The rail keeps the page shut without a project. The
 * ends and the limits are in the address, so that a link or the way back finds the page as it was
 * (ADR 0157). */
export function PathScreen() {
  onMount(() => {
    if (hasPathAddress()) {
      applyPathAddress(readPathAddress());
    }
  });
  createEffect(() => writePathAddress(pathAddress()));
  return <Show when={activeProject()}>{(project) => <PathView project={project()} />}</Show>;
}
