import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import { Portal, render } from "solid-js/web";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { ESCAPE_KEY } from "../keys/consts";
import { useKeydown } from "../keys/keydown";
import { useLayer } from "../keys/layers";
import { BareButton, Button } from "../ui/Button";
import { ARIA_POPUP } from "../ui/consts";
import { Icon } from "../ui/Icon";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import {
  COLUMN_ATTRIBUTE,
  BAND_TAG,
  COLUMN_NAME_ATTRIBUTE,
  HEAD_CELL_SELECTOR,
  HOLDER_TAG,
  MENU_ICON,
  MENU_ICON_SIZE,
  HIDDEN_ATTRIBUTE,
  MENU_GAP_PX,
  MENU_HOST_ATTRIBUTE,
  MENU_MIN_COLUMNS,
  PIXEL_UNIT,
  ROW_DRAG_TYPE,
  ROW_KEY_DELTA,
} from "./consts";
import type { LayoutControl } from "./layout";
import styles from "./ColumnsMenu.module.css";

/** The names of the columns as the head of the table shows them, by id. */
function columnNames(table: HTMLElement): Map<string, string> {
  const heads = table.querySelectorAll<HTMLElement>(`th[${COLUMN_ATTRIBUTE}]`);
  return new Map(
    Array.from(heads).map((head) => [
      head.getAttribute(COLUMN_ATTRIBUTE) ?? "",
      head.getAttribute(COLUMN_NAME_ATTRIBUTE) ?? head.textContent ?? "",
    ]),
  );
}

/** Where the menu stands: under the button, ending at its right edge. */
function placeUnder(button: HTMLElement | undefined): Record<string, string> {
  const box = button?.getBoundingClientRect();
  return box === undefined
    ? {}
    : {
        top: `${box.bottom + MENU_GAP_PX}${PIXEL_UNIT}`,
        right: `${window.innerWidth - box.right}${PIXEL_UNIT}`,
      };
}

/** The grip of a row: drag it, or press the arrow keys on it. The first column has none. */
function Grip(props: { control: LayoutControl; id: string; name: string; first: boolean }) {
  return (
    <Show when={!props.first} fallback={<span class={styles.grip} />}>
      <BareButton
        class={styles.grip}
        aria-label={t(I18N_KEYS.TABLE_COLUMNS_MOVE, { name: props.name })}
        title={t(I18N_KEYS.TABLE_COLUMNS_MOVE, { name: props.name })}
        onKeyDown={(event) => {
          const delta = ROW_KEY_DELTA[event.key];
          if (delta !== undefined) {
            event.preventDefault();
            props.control.move(props.id, delta);
          }
        }}
      >
        <Icon name={MENU_ICON.grip} size={MENU_ICON_SIZE} />
      </BareButton>
    </Show>
  );
}

/** The handlers of the drag of a row: it carries its column and a row it is dropped on takes it in
 * front of itself. The first row is no place to drop on. */
function rowDrag(props: {
  control: LayoutControl;
  id: string;
  first: boolean;
  dragged: string | null;
  onDrag: (id: string | null) => void;
}) {
  return {
    start: (event: DragEvent) => {
      event.dataTransfer?.setData(ROW_DRAG_TYPE, props.id);
      props.onDrag(props.id);
    },
    over: (event: DragEvent) => !props.first && event.preventDefault(),
    drop: (event: DragEvent) => {
      event.preventDefault();
      const moved = props.dragged ?? event.dataTransfer?.getData(ROW_DRAG_TYPE) ?? null;
      if (moved !== null) {
        props.control.place(moved, props.id);
      }
      props.onDrag(null);
    },
  };
}

/** One column of the menu: its grip (drag, or the arrow keys) and its switch. The first column
 * cannot be switched off or moved. */
function ColumnRow(props: {
  control: LayoutControl;
  id: string;
  name: string;
  first: boolean;
  dragged: string | null;
  onDrag: (id: string | null) => void;
}) {
  const hidden = () => props.control.layout().hidden.includes(props.id);
  const drag = rowDrag(props);
  return (
    <div
      class={styles.row}
      draggable={!props.first}
      onDragStart={drag.start}
      onDragOver={drag.over}
      onDrop={drag.drop}
      onDragEnd={() => props.onDrag(null)}
    >
      <Grip control={props.control} id={props.id} name={props.name} first={props.first} />
      <ToggleSwitch
        class={styles.switch}
        checked={!hidden()}
        disabled={props.first}
        title={props.first ? t(I18N_KEYS.TABLE_COLUMNS_FIRST_FIXED) : undefined}
        onChange={() => props.control.toggle(props.id)}
      >
        {props.name}
      </ToggleSwitch>
    </div>
  );
}

/** The end of the menu: "Show all" and the note that the choice is kept. */
function Footer(props: { control: LayoutControl }) {
  return (
    <div class={styles.footer}>
      <Button
        small
        disabled={props.control.layout().hidden.length === 0}
        onClick={props.control.showAll}
      >
        {t(I18N_KEYS.TABLE_COLUMNS_SHOW_ALL)}
      </Button>
      <span class={styles.saved}>{t(I18N_KEYS.TABLE_COLUMNS_SAVED)}</span>
    </div>
  );
}

