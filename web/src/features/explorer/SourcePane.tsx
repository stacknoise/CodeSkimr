// code-plain: the source view draws its own highlighted lines in two aligned columns
import { createEffect, createMemo, For, Match, Show, Switch } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { showUsages } from "../../shared/navigation/navigation";
import { COPY, ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { Icon, type IconName } from "../../shared/ui/Icon";
import { createCopier } from "../../shared/ui/copier";
import { COPY_ICON, COPY_IDLE, MARK_CENTRE, NO_TEXT, LINE_BREAK, PILL_SEPARATOR } from "./consts";
import { sourceWidth } from "./layout";
import { lineRange } from "./format";
import { type Segment, segments } from "./segments";
import { currentMember, currentType, explorerPlace, focusedLine } from "./explorer";
import { sourceChanges, sourceError, sourceInfo, sourceLoading } from "./source";
import live from "../../shared/live/live.module.css";
import { MARK } from "../../shared/live/consts";
import type { SourceInfo } from "./types";
import { ErrorDetails } from "../../shared/ui/ErrorDetails";
import syntax from "../../shared/code/Syntax.module.css";
import { Button } from "../../shared/ui/Button";
import styles from "./SourcePane.module.css";

function Note(props: { text: string; alert?: boolean; code?: ErrorCode | null }) {
  return (
    <div class={styles.note} role={props.alert ? "alert" : undefined}>
      {props.text}
      <Show when={props.code}>{(code) => <ErrorDetails code={code()} message={props.text} />}</Show>
    </div>
  );
}

/** Alt+click on the name of a symbol in the code opens its usages (blueprint 15.4). */
function onNameClick(event: MouseEvent): void {
  const target = event.target;
  const symbol = target instanceof HTMLElement ? target.dataset.symbol : undefined;
  if (event.altKey && symbol !== undefined) {
    showUsages(Number(symbol), explorerPlace());
    event.preventDefault();
  }
}

/** The class of the colour of a piece; plain code has none (`styles.plain` is no rule). */
function colourOf(piece: Segment): string | undefined {
  return piece.tokenClass === null ? undefined : syntax[piece.tokenClass];
}

/** The button "Copy code", the usual icon of two sheets. It turns into a tick for a moment when the
 * code is on the clipboard, and into a cross when it is not. The name and the tooltip say the same
 * in words, and an invisible status tells a screen reader what happened. The code can always be selected by hand. */
function CopyButton(props: { lines: string[] }) {
  const { state, copy } = createCopier();
  const label = () =>
    state() === COPY.copied
      ? t(I18N_KEYS.EXPLORER_SOURCE_COPIED)
      : state() === COPY.failed
        ? t(I18N_KEYS.EXPLORER_SOURCE_COPY_FAILED)
        : t(I18N_KEYS.EXPLORER_SOURCE_COPY);
  const icon = (): IconName => COPY_ICON[state() ?? COPY_IDLE];
  return (
    <>
      <Button
        icon
        class={styles.copy}
        onClick={() => copy(props.lines.join(LINE_BREAK))}
        aria-label={label()}
        title={label()}
      >
        <Icon name={icon()} size={ICON_SIZE_MEDIUM} />
      </Button>
      <span class={styles.srOnly} role="status">
        {state() === null ? NO_TEXT : label()}
      </span>
    </>
  );
}

/** The line that a jump asked for, as the place in the lines shown (counted from 0); `null` if there
 * is none or it lies outside the lines of the shown symbol. */
function markedIndex(info: SourceInfo): number | null {
  const mark = focusedLine();
  const shown = currentMember() ?? currentType();
  if (mark === null || mark.symbol !== shown) {
    return null;
  }
  const index = mark.line - info.first_line;
  return index >= 0 && index < info.lines.length ? index : null;
}

/** The marked line of the lines shown, and the refs of the box and the band that put it in view:
 * the line is brought into the middle of the box once the lines are drawn. */
function useMark(info: () => SourceInfo) {
  let box: HTMLDivElement | undefined;
  let band: HTMLDivElement | undefined;
  const marked = createMemo(() => markedIndex(info()));
  createEffect(() => {
    if (marked() !== null && box !== undefined && band !== undefined) {
      box.scrollTop =
        band.offsetTop - box.clientHeight * MARK_CENTRE + band.offsetHeight * MARK_CENTRE;
    }
  });
  return {
    marked,
    boxRef: (element: HTMLDivElement) => (box = element),
    bandRef: (element: HTMLDivElement) => (band = element),
  };
}

/** A piece of the code: plain, coloured, or the name of a symbol (alt+click opens its usages). */
function Piece(props: { piece: Segment }) {
  return (
    <Show
      when={props.piece.symbol !== null}
      fallback={
        <Show when={colourOf(props.piece)} fallback={props.piece.text}>
          {(colour) => <span class={colour()}>{props.piece.text}</span>}
        </Show>
      }
    >
      <span
        class={cx(styles.name, colourOf(props.piece))}
        data-symbol={props.piece.symbol}
        title={t(I18N_KEYS.EXPLORER_SOURCE_NAME_HINT)}
      >
        {props.piece.text}
      </span>
    </Show>
  );
}

/** What the last scan did to the lines: a band over each new or changed line and a thin line where
 * lines were removed. They lie over the code and take no room (ADR 0275). */
function ChangeBands() {
  return (
    <>
      <For each={[...(sourceChanges()?.lines ?? [])]}>
        {([index, mark]) => (
          <div
            class={cx(styles.band, live[mark])}
            style={{ "--mark-index": index }}
            data-mark={mark}
            aria-hidden="true"
          />
        )}
      </For>
      <For each={sourceChanges()?.removedBefore ?? []}>
        {(index) => (
          <div
            class={styles.removedLine}
            style={{ "--mark-index": index }}
            data-mark={MARK.removed}
            aria-hidden="true"
          />
        )}
      </For>
    </>
  );
}

/** The line numbers and the code side by side. The line numbers are plain text; the code is
 * coloured by its syntax, and the names of symbols are small elements of their own. */
function Code(props: { info: SourceInfo }) {
  const { marked, boxRef, bandRef } = useMark(() => props.info);
  const numbers = createMemo(() =>
    props.info.lines.map((_, index) => props.info.first_line + index).join("\n"),
  );
  const pieces = createMemo(() =>
    segments(props.info.lines, props.info.spans ?? [], props.info.tokens ?? []),
  );
  return (
    <div class={styles.code} ref={boxRef}>
      <Show when={marked() !== null}>
        <div
          ref={bandRef}
          class={styles.mark}
          style={{ "--mark-index": marked() ?? 0 }}
          aria-hidden="true"
        />
      </Show>
      <ChangeBands />
      <pre class={styles.gutter} aria-hidden="true">
        {numbers()}
      </pre>
      <pre class={styles.text} onClick={onNameClick}>
        <code>
          <For each={pieces()}>{(piece) => <Piece piece={piece} />}</For>
        </code>
      </pre>
    </div>
  );
}

function Lines(props: { info: SourceInfo }) {
  return (
    <Switch>
      <Match when={props.info.excluded}>
        <Note text={t(I18N_KEYS.EXPLORER_SOURCE_EXCLUDED)} />
      </Match>
      <Match when={!props.info.available}>
        <Note text={t(I18N_KEYS.EXPLORER_SOURCE_UNAVAILABLE)} />
      </Match>
      <Match when={props.info.lines.length === 0}>
        <Note text={t(I18N_KEYS.EXPLORER_SOURCE_EMPTY)} />
      </Match>
      <Match when={true}>
        <Show when={props.info.stale === true}>
          <Note alert text={t(I18N_KEYS.SOURCE_STALE)} />
        </Show>
        <Code info={props.info} />
        <Show when={props.info.truncated}>
          <Note text={t(I18N_KEYS.EXPLORER_SOURCE_TRUNCATED, { count: props.info.lines.length })} />
        </Show>
        <Show when={props.info.colours_gave_up}>
          <Note text={t(I18N_KEYS.EXPLORER_SOURCE_NO_COLOURS)} />
        </Show>
      </Match>
    </Switch>
  );
}

/** The line above the code: file, position and the button to copy the code. */
function Head(props: { info: SourceInfo }) {
  return (
    <div class={styles.head}>
      <span class={styles.path}>{props.info.path}</span>
      <span>
        {PILL_SEPARATOR}
        {lineRange(props.info.first_line, props.info.last_line)}
      </span>
      <Show when={props.info.truncated}>
        <span class={styles.cut}>
          {PILL_SEPARATOR}
          {t(I18N_KEYS.EXPLORER_SOURCE_CUT, {
            shown: props.info.lines.length,
            total: props.info.last_line - props.info.first_line + 1,
          })}
        </span>
      </Show>
      <Show when={props.info.available && !props.info.excluded && props.info.lines.length > 0}>
        <CopyButton lines={props.info.lines} />
      </Show>
    </div>
  );
}

/** What the right column shows: a hint, a failure, the wait, or the source. */
function Content(props: { shown: boolean }) {
  return (
    <Switch>
      <Match when={!props.shown}>
        <Note text={t(I18N_KEYS.EXPLORER_SOURCE_PICK)} />
      </Match>
      <Match when={sourceError()}>
        {(failure) => (
          <Note
            text={
              failure().code === null
                ? t(I18N_KEYS.EXPLORER_SOURCE_FAILED)
                : errorText(failure().code as ErrorCode)
            }
            code={failure().code}
            alert
          />
        )}
      </Match>
      <Match when={sourceLoading()}>
        <Note text={t(I18N_KEYS.EXPLORER_SOURCE_LOADING)} />
      </Match>
      <Match when={sourceInfo()}>
        {(info) => (
          <>
            <Head info={info()} />
            <Lines info={info()} />
          </>
        )}
      </Match>
    </Switch>
  );
}

/** The right column of the explorer: file, position and code of the selected type or member
 * (blueprint B.2, mock `Explorer.dc.html`). With a member selected it sits under the header in the
 * middle column and takes all the room there (`wide`). `bare` is the source as the first tab of the
 * side panel, which brings its own column. */
export function SourcePane(props: { shown: boolean; wide: boolean; bare?: boolean }) {
  return (
    <section
      class={cx(styles.pane, props.wide && styles.inColumn, props.bare && styles.bare)}
      style={props.wide || props.bare ? undefined : { "flex-basis": `${sourceWidth.size()}px` }}
      aria-label={t(I18N_KEYS.EXPLORER_SOURCE_LABEL)}
    >
      <Content shown={props.shown} />
    </section>
  );
}
