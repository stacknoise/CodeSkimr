import { createEffect, createSignal, on, onCleanup, Show, type Component } from "solid-js";
import { Dynamic } from "solid-js/web";
import { POPSTATE_EVENT } from "../../../app/consts";
import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { pushQuery, readQuery } from "../../../shared/navigation/screenState";
import { ToggleGroup } from "../../../shared/ui/ToggleGroup";
import type { LayersData } from "../types";
import { SHOW, VIEW, VIEW_QUERY, type Show as ShowChoice, type View } from "./consts";
import { clearPicture, loadPicture } from "./picture";
import { PictureView } from "./PictureView";
import styles from "./Picture.module.css";

/** The view the address asks for; the list unless it names the picture. */
function viewOfAddress(): View {
  return readQuery().get(VIEW_QUERY) === VIEW.picture ? VIEW.picture : VIEW.list;
}

/** Why the picture is not possible, `null` if it is. */
function pictureOff(data: LayersData): string | null {
  if (!data.scanned) {
    return t(I18N_KEYS.LAYERS_PICTURE_OFF_SCAN);
  }
  return data.layers.length === 0 ? t(I18N_KEYS.LAYERS_PICTURE_OFF_LAYERS) : null;
}

/** The state of the page: which view, which arrows, and the reading of the picture. */
function useView(props: { data: LayersData; project: number }) {
  const [view, setView] = createSignal<View>(viewOfAddress());
  const [show, setShow] = createSignal<ShowChoice>(SHOW.all);
  const off = () => pictureOff(props.data);
  const shown = () => (view() === VIEW.picture && off() === null ? VIEW.picture : VIEW.list);
  const choose = (next: View) => {
    setView(next);
    pushQuery({ [VIEW_QUERY]: next === VIEW.list ? null : next });
  };
  createEffect(
    on([shown, () => props.data], ([now, data]) => {
      clearPicture();
      if (now === VIEW.picture) {
        void loadPicture(props.project, data);
      }
    }),
  );
  const back = () => setView(viewOfAddress());
  window.addEventListener(POPSTATE_EVENT, back);
  onCleanup(() => {
    window.removeEventListener(POPSTATE_EVENT, back);
    clearPicture();
  });
  return { show, setShow, off, shown, choose };
}

/** The list (the editor) or the picture of the layers, chosen in a toggle group that the address
 * keeps (ADR 0157, ADR 0196). */
export function LayersView(props: {
  data: LayersData;
  project: number;
  editor: Component<{ data: LayersData; project: number }>;
}) {
  const state = useView(props);
  return (
    <>
      <div class={styles.views}>
        <ToggleGroup
          label={t(I18N_KEYS.LAYERS_PICTURE_VIEW_LABEL)}
          value={state.shown()}
          onChange={state.choose}
          options={[
            { id: VIEW.list, text: t(I18N_KEYS.LAYERS_PICTURE_VIEW_LIST) },
            {
              id: VIEW.picture,
              text: t(I18N_KEYS.LAYERS_PICTURE_VIEW_PICTURE),
              off: state.off() ?? undefined,
            },
          ]}
        />
      </div>
      <Show
        when={state.shown() === VIEW.picture}
        fallback={<Dynamic component={props.editor} data={props.data} project={props.project} />}
      >
        <PictureView show={state.show()} onShow={state.setShow} />
      </Show>
    </>
  );
}
