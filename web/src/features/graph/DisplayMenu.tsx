import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeCount, SwitchMenu, type SwitchMenuItem } from "../../shared/ui/SwitchMenu";

/** The menu "Display" of a toolbar of the dependencies page: its on/off options in one place, with
 * the number of the options that are on ("Display (3)"). */
export function DisplayMenu(props: { items: readonly SwitchMenuItem[] }) {
  const label = () => {
    const count = activeCount(props.items);
    return count > 0
      ? t(I18N_KEYS.GRAPH_DISPLAY_COUNT, { count })
      : t(I18N_KEYS.GRAPH_DISPLAY_LABEL);
  };
  return <SwitchMenu label={label()} items={props.items} />;
}
