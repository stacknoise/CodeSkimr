import { describe, expect, it } from "vitest";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { APPLIES_SCAN_TEXTS, APPLIES_TEXTS, EDIT } from "./consts";

describe("the words of the dialog for when a saved value counts", () => {
  it("says at once for a value that is read at every use and from the next start for the others", () => {
    expect(APPLIES_TEXTS[EDIT.now]?.title).toBe(I18N_KEYS.SETTINGS_SETTING_APPLIES_NOW);
    expect(APPLIES_TEXTS[EDIT.start]?.title).toBe(I18N_KEYS.SETTINGS_SETTING_APPLIES_START);
  });

  it("falls back to the next scan for every other value", () => {
    expect(APPLIES_TEXTS[EDIT.scan]).toBeUndefined();
    expect(APPLIES_SCAN_TEXTS.title).toBe(I18N_KEYS.SETTINGS_SETTING_APPLIES_SCAN);
  });
});
