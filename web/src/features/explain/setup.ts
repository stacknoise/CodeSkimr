import { SETTINGS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { SETTINGS_TAB } from "../settings/consts";
import { showSettingsTab } from "../settings/tab";

/** Opens the settings on the tab of the AI explanation. */
export function openAiSettings(): void {
  showSettingsTab(SETTINGS_TAB.ai);
  navigate(SETTINGS_ROUTE.path);
}
