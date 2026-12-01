import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import { type MessageKey, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { busyReason } from "../projects/busy";
import { rescanProject } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { NEW_SCAN_CLOSE_KEY } from "./consts";
import { runsElsewhere } from "./jobs";
import { elsewhereText } from "./jobsView";
import styles from "./NewScanMenu.module.css";

/** One kind of scan in the menu: its name, the sentence under it and the request it makes. */
interface Kind {
  title: MessageKey;
  hint: MessageKey;
  run: (project: number) => void;
}

/** The three kinds of scan (ADR 0155, decision 4); the requests are the ones the three buttons
 * made before. The first is the default. */
const KINDS: readonly Kind[] = [
  {
    title: I18N_KEYS.SCAN_NEW_INCREMENTAL,
    hint: I18N_KEYS.SCAN_NEW_INCREMENTAL_HINT,
    run: (project) => void rescanProject(project),
  },
  {
    title: I18N_KEYS.PROJECTS_LEVEL2_STAGE1_ONLY,
    hint: I18N_KEYS.PROJECTS_LEVEL2_STAGE1_ONLY_HINT,
    run: (project) => void rescanProject(project, false),
  },
  {
    title: I18N_KEYS.PROJECTS_LEVEL2_FULL_RESCAN,
    hint: I18N_KEYS.PROJECTS_LEVEL2_FULL_RESCAN_HINT,
    run: (project) => void rescanProject(project, true, true),
  },
];

/** Why the button is off: a scan of another program names itself, a scan here says that it runs;
 * `undefined` when a scan can start. */
function offReason(row: ProjectRow): string | undefined {
  const origin = row.running_in;
  if (runsElsewhere(origin)) {
    return elsewhereText(I18N_KEYS.SCAN_EXTERNAL_REASON, origin);
  }
  return busyReason(row.id);
}

/** The entries of the open menu. */
function MenuList(props: { onPick: (kind: Kind) => void }) {
  return (
    <div class={styles.menu} role="menu">
      <For each={KINDS}>
        {(kind) => (
          <button
            type="button"
            role="menuitem"
            class={styles.item}
            onClick={() => props.onPick(kind)}
          >
            <strong>{t(kind.title)}</strong>
            <small>{t(kind.hint)}</small>
          </button>
        )}
      </For>
    </div>
  );
}

/** Closes a menu on a click beside it: while `open()` is true, a click outside `host()` calls
 * `close`. */
function closeOnClickAway(
  open: () => boolean,
  host: () => HTMLElement | undefined,
  close: () => void,
): void {
  createEffect(() => {
    if (!open()) return;
    const away = (event: MouseEvent) => {
      if (!host()?.contains(event.target as Node)) close();
    };
    document.addEventListener("click", away);
    onCleanup(() => document.removeEventListener("click", away));
  });
}

/** The button "New scan" and its menu for the kind of scan. While a scan runs here or in another
 * program the button stays, switched off, and names the reason as its tooltip. */
export function NewScanMenu(props: { row: ProjectRow }) {
  const [open, setOpen] = createSignal(false);
  useLayer(open);
  useKeydown((event) => {
    if (event.key === NEW_SCAN_CLOSE_KEY && open()) {
      setOpen(false);
    }
  });
  let host: HTMLSpanElement | undefined;
  closeOnClickAway(
    open,
    () => host,
    () => setOpen(false),
  );
  const reason = () => offReason(props.row);
  const pick = (kind: Kind) => {
    setOpen(false);
    kind.run(props.row.id);
  };
  return (
    <span class={styles.host} ref={host}>
      <button
        type="button"
        class={styles.button}
        aria-haspopup="menu"
        aria-expanded={open()}
        disabled={reason() !== undefined}
        title={reason()}
        onClick={() => setOpen(!open())}
      >
        {t(I18N_KEYS.SCAN_NEW)}
      </button>
      <Show when={open() && reason() === undefined}>
        <MenuList onPick={pick} />
      </Show>
    </span>
  );
}
