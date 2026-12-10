import { ARIA_ROLE } from "../../shared/ui/consts";
import { For, Show } from "solid-js";
import { moveAlongTabs } from "../../shared/keys/tabs";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { BareButton } from "../../shared/ui/Button";
import { ConstantsTab } from "./ConstantsTab";
import { LOOKUP_TAB, PANEL_ID, TAB_ID_PREFIX, TAB_STOP, type LookupTab } from "./consts";
import { lookupTab, showLookupTab } from "./lookup";
import { SimilarTab } from "./SimilarTab";
import styles from "./LookupScreen.module.css";

const TABS: readonly { id: LookupTab; label: MessageKey }[] = [
  { id: LOOKUP_TAB.constants, label: I18N_KEYS.LOOKUP_TAB_CONSTANTS },
  { id: LOOKUP_TAB.similar, label: I18N_KEYS.LOOKUP_TAB_SIMILAR },
];
const TAB_IDS = TABS.map((tab) => tab.id);

/** The tab bar; the arrow keys move along it. */
function TabBar() {
  return (
    <div
      class={styles.tabs}
      role="tablist"
      aria-label={t(I18N_KEYS.LOOKUP_TABS_LABEL)}
      onKeyDown={(event) =>
        moveAlongTabs(event, TAB_IDS, lookupTab(), showLookupTab, TAB_ID_PREFIX)
      }
    >
      <For each={TABS}>
        {(tab) => (
          <BareButton
            role={ARIA_ROLE.tab}
            id={`${TAB_ID_PREFIX}${tab.id}`}
            aria-controls={PANEL_ID}
            aria-selected={lookupTab() === tab.id}
            tabindex={lookupTab() === tab.id ? TAB_STOP.on : TAB_STOP.off}
            class={cx(styles.tab, lookupTab() === tab.id && styles.on)}
            onClick={() => showLookupTab(tab.id)}
          >
            {t(tab.label)}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The screen "Does this exist already?": the questions of the MCP tools `find_constants` and
 * `find_similar_code` for a person (issue #892, ADR 0099). */
export function LookupScreen() {
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.LOOKUP_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.LOOKUP_SUBTITLE)}</p>
      </header>
      <Show
        when={activeProject()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.LOOKUP_NO_PROJECT)}</p>}
      >
        {(project) => (
          <>
            <TabBar />
            <div id={PANEL_ID} role="tabpanel" aria-labelledby={`${TAB_ID_PREFIX}${lookupTab()}`}>
              <Show
                when={lookupTab() === LOOKUP_TAB.constants}
                fallback={<SimilarTab project={project()} />}
              >
                <ConstantsTab project={project()} />
              </Show>
            </div>
          </>
        )}
      </Show>
    </>
  );
}
