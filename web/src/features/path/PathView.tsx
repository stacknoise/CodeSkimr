import {
  createEffect,
  createMemo,
  createSignal,
  For,
  Match,
  on,
  onCleanup,
  Show,
  Switch,
} from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { BareButton, Button } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { TONE } from "../../shared/ui/consts";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { Icon } from "../../shared/ui/Icon";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { SHOW } from "../sequence/consts";
import { CallPanel } from "../sequence/CallPanel";
import { place } from "../sequence/layout";
import { SequenceLink } from "../sequence/SequenceLink";
import { SequenceSvg } from "../sequence/SequenceSvg";
import { projectBusy } from "../projects/busy";
import {
  DEPTHS,
  END,
  CALL_ARROW,
  LAYER_ARROW,
  PLACE_JOIN,
  PATH_COUNTS,
  SHOWN,
  CERTAIN,
  KIND_TEXT,
  ICON_PICK,
  NO_ROUTE,
  ICON_SWAP,
  ICON_CLEAR,
  type End,
  type Shown,
} from "./consts";
import { FlowDiagram } from "./FlowDiagram";
import { usePickedStep } from "./picked";
import { asSequence, ownerOf, shortEnd, stepPresumed } from "./model";
import {
  choosePath,
  clearPath,
  pathAnswer,
  pathBusy,
  pathChosen,
  pathCount,
  pathDepth,
  pathFailure,
  pathFrom,
  pathReach,
  pathReachFailed,
  pathReverse,
  loadReach,
  takeReached,
  pathShown,
  pathTests,
  pathTo,
  pickEnd,
  searchPath,
  setPathCount,
  setPathDepth,
  setPathShown,
  setPathTests,
  setEnd,
  swapEnds,
} from "./path";
import type { PlaceOut } from "../sequence/types";
import type { PathAnswer, ReachAnswer, ReachItem, RouteOut, StepOut } from "./types";
import styles from "./Path.module.css";

/** The chip of a step or a path: checked, or presumed with the tooltip that says why. */
function Chip(props: { presumed: boolean }) {
  return (
    <Pill
      tone={props.presumed ? TONE.warn : TONE.good}
      title={t(props.presumed ? I18N_KEYS.CALLPATH_PRESUMED_TIP : I18N_KEYS.CALLPATH_CHECKED_TIP)}
    >
      {t(props.presumed ? I18N_KEYS.SEQUENCE_PRESUMED : I18N_KEYS.SEQUENCE_CHECKED)}
    </Pill>
  );
}

/** One end of the path: its name, and the button that picks another symbol. */
function EndPicker(props: { end: End }) {
  const chosen = () => (props.end === END.from ? pathFrom() : pathTo());
  const chosenText = () => {
    const end = chosen();
    return end === null ? t(I18N_KEYS.CALLPATH_NONE) : shortEnd(end.name);
  };
  const pickText = () =>
    t(props.end === END.from ? I18N_KEYS.CALLPATH_PICK_FROM : I18N_KEYS.CALLPATH_PICK_TO);
  const clearText = () =>
    t(props.end === END.from ? I18N_KEYS.CALLPATH_CLEAR_FROM : I18N_KEYS.CALLPATH_CLEAR_TO);
  return (
    <div class={styles.end}>
      {t(props.end === END.from ? I18N_KEYS.CALLPATH_FROM : I18N_KEYS.CALLPATH_TO)}
      <span class={styles.endName} title={chosen()?.name}>
        {chosenText()}
      </span>
      <Button
        small
        icon
        title={pickText()}
        aria-label={pickText()}
        onClick={() => pickEnd(props.end)}
      >
        <Icon name={ICON_PICK} />
      </Button>
      <Show when={chosen() !== null}>
        <Button
          small
          icon
          title={clearText()}
          aria-label={clearText()}
          onClick={() => setEnd(props.end, null)}
        >
          <Icon name={ICON_CLEAR} />
        </Button>
      </Show>
    </div>
  );
}

