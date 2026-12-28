import { For, Match, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { LINE_END } from "../../shared/code/consts";
import syntax from "../../shared/code/Syntax.module.css";
import { cx } from "../../shared/ui/cx";
import { Button } from "../../shared/ui/Button";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { ExplorerLink } from "../explorer/ExplorerLink";
import { segments, type Segment } from "../explorer/segments";
import type { SourceInfo } from "../explorer/types";
import { BASIS_TEXT, STATUS } from "./consts";
import { Facts } from "./Facts";
import { callerOf, markedLine, symbolOf } from "./frames";
import {
  callerChoice,
  chooseCandidate,
  chosenCandidate,
  showInput,
  traceReport,
  readingSource,
  traceSource,
  traceSourceFailed,
} from "./trace";
import type { TraceFrame, TraceSymbol } from "./types";
import styles from "./TraceScreen.module.css";

/** The lines of the code as rows of coloured pieces, split at the line ends. */
function rowsOf(source: SourceInfo): Segment[][] {
  const rows: Segment[][] = [[]];
  for (const piece of segments(source.lines, source.spans ?? [], source.tokens ?? [])) {
    const parts = piece.text.split(LINE_END);
    parts.forEach((part, at) => {
      if (at > 0) {
        rows.push([]);
      }
      if (part !== "") {
        rows[rows.length - 1]?.push({ ...piece, text: part });
      }
    });
  }
  return rows;
}

/** The code of the symbol with the line of the failure marked. */
function Code(props: { source: SourceInfo; marked: number | null }) {
  const rows = () => rowsOf(props.source);
  return (
    <div class={styles.code}>
      <For each={rows()}>
        {(pieces, at) => {
          const number = () => props.source.first_line + at();
          return (
            <div
              class={cx(styles.line, props.marked === number() && styles.marked)}
              aria-label={props.marked === number() ? t(I18N_KEYS.TRACE_MARKED_LINE) : undefined}
            >
              <span class={styles.lineNumber}>{number()}</span>
              <span>
                <For each={pieces}>
                  {(piece) => (
                    <span class={piece.tokenClass === null ? undefined : syntax[piece.tokenClass]}>
                      {piece.text}
                    </span>
                  )}
                </For>
              </span>
            </div>
          );
        }}
      </For>
    </div>
  );
}

/** The symbols to choose from when the trace named no parameters (mock 156). */
function Candidates(props: { project: number; frame: TraceFrame }) {
  return (
    <>
      <p class={styles.note}>{t(I18N_KEYS.TRACE_CHOOSE_HEAD)}</p>
      <ul class={styles.candidates}>
        <For each={props.frame.candidates}>
          {(candidate) => (
            <li class={cx(styles.candidate, chosenCandidate() === candidate.id && styles.on)}>
              <span class={styles.candidateName}>{candidate.name}</span>
              <Show when={callerChoice() === candidate.id}>
                <span class={styles.note}>
                  {t(I18N_KEYS.TRACE_CALLED_BY, {
                    caller: callerOf(traceReport()?.frames ?? [], props.frame)?.name ?? "",
                  })}
                </span>
              </Show>
              <Button small onClick={() => chooseCandidate(props.project, candidate.id)}>
                {t(I18N_KEYS.TRACE_CHOOSE_PICK)}
              </Button>
            </li>
          )}
        </For>
      </ul>
    </>
  );
}

/** Why the code of the frame is not shown, and what could be done. */
function Notes(props: { frame: TraceFrame }) {
  return (
    <>
      <Show when={props.frame.status === STATUS.notFound}>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_NOT_FOUND_NOTE)}</p>
      </Show>
      <Show when={props.frame.status === STATUS.outside}>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_OUTSIDE_NOTE)}</p>
      </Show>
    </>
  );
}

/** What the frame was found by, and the warnings that go with it. */
function Basis(props: { frame: TraceFrame }) {
  const text = () => (props.frame.basis === null ? undefined : BASIS_TEXT[props.frame.basis]);
  return (
    <>
      <Show when={text()}>{(key) => <p class={styles.note}>{t(key())}</p>}</Show>
      <Show when={props.frame.line !== null && !props.frame.line_in_symbol && props.frame.symbol}>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_LINE_MOVED, { line: props.frame.line ?? "" })}</p>
        <div>
          <Button small onClick={showInput}>
            {t(I18N_KEYS.TRACE_OTHER_VERSION)}
          </Button>
        </div>
      </Show>
      <Show when={props.frame.line === null && props.frame.symbol !== null}>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_LINE_UNKNOWN)}</p>
      </Show>
    </>
  );
}

function Head(props: { project: number; frame: TraceFrame; total: number; symbol: TraceSymbol }) {
  return (
    <div class={styles.detailHead}>
      <div>
        <p class={styles.listHead}>
          {t(I18N_KEYS.TRACE_FRAME_DETAIL, { number: props.frame.index + 1, total: props.total })}
        </p>
        <h2 class={styles.symbolName}>{props.symbol.name}</h2>
      </div>
      <ExplorerLink
        place={{
          id: props.symbol.id,
          qualified_name: props.symbol.name,
          kind: props.symbol.kind,
          layer: null,
          line: markedLine(props.frame) ?? props.symbol.first_line,
        }}
      >
        {t(I18N_KEYS.TRACE_OPEN_EXPLORER)}
      </ExplorerLink>
    </div>
  );
}

/** The code of the shown symbol: the stale note, the code, or why there is none. */
function Source(props: { frame: TraceFrame }) {
  return (
    <Switch>
      <Match when={traceSource()}>
        {(source) => (
          <>
            <Show when={source().stale === true}>
              <NoticeBox text={t(I18N_KEYS.TRACE_SOURCE_STALE)} />
            </Show>
            <Show
              when={source().available}
              fallback={<p class={styles.note}>{t(I18N_KEYS.TRACE_SOURCE_UNAVAILABLE)}</p>}
            >
              <Code source={source()} marked={markedLine(props.frame)} />
            </Show>
          </>
        )}
      </Match>
      <Match when={traceSourceFailed()}>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_SOURCE_UNAVAILABLE)}</p>
      </Match>
      <Match when={readingSource()}>
        <p class={styles.note}>{t(I18N_KEYS.TRACE_SOURCE_LOADING)}</p>
      </Match>
    </Switch>
  );
}

/** The choice of a frame that has several symbols, where there is one. */
function Choice(props: { project: number; frame: TraceFrame }) {
  return (
    <Show when={props.frame.status === STATUS.choice}>
      <Candidates project={props.project} frame={props.frame} />
    </Show>
  );
}

/** The detail of the selected frame: its symbol, the code with the failing line marked, or what to
 * do where the frame is not clear. */
export function FramePanel(props: { project: number; frame: TraceFrame; total: number }) {
  const symbol = () => symbolOf(props.frame, chosenCandidate());
  return (
    <section class={styles.card}>
      <Show
        when={symbol()}
        fallback={
          <>
            <p class={styles.symbolName}>{props.frame.name}</p>
            <Notes frame={props.frame} />
            <Choice project={props.project} frame={props.frame} />
          </>
        }
      >
        {(found) => (
          <>
            <Head
              project={props.project}
              frame={props.frame}
              total={props.total}
              symbol={found()}
            />
            <Choice project={props.project} frame={props.frame} />
            <Basis frame={props.frame} />
            <Source frame={props.frame} />
            <Facts />
          </>
        )}
      </Show>
    </section>
  );
}
