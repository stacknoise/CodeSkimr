import { createEffect, createMemo, createSignal, For, on, onCleanup, Show } from "solid-js";
import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { LegendKey } from "../../../shared/legend/LegendKey";
import { LoadFailure } from "../../../shared/ui/LoadFailure";
import { Button } from "../../../shared/ui/Button";
import { cx } from "../../../shared/ui/cx";
import { Select } from "../../../shared/ui/Select";
import { PX } from "../consts";
import type { Size, View } from "../types";
import { useNavigation } from "../useNavigation";
import { fit, transformOf } from "../viewport";
import { NavigationHint } from "../NavigationHint";
import { ConnectedLevelSwitch } from "../LevelSwitch";
import { ViewSwitch } from "../ViewSwitch";
import { graphData, setGraphView } from "../graph";
import { activeProject } from "../../../shared/project/active";
import { writePictureShow, readPictureShow } from "../address";
import { PICTURE_GROUP_NAME, PICTURE_VIEW_NAME, VIEW } from "../consts";
import { keepView, recall } from "../viewMemory";
import { useSizeReport } from "../useSizeReport";
import canvas from "../GraphCanvas.module.css";
import { ARROW, SHOW, SHOW_OPTIONS, type Show as ShowChoice } from "./consts";
import { place, type Placed } from "./geometry";
import { pictureLines } from "./lines";
import { PicturePanel } from "./PicturePanel";
import { PictureSvg, type PictureState } from "./PictureSvg";
import { chipText } from "./text";
import {
  clearPicture,
  loadPicture,
  pictureFailure,
  pictureModel,
  pictureOff,
  pictureSelected,
  selectGroup,
} from "./picture";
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

/** Keeps the zoom and the place of the drawing in the entry of the history and puts them back once
 * the drawing is fitted for the first time (ADR 0157). */
function useResume(
  placed: () => unknown,
  size: () => Size,
  view: () => View,
  setView: (view: View) => void,
): void {
  const remembered = recall<View>(PICTURE_VIEW_NAME);
  const [waiting, setWaiting] = createSignal(true);
  createEffect(
    on([placed, size], () => {
      const project = activeProject();
      if (waiting() && size().width > 0 && project !== null) {
        setWaiting(false);
        const back = remembered(project);
        if (back !== null) {
          setView(back);
        }
      }
    }),
  );
  keepView<View>(PICTURE_VIEW_NAME, activeProject, () => (waiting() ? null : view()));
}

/** Keeps the selected group of violations in the entry of the history and selects it again once the
 * picture is read, if it still exists (ADR 0157). */
function useGroupMemory(): void {
  const remembered = recall<{ id: string | null }>(PICTURE_GROUP_NAME);
  const [waiting, setWaiting] = createSignal(true);
  createEffect(
    on(pictureModel, (model) => {
      const project = activeProject();
      if (model === null || !waiting() || project === null) {
        return;
      }
      setWaiting(false);
      const id = remembered(project)?.id ?? null;
      if (id !== null && model.groups.some((group) => group.id === id)) {
        selectGroup(id);
      }
    }),
  );
  keepView<{ id: string | null }>(PICTURE_GROUP_NAME, activeProject, () =>
    waiting() ? null : { id: pictureSelected() },
  );
}

/** What the drawing needs: the places, the selection, and which arrows the choice of "Show" and the legend hide. */
function stateOf(placed: Placed, show: ShowChoice): PictureState {
  return {
    placed,
    selected: pictureSelected(),
    violationsLit: show === SHOW.violations,
    isHidden: (kind) =>
      pictureLines.isHidden(kind) || (show === SHOW.violations && kind !== ARROW.violation),
    onSelect: selectGroup,
  };
}

/** The drawing with the zoom and the pan of the other diagrams: the wheel zooms around the pointer,
 * a drag on the background pans, and the picture is fitted when it is read and on "Fit". */
