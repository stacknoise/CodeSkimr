import { Show, type JSX } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useScanLock } from "./InProject";
import { PrimaryButton } from "../../shared/ui/Button";
import styles from "./Tabs.module.css";

/** The foot of the tab Notes and the tab Tasks: the button that adds one (mock 14: "+ Add note"),
 * or the form once it was pressed, and the hint at the keys. */
export function Adder(props: {
  adding: boolean;
  label: string;
  onAdd: () => void;
  children: JSX.Element;
}) {
  const lock = useScanLock();
  return (
    <>
      <Show
        when={props.adding}
        fallback={
          <PrimaryButton class={styles.plus} {...lock} onClick={props.onAdd}>
            {props.label}
          </PrimaryButton>
        }
      >
        {props.children}
      </Show>
      <p class={styles.keys}>{t(I18N_KEYS.ANNOTATIONS_KEYS_HINT)}</p>
    </>
  );
}
