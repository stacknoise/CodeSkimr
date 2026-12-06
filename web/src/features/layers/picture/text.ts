import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { CHIP } from "./consts";
import type { Chip } from "./types";

/** The text of a chip inside a band. */
export function chipText(chip: Chip): string {
  return t(
    chip.kind === CHIP.cycle
      ? I18N_KEYS.LAYERS_PICTURE_CHIP_CYCLE
      : I18N_KEYS.LAYERS_PICTURE_CHIP_RULE,
    { from: chip.from, to: chip.to, count: chip.count },
  );
}
