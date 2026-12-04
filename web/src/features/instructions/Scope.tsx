import { Show } from "solid-js";
import { TEXT_SPACE } from "../../shared/ui/consts";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { showInExplorer } from "../change/jump";
import { LinkButton } from "../../shared/ui/Button";
import { LINKED_KINDS, SCOPE_KINDS, SCOPE_KIND } from "./consts";
import type { Scope } from "./types";
import styles from "./Instructions.module.css";

/** The words of a kind of scope. */
export function scopeWord(kind: string): string {
  const found = SCOPE_KINDS.find((one) => one.id === kind);
  return found === undefined ? kind : t(found.label);
}

/** What an instruction applies to: the kind and the name. The name of a module or a symbol is the
 * one link that leads to the explorer (UI principle: only the name leads there). `onJump` runs
 * first (the popup closes). */
export function ScopeLink(props: { scope: Scope; onJump?: () => void }) {
  const linked = () => LINKED_KINDS.includes(props.scope.kind);
  return (
    <>
      <span>{scopeWord(props.scope.kind)}</span>
      <Show when={props.scope.kind !== SCOPE_KIND.project}>
        {TEXT_SPACE}
        <Show when={linked()} fallback={<code class={styles.mono}>{props.scope.name}</code>}>
          <LinkButton
            title={t(I18N_KEYS.INSTR_SYMBOL_HINT)}
            onClick={(event) => {
              event.stopPropagation();
              props.onJump?.();
              const project = activeProject();
              if (project !== null) {
                void showInExplorer(project, props.scope.name, props.scope.kind);
              }
            }}
          >
            {props.scope.name}
          </LinkButton>
        </Show>
      </Show>
    </>
  );
}
