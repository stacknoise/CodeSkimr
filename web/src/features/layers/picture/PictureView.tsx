import { createMemo, For, Show } from "solid-js";
import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { LegendKey } from "../../../shared/legend/LegendKey";
import { LoadFailure } from "../../../shared/ui/LoadFailure";
import { Select } from "../../../shared/ui/Select";
import { ARROW, SHOW, SHOW_OPTIONS, type Show as ShowChoice } from "./consts";
import { place } from "./geometry";
import { pictureLines } from "./lines";
import { PicturePanel } from "./PicturePanel";
import { PictureSvg } from "./PictureSvg";
import { chipText } from "./text";
import { pictureFailure, pictureModel, pictureSelected, selectGroup } from "./picture";
import type { PictureModel } from "./types";
import styles from "./Picture.module.css";

/** The legend: three kinds of line, each switches its lines on and off. */
function Legend() {
  const key = (kind: string, text: string, look: string) => (
    <LegendKey
      hidden={pictureLines.isHidden(kind)}
      onToggle={() => pictureLines.toggle(kind)}
      sample={<i class={look} />}
    >
      {text}
    </LegendKey>
  );
  return (
    <div class={styles.legend}>
      {key(ARROW.allowed, t(I18N_KEYS.LAYERS_PICTURE_LEGEND_ALLOWED), styles.sampleAllowed ?? "")}
      {key(
        ARROW.violation,
        t(I18N_KEYS.LAYERS_PICTURE_LEGEND_VIOLATION),
        styles.sampleViolation ?? "",
      )}
      {key(ARROW.loose, t(I18N_KEYS.LAYERS_PICTURE_LEGEND_LOOSE), styles.sampleLoose ?? "")}
    </div>
  );
}

/** The choice of what to show: all arrows, or the violations only. */
function ShowChoose(props: { value: ShowChoice; onChange: (value: ShowChoice) => void }) {
  return (
    <label class={styles.choose}>
      {t(I18N_KEYS.LAYERS_PICTURE_SHOW_LABEL)}
      <Select
        value={props.value}
        onChange={(event) => props.onChange(event.currentTarget.value as ShowChoice)}
      >
        {/* dropdown-order: "all" first, as a choice such as "All" stays in front */}
        <For each={SHOW_OPTIONS}>{(one) => <option value={one.value}>{t(one.label)}</option>}</For>
      </Select>
    </label>
  );
}

function Drawing(props: { model: PictureModel; show: ShowChoice }) {
  const placed = createMemo(() => place(props.model, chipText));
  const isHidden = (kind: string) =>
    pictureLines.isHidden(kind) || (props.show === SHOW.violations && kind !== ARROW.violation);
  return (
    <div class={styles.body}>
      <div class={styles.canvas}>
        <PictureSvg
          state={{ placed: placed(), selected: pictureSelected(), isHidden, onSelect: selectGroup }}
        />
        <Show when={props.model.left > 0}>
          <p class={styles.note}>{t(I18N_KEYS.LAYERS_PICTURE_LEFT, { count: props.model.left })}</p>
        </Show>
      </div>
      <PicturePanel
        groups={props.model.groups}
        selected={pictureSelected()}
        onSelect={selectGroup}
      />
    </div>
  );
}

/** The picture of the layers with its toolbar, legend and side panel (ADR 0196). */
export function PictureView(props: { show: ShowChoice; onShow: (value: ShowChoice) => void }) {
  return (
    <>
      <LoadFailure failure={pictureFailure()} fallback={I18N_KEYS.LAYERS_PICTURE_FAILED} />
      <div class={styles.toolbar}>
        <ShowChoose value={props.show} onChange={props.onShow} />
        <Legend />
      </div>
      <Show
        when={pictureModel()}
        fallback={
          <Show when={pictureFailure() === null}>
            <p class={styles.note}>{t(I18N_KEYS.LAYERS_PICTURE_LOADING)}</p>
          </Show>
        }
      >
        {(model) => <Drawing model={model()} show={props.show} />}
      </Show>
    </>
  );
}
