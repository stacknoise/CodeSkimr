import { t } from "./i18n";
import { I18N_KEYS } from "./keys";

/** The name that the program stores for the module that holds the code outside every namespace (ADR 0201). */
export const ROOT_MODULE_NAME = "(root)";

/** The text a screen shows for a module: the root module in the language of the user, others as they are. */
export function moduleLabel(name: string): string {
  return name === ROOT_MODULE_NAME ? t(I18N_KEYS.EXPLORER_NAMESPACE_ROOT) : name;
}