/** The limits of the search and the way the result is shown. */
function Choices() {
  return (
    <>
      <ChoiceSelect
        label={t(I18N_KEYS.SEQUENCE_DEPTH)}
        options={DEPTHS.map((depth) => ({ id: String(depth), text: String(depth) }))}
        value={String(pathDepth())}
        onChange={(id) => setPathDepth(Number(id))}
        ordered
      />
      <ChoiceSelect
        label={t(I18N_KEYS.CALLPATH_COUNT)}
        options={PATH_COUNTS.map((count) => ({ id: String(count), text: String(count) }))}
        value={String(pathCount())}
        onChange={(id) => setPathCount(Number(id))}
        ordered
      />
      <ToggleSwitch checked={pathTests()} onChange={setPathTests}>
        {t(I18N_KEYS.CALLPATH_TESTS)}
      </ToggleSwitch>
      <ChoiceSelect
        label={t(I18N_KEYS.CALLPATH_SHOWN)}
        options={[
          { id: SHOWN.flow, text: t(I18N_KEYS.CALLPATH_SHOWN_FLOW) },
          { id: SHOWN.list, text: t(I18N_KEYS.CALLPATH_SHOWN_LIST) },
          { id: SHOWN.sequence, text: t(I18N_KEYS.CALLPATH_SHOWN_SEQUENCE) },
        ]}
        value={pathShown()}
        onChange={(id: Shown) => setPathShown(id)}
        ordered
      />
    </>
  );
}

/** The bar above the result: both ends, the limits and the check with level 2, which is
 * not available yet. */
function Bar() {
  return (
    <div class={styles.toolbar}>
      <EndPicker end={END.from} />
      <Button
        small
        icon
        title={t(I18N_KEYS.CALLPATH_SWAP_TIP)}
        aria-label={t(I18N_KEYS.CALLPATH_SWAP_TIP)}
        onClick={swapEnds}
      >
        <Icon name={ICON_SWAP} />
      </Button>
      <EndPicker end={END.to} />
      <Choices />
      <Button small disabled title={t(I18N_KEYS.CALLPATH_LEVEL2_OFF)}>
        {t(I18N_KEYS.CALLPATH_LEVEL2)}
      </Button>
    </div>
  );
}

/** A symbol of a step: only its name, as the link to the explorer; the whole path is the tooltip. */
function StepName(props: { place: PlaceOut }) {
  return (
    <SequenceLink place={props.place}>
      <span title={props.place.qualified_name}>{shortEnd(props.place.qualified_name)}</span>
    </SequenceLink>
  );
}

/** The row of one step: the call, its place in the file and its chip. */
function StepRow(props: { step: StepOut }) {
  return (
    <tr>
      <td>
        <StepName place={props.step.caller} />
        {CALL_ARROW}
        <StepName place={props.step.callee} />
        <Show when={props.step.alternatives.length > 0}>
          <p class={styles.note}>{t(I18N_KEYS.CALLPATH_ALTERNATIVES)}</p>
          <ul class={styles.alternatives}>
            <For each={props.step.alternatives}>
              {(other) => (
                <li>
                  <StepName place={other} />
                </li>
              )}
            </For>
          </ul>
        </Show>
      </td>
      <td>{t(KIND_TEXT[props.step.kind] ?? I18N_KEYS.CALLPATH_KIND_CALL)}</td>
      <td class={styles.place}>{[props.step.path, props.step.line].join(PLACE_JOIN)}</td>
      <td>
        <Chip presumed={stepPresumed(props.step)} />
      </td>
    </tr>
  );
}

/** The steps of one path as a table. table-plain: the steps are the order of the calls of one path, so there is nothing to sort or to widen. */
function Steps(props: { steps: StepOut[] }) {
  return (
    <table class={styles.steps}>
      <thead>
        <tr>
          <th>{t(I18N_KEYS.CALLPATH_COL_CALL)}</th>
          <th>{t(I18N_KEYS.CALLPATH_COL_KIND)}</th>
          <th>{t(I18N_KEYS.CALLPATH_COL_PLACE)}</th>
          <th>{t(I18N_KEYS.CALLPATH_COL_CHECK)}</th>
        </tr>
      </thead>
      <tbody>
        <For each={props.steps}>{(step) => <StepRow step={step} />}</For>
      </tbody>
    </table>
  );
}

/** The head of a path: its number, length, certainty and the layers it crosses. */
function RouteHead(props: { route: RouteOut; number: number }) {
  return (
    <>
      <strong>{t(I18N_KEYS.CALLPATH_ROUTE, { number: props.number })}</strong>
      <span>{t(I18N_KEYS.CALLPATH_LENGTH, { count: props.route.length })}</span>
      <Chip presumed={props.route.confidence !== CERTAIN} />
      <Show when={props.route.presumed_steps > 0}>
        <span class={styles.layers}>
          {t(I18N_KEYS.CALLPATH_PRESUMED_COUNT, { count: props.route.presumed_steps })}
        </span>
      </Show>
      <Show when={props.route.layers.length > 0}>
        <span class={styles.layers}>{props.route.layers.join(LAYER_ARROW)}</span>
      </Show>
    </>
  );
}