/** The menu: one row for every column, and "Show all" at the end. */
function Menu(props: {
  control: LayoutControl;
  table: HTMLElement;
  at: Record<string, string>;
  setRoot: (element: HTMLDivElement) => void;
}) {
  const [dragged, setDragged] = createSignal<string | null>(null);
  const names = columnNames(props.table);
  return (
    <div
      ref={props.setRoot}
      class={styles.menu}
      style={props.at}
      role="group"
      aria-label={t(I18N_KEYS.TABLE_COLUMNS_TITLE)}
    >
      <div class={styles.title}>{t(I18N_KEYS.TABLE_COLUMNS_TITLE)}</div>
      <For each={props.control.layout().order}>
        {(id, at) => (
          <ColumnRow
            control={props.control}
            id={id}
            name={names.get(id) ?? id}
            first={at() === 0}
            dragged={dragged()}
            onDrag={setDragged}
          />
        )}
      </For>
      <Footer control={props.control} />
    </div>
  );
}

/** Closes the menu with Esc and with a press outside the button and the menu. */
function useDismiss(open: () => boolean, close: () => void, inside: (node: Node) => boolean) {
  useLayer(open);
  useKeydown((event) => {
    if (open() && event.key === ESCAPE_KEY) {
      close();
    }
  });
  createEffect(() => {
    if (!open()) {
      return;
    }
    const outside = (event: Event) => {
      if (!inside(event.target as Node)) {
        close();
      }
    };
    document.addEventListener("pointerdown", outside);
    onCleanup(() => document.removeEventListener("pointerdown", outside));
  });
}

/** The gear in the head of a table: it opens the menu of the columns. */
export function ColumnsMenu(props: { control: LayoutControl; table: HTMLElement }) {
  const [open, setOpen] = createSignal(false);
  let button: HTMLButtonElement | undefined;
  let menu: HTMLDivElement | undefined;
  useDismiss(
    open,
    () => setOpen(false),
    (node) => button?.contains(node) === true || menu?.contains(node) === true,
  );
  return (
    <>
      <Button
        small
        icon
        ref={(element) => (button = element)}
        title={t(I18N_KEYS.TABLE_COLUMNS_BUTTON)}
        aria-label={t(I18N_KEYS.TABLE_COLUMNS_BUTTON)}
        aria-haspopup={ARIA_POPUP.dialog}
        aria-expanded={open()}
        onClick={() => setOpen(!open())}
      >
        <Icon name={MENU_ICON.gear} size={MENU_ICON_SIZE} />
      </Button>
      <Show when={open()}>
        <Portal>
          <Menu
            control={props.control}
            table={props.table}
            at={placeUnder(button)}
            setRoot={(element) => (menu = element)}
          />
        </Portal>
      </Show>
    </>
  );
}

/** The band above a table that says how many columns are hidden and shows them again. */
function HiddenBand(props: { control: LayoutControl }) {
  const count = () => props.control.layout().hidden.length;
  return (
    <Show when={count() > 0}>
      <span>{t(I18N_KEYS.TABLE_COLUMNS_HIDDEN, { count: count() })}</span>
      <BareButton class={styles.link} onClick={props.control.showAll}>
        {t(I18N_KEYS.TABLE_COLUMNS_SHOW_ALL)}
      </BareButton>
    </Show>
  );
}

/** What was added to a table: the holder of the button and the band, and what stops them. */
interface Mounted {
  button: HTMLElement;
  band: HTMLElement;
  stop: () => void;
}

const mounted = new WeakMap<HTMLElement, Mounted>();

/** The head cell the button stands in: the last one that is shown. */
function hostCell(table: HTMLElement): HTMLElement | null {
  const cells = table.querySelectorAll<HTMLElement>(HEAD_CELL_SELECTOR);
  const shown = Array.from(cells).filter((cell) => !cell.hasAttribute(HIDDEN_ATTRIBUTE));
  return shown[shown.length - 1] ?? null;
}

/** Adds the column menu to a table that has at least two columns: the button in the last shown
 * head cell (it moves with the layout) and the band of hidden columns above the table. Safe to
 * call again and again; a table that is gone is forgotten by the caller. */
export function mountColumnsMenu(table: HTMLElement, control: LayoutControl): void {
  if (control.ids.length < MENU_MIN_COLUMNS) {
    return;
  }
  const host = hostCell(table);
  if (host === null) {
    return;
  }
  let own = mounted.get(table);
  if (own === undefined) {
    const button = document.createElement(HOLDER_TAG);
    const band = document.createElement(BAND_TAG);
    band.className = styles.band ?? "";
    button.className = styles.holder ?? "";
    table.insertBefore(band, table.firstChild);
    const stops = [
      render(() => <ColumnsMenu control={control} table={table} />, button),
      render(() => <HiddenBand control={control} />, band),
    ];
    own = { button, band, stop: () => stops.forEach((stop) => stop()) };
    mounted.set(table, own);
  }
  if (own.button.parentElement !== host) {
    mounted.get(table)?.button.parentElement?.removeAttribute(MENU_HOST_ATTRIBUTE);
    host.append(own.button);
    host.setAttribute(MENU_HOST_ATTRIBUTE, "");
  }
}
