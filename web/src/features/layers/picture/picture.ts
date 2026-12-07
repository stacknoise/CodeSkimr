import { createSignal } from "solid-js";
import { runCommand } from "../../../shared/api/commands";
import { failed, type Failure } from "../../explorer/failure";
import type { ModulesData } from "../../graph/types";
import type { RulesOut } from "../../rules/types";
import type { LayersData } from "../types";
import { COMMAND } from "./consts";
import { buildModel } from "./model";
import type { PictureModel } from "./types";

const [model, setModel] = createSignal<PictureModel | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
/** Counts the loads, so that an answer for a project that is no longer shown is dropped. */
let latest = 0;

/** What the picture shows; `null` while it is read. */
export const pictureModel = model;
/** The failure of the last read; `null` if it worked. */
export const pictureFailure = failure;
/** The id of the selected group of violations, `null` if nothing is selected. */
export const pictureSelected = selected;
/** Selects a group of violations, or nothing. */
export const selectGroup = setSelected;

/** Forgets what was read. */
export function clearPicture(): void {
  latest += 1;
  setModel(null);
  setFailure(null);
  setSelected(null);
}

/** Reads the modules and the rules of a project and puts the picture together; the layers are the
 * ones the page has read. */
export async function loadPicture(project: number, layers: LayersData): Promise<void> {
  const mine = ++latest;
  setModel(null);
  setFailure(null);
  try {
    const [modules, rules] = await Promise.all([
      runCommand<ModulesData>(COMMAND.modules, { project }),
      runCommand<RulesOut>(COMMAND.rules, { project }),
    ]);
    if (mine === latest) {
      setModel(
        buildModel({
          layers: layers.layers.map((layer) => layer.name),
          owned: Object.fromEntries(layers.layers.map((layer) => [layer.name, layer.namespaces])),
          modules,
          rules,
        }),
      );
    }
  } catch (error) {
    if (mine === latest) {
      setFailure(failed(error));
    }
  }
}