function Zoomable(props: { model: PictureModel; show: ShowChoice; fitting: number }) {
  let area: HTMLDivElement | undefined;
  const [view, setView] = createSignal<View>({ scale: 1, x: 0, y: 0 });
  const [size, setSize] = createSignal<Size>({ width: 0, height: 0 });
  const placed = createMemo(() => place(props.model, chipText));
  const state = (): PictureState => stateOf(placed(), props.show);
  const navigation = useNavigation(() => area, view, setView);
  const refit = () => setView(fit(placed(), size()));
  createEffect(on([placed, size, () => props.fitting], refit));
  useResume(placed, size, view, setView);
  useSizeReport(() => area, setSize);
  return (
    <div
      ref={area}
      class={cx(canvas.area, navigation.grabbing() && canvas.grab)}
      onPointerDown={navigation.start}
      onPointerMove={navigation.move}
      onPointerUp={navigation.stop}
      onPointerCancel={navigation.stop}
    >
      <div
        class={cx(canvas.stage, navigation.moving() && canvas.moving)}
        style={{
          width: placed().width + PX,
          height: placed().height + PX,
          transform: transformOf(view()),
        }}
      >
        <PictureSvg state={state()} />
      </div>
    </div>
  );
}

/** The bar above the picture: the view, what to show, and "Fit". */
function Bar(props: { show: ShowChoice; onShow: (value: ShowChoice) => void; onFit: () => void }) {
  return (
    <div class={styles.toolbar}>
      <ViewSwitch view={VIEW.picture} matrixPossible={false} pictureOk onView={setGraphView} />
      <ConnectedLevelSwitch />
      <ShowChoose value={props.show} onChange={props.onShow} />
      <Button small onClick={props.onFit}>
        {t(I18N_KEYS.GRAPH_ACTION_FIT)}
      </Button>
      <NavigationHint />
    </div>
  );
}

/** The state of the view: reads the picture of the project and forgets it when it is left. */
function useLoading(project: () => number) {
  // The map is read again when a scan ends, and its snapshot says so: the picture follows it.
  createEffect(
    on([project, () => graphData()?.snapshot], ([now]) => {
      void loadPicture(now);
    }),
  );
  onCleanup(clearPicture);
}

/** What is under the bar: the reason or the failure, or the drawing with its notes and legend. */
function Content(props: { show: ShowChoice; fitting: number }) {
  return (
    <>
      <LoadFailure failure={pictureFailure()} fallback={I18N_KEYS.LAYERS_PICTURE_FAILED} />
      <Show when={pictureOff()}>{(key) => <p class={styles.barNote}>{t(key())}</p>}</Show>
      <Show
        when={pictureModel()}
        fallback={
          <Show when={pictureFailure() === null && pictureOff() === null}>
            <p class={styles.barNote}>{t(I18N_KEYS.LAYERS_PICTURE_LOADING)}</p>
          </Show>
        }
      >
        {(model) => (
          <>
            <Zoomable model={model()} show={props.show} fitting={props.fitting} />
            <Show when={model().left > 0}>
              <p class={styles.barNote}>
                {t(I18N_KEYS.LAYERS_PICTURE_LEFT, { count: model().left })}
              </p>
            </Show>
            <Legend />
          </>
        )}
      </Show>
    </>
  );
}

/** The picture of the layers on the dependencies page (ADR 0196): bar, zoomable drawing, legend at
 * the bottom like the other diagrams, and the side panel of the selected violation. */
export function PictureView(props: { project: number }) {
  const [show, setShow] = createSignal<ShowChoice>(readPictureShow());
  const [fitting, setFitting] = createSignal(0);
  createEffect(() => writePictureShow(show()));
  useGroupMemory();
  useLoading(() => props.project);
  return (
    <>
      <div class={styles.pane}>
        <Bar show={show()} onShow={setShow} onFit={() => setFitting(fitting() + 1)} />
        <Content show={show()} fitting={fitting()} />
      </div>
      <Show when={pictureModel()}>
        {(model) => (
          <PicturePanel
            groups={model().groups}
            selected={pictureSelected()}
            onSelect={selectGroup}
          />
        )}
      </Show>
    </>
  );
}