/** The sequence diagram of the chosen path: the layout of the sequence view, with the steps of the
 * path as its calls (ADR 0217). */
function Diagram(props: { route: RouteOut; answer: PathAnswer }) {
  const { picked, setPicked, calls } = usePickedStep(
    () => props.route,
    () => props.answer,
  );
  const placed = createMemo(() => place(asSequence(props.route, props.answer), SHOW.all));
  return (
    <>
      <SequenceSvg state={{ placed: placed(), picked: picked(), onPick: setPicked }} />
      <CallPanel
        call={calls().find((call) => call.number === picked()) ?? null}
        total={calls().length}
      />
    </>
  );
}

/** Opens the steps of a path, or shuts them when they are open. */
function toggleRoute(at: number): void {
  choosePath(pathChosen() === at ? NO_ROUTE : at);
}

/** The paths of the answer: one row each, the chosen one opens its steps or its diagram. */
function Routes(props: { answer: PathAnswer }) {
  return (
    <ul class={styles.routes}>
      <For each={props.answer.routes}>
        {(route, at) => (
          <li>
            <div class={styles.route}>
              <DisclosureButton
                open={pathChosen() === at()}
                title={t(
                  pathChosen() === at()
                    ? I18N_KEYS.CALLPATH_STEPS_HIDE
                    : I18N_KEYS.CALLPATH_STEPS_SHOW,
                )}
                classes={{ button: styles.toggle ?? "", open: styles.open ?? "" }}
                onToggle={() => toggleRoute(at())}
              />
              <BareButton class={styles.routeHead} onClick={() => toggleRoute(at())}>
                <RouteHead route={route} number={at() + 1} />
              </BareButton>
            </div>
            <Show when={pathChosen() === at()}>
              <Switch fallback={<FlowDiagram route={route} answer={props.answer} />}>
                <Match when={pathShown() === SHOWN.list}>
                  <Steps steps={route.steps} />
                </Match>
                <Match when={pathShown() === SHOWN.sequence}>
                  <Diagram route={route} answer={props.answer} />
                </Match>
              </Switch>
            </Show>
          </li>
        )}
      </For>
    </ul>
  );
}

/** The hint that a path exists the other way round, with the button that swaps the ends. */
function Reverse() {
  return (
    <Show when={pathReverse()}>
      <p class={styles.note}>
        <span class={styles.reverse}>{t(I18N_KEYS.CALLPATH_REVERSE)}</span>
        <Button small title={t(I18N_KEYS.CALLPATH_REVERSE_SWAP_TIP)} onClick={swapEnds}>
          {t(I18N_KEYS.CALLPATH_REVERSE_SWAP)}
        </Button>
      </p>
    </Show>
  );
}

/** One symbol of the reach list: a row with the arrow of the scan list; open, it tells what the
 * symbol is and offers the button that takes it as the other end. */
function ReachRow(props: { item: ReachItem; start: boolean }) {
  const [open, setOpen] = createSignal(false);
  const toggle = () => setOpen(!open());
  return (
    <li>
      <div class={styles.route}>
        <DisclosureButton
          open={open()}
          title={t(open() ? I18N_KEYS.CALLPATH_STEPS_HIDE : I18N_KEYS.CALLPATH_STEPS_SHOW)}
          classes={{ button: styles.toggle ?? "", open: styles.open ?? "" }}
          onToggle={toggle}
        />
        <BareButton class={styles.routeHead} onClick={toggle}>
          <span title={props.item.qualified_name}>{shortEnd(props.item.qualified_name)}</span>
          <span class={styles.place}>{ownerOf(props.item.qualified_name)}</span>
          <span>{t(I18N_KEYS.CALLPATH_REACH_STEPS, { count: props.item.distance })}</span>
          <Chip presumed={props.item.confidence !== CERTAIN} />
        </BareButton>
      </div>
      <Show when={open()}>
        <div class={styles.reachOpen}>
          <span class={styles.note}>
            {t(I18N_KEYS.CALLPATH_REACH_DETAIL, {
              kind: props.item.kind,
              path: props.item.path,
            })}
          </span>
          <Button small onClick={() => takeReached(props.item)}>
            {t(props.start ? I18N_KEYS.CALLPATH_REACH_TAKE_TO : I18N_KEYS.CALLPATH_REACH_TAKE_FROM)}
          </Button>
        </div>
      </Show>
    </li>
  );
}

