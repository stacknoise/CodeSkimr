import { createSignal } from "solid-js";
import { I18N_KEYS, type I18nKey } from "../../../shared/i18n/keys";
import { runCommand } from "../../../shared/api/commands";
import { failed, type Failure } from "../../explorer/failure";
import type { ModulesData } from "../types";
import type { LayersData } from "../../layers/types";
import type { RulesOut } from "../../rules/types";
import { levelRows } from "../../layers/draft";
import { COMMAND } from "./consts";
import { buildModel } from "./model";
import type { PictureModel } from "./types";

const [model, setModel] = createSignal<PictureModel | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
const [off, setOff] = createSignal<I18nKey | null>(null);
/** Counts the loads, so that an answer for a project that is no longer shown is dropped. */
let latest = 0;

/** What the picture shows; `null` while it is read. */
export const pictureModel = model;
/** The failure of the last read; `null` if it worked. */
export const pictureFailure = failure;
/** Why there is no picture (no scan, no layers), `null` if there is one. */
export const pictureOff = off;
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
  setOff(null);
}

/** The reason why the layers allow no picture, `null` if they do. */
function reasonOff(layers: LayersData): I18nKey | null {
  if (!layers.scanned) {
    return I18N_KEYS.LAYERS_PICTURE_OFF_SCAN;
  }
  return layers.layers.length === 0 ? I18N_KEYS.LAYERS_PICTURE_OFF_LAYERS : null;
}

/** Reads the layers, the modules and the rules of a project and puts the picture together. */
export async function loadPicture(project: number): Promise<void> {
  clearPicture();
  const mine = latest;
  try {
    const layers = await runCommand<LayersData>(COMMAND.layers, { project });
    if (mine !== latest) {
      return;
    }
    const reason = reasonOff(layers);
    if (reason !== null) {
      setOff(reason);
      return;
    }
    const [modules, rules] = await Promise.all([
      runCommand<ModulesData>(COMMAND.modules, { project }),
      runCommand<RulesOut>(COMMAND.rules, { project }),
    ]);
    if (mine === latest) {
      setModel(
        buildModel({
          layers: layers.layers.map((layer) => layer.name),
          levelRows: levelRows(layers.layers),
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
