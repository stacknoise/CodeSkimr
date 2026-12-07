import { describe, expect, it } from "vitest";
import { t } from "./i18n";
import { I18N_KEYS } from "./keys";
import { moduleLabel, ROOT_MODULE_NAME } from "./moduleName";

describe("moduleLabel", () => {
  it("shows the root module with the text of the user interface", () => {
    expect(moduleLabel(ROOT_MODULE_NAME)).toBe(t(I18N_KEYS.EXPLORER_NAMESPACE_ROOT));
  });

  it("leaves other modules as they are", () => {
    expect(moduleLabel("App.Views")).toBe("App.Views");
  });
});