/** The list of the symbols that make a path possible, nearest first; a row folds open and its
 * button takes the symbol as the other end. */
function ReachList(props: { answer: ReachAnswer; start: boolean }) {
  return (
    <>
      <h3 class={styles.note}>
        {t(props.start ? I18N_KEYS.CALLPATH_REACH_FROM_TITLE : I18N_KEYS.CALLPATH_REACH_TO_TITLE)}
      </h3>
      <Show
        when={props.answer.symbols.length > 0}
        fallback={
          <p class={styles.note}>
            {t(props.start ? I18N_KEYS.CALLPATH_REACH_EMPTY : I18N_KEYS.CALLPATH_REACH_EMPTY_TO, {
              depth: props.answer.depth,
            })}
          </p>
        }
      >
        <ul class={styles.routes}>
          <For each={props.answer.symbols}>
            {(item) => <ReachRow item={item} start={props.start} />}
          </For>
        </ul>
      </Show>
      <Show when={props.answer.cut}>
        <p class={styles.note}>{t(I18N_KEYS.CALLPATH_REACH_CUT)}</p>
      </Show>
    </>
  );
}

/** What fits the one end that is set: the symbols it reaches, or that reach it. */
function Reachable(props: { start: boolean }) {
  return (
    <>
      <Show when={pathReachFailed()}>
        <p class={styles.note}>{t(I18N_KEYS.CALLPATH_REACH_FAILED)}</p>
      </Show>
      <Show when={pathReach()}>
        {(answer) => <ReachList answer={answer()} start={props.start} />}
      </Show>
    </>
  );
}

/** What the answer says in words: no path, the depth searched, and a limit that stopped the search. */
function Notes(props: { answer: PathAnswer }) {
  return (
    <>
      <Show
        when={props.answer.routes.length > 0}
        fallback={
          <>
            <p class={styles.note}>
              {t(I18N_KEYS.CALLPATH_NONE_FOUND, { depth: props.answer.depth })}
            </p>
            <Reverse />
          </>
        }
      >
        <p class={styles.note}>
          {t(I18N_KEYS.CALLPATH_COUNT_LINE, {
            count: props.answer.routes.length,
            depth: props.answer.depth,
          })}
        </p>
      </Show>
      <Show when={props.answer.cut}>
        <p class={styles.note}>{t(I18N_KEYS.CALLPATH_CUT)}</p>
      </Show>
    </>
  );
}

/** What is under the bar: the hint while an end is missing, the failure, or the paths. */
function Content() {
  const waiting = () => pathFrom() === null || pathTo() === null;
  return (
    <div class={styles.body}>
      <LoadFailure failure={pathFailure()} fallback={I18N_KEYS.CALLPATH_FAILED} />
      <Show when={waiting()}>
        <p class={styles.note}>{t(I18N_KEYS.CALLPATH_HINT)}</p>
        <Show when={pathFrom() !== null || pathTo() !== null}>
          <Reachable start={pathFrom() !== null} />
        </Show>
      </Show>
      <Show when={!waiting() && pathBusy() && pathAnswer() === null}>
        <p class={styles.note}>{t(I18N_KEYS.CALLPATH_LOADING)}</p>
      </Show>
      <Show when={pathAnswer()}>
        {(answer) => (
          <>
            <Notes answer={answer()} />
            <Routes answer={answer()} />
          </>
        )}
      </Show>
    </div>
  );
}

/** The page "Path" (ADR 0217, mock 88): the shortest call path between two
 * symbols over the references, with the chips "Checked" and "Presumed" on each step. */
export function PathView(props: { project: number }) {
  createEffect(() => {
    // Searches again when an end, a limit or the project changes, and when a scan starts or ends.
    projectBusy(props.project);
    pathDepth();
    pathCount();
    pathTests();
    pathFrom();
    pathTo();
    void searchPath();
    void loadReach();
  });
  onCleanup(clearPath);
  return (
    <div class={styles.pane} aria-label={t(I18N_KEYS.CALLPATH_ARIA)}>
      <Bar />
      <Content />
    </div>
  );
}
