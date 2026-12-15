import { createSignal, For, Show } from "solid-js";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { exportExplanationsOf, type ExportExplanation } from "../../shared/ui/exportPage";
import { AI_LEVEL } from "./consts";
import { InlineText } from "./InlineText";
import ai from "./Ai.module.css";
import styles from "./Explain.module.css";

/** Prefix of the ids of the tabs of the level. */
const LEVEL_ID_PREFIX = "export-explanation-level-";

/** The texts in the language of the page, or all of them if none is written in it. */
function inPageLanguage(all: readonly ExportExplanation[]): readonly ExportExplanation[] {
  const same = all.filter((text) => text.language === currentLanguage());
  return same.length > 0 ? same : all;
}

/** The kept explanation text of a symbol in an export, with the choice of the level when the
 * export holds both. There is no source and no AI connection in the file, so nothing is asked. */
export function ExportExplanationView(props: { symbol: number }) {
  const texts = () => inPageLanguage(exportExplanationsOf(props.symbol));
  const [level, setLevel] = createSignal<ExportExplanation["level"]>(AI_LEVEL.simple);
  const shown = () => texts().find((text) => text.level === level()) ?? texts()[0];
  const tabs = (): TabItem<ExportExplanation["level"]>[] =>
    texts().map(({ level: id }) => ({
      id,
      label: t(
        id === AI_LEVEL.simple
          ? I18N_KEYS.EXPLAIN_AI_LEVEL_SIMPLE
          : I18N_KEYS.EXPLAIN_AI_LEVEL_PRECISE,
      ),
    }));
  return (
    <div class={ai.body}>
      <p class={styles.dim}>{t(I18N_KEYS.EXPLAIN_EXPORT_NOTE)}</p>
      <Show when={texts().length > 1}>
        <TabBar
          tabs={tabs()}
          current={shown()?.level ?? AI_LEVEL.simple}
          idPrefix={LEVEL_ID_PREFIX}
          label={t(I18N_KEYS.EXPLAIN_AI_LEVEL)}
          onSelect={setLevel}
        />
      </Show>
      <For each={shown() ? [shown()] : []}>
        {(text) => (
          <p class={ai.text}>
            <InlineText text={text?.text ?? ""} />
          </p>
        )}
      </For>
    </div>
  );
}
