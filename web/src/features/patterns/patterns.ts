import { createMemo, createSignal } from "solid-js";
import { PATTERN_PLACES_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import {
  DEFAULT_LANGUAGE,
  FIRST_LESSON,
  FIRST_STEP,
  NO_LESSON,
  ALL_PATTERNS,
  VIEW,
  type CodeView,
  type LessonLanguage,
} from "./consts";
import type { SortState } from "../../shared/table/sort";
import { LESSONS } from "./lessons.generated";
import { runTryout, startingParts, type TryoutLine } from "./runner";
import type { Lesson } from "./types";

/** The state of the page lives here, so a visit to another screen does not lose the place. Nothing
 * is stored: a reload forgets it. */
const [lessonId, setLessonId] = createSignal<string>(LESSONS[FIRST_LESSON]?.id ?? NO_LESSON);
const [stepIndex, setStepIndex] = createSignal(FIRST_STEP);
const [language, setLanguage] = createSignal<LessonLanguage>(DEFAULT_LANGUAGE);
const [viewChoice, setViewChoice] = createSignal<CodeView | null>(null);
const [partsOn, setPartsOn] = createSignal<Record<string, boolean>>({});
const [result, setResult] = createSignal<TryoutLine[] | null>(null);

/** The sort of the table of the places; the table binds it to the address. */
const [placesSort, setPlacesSort] = createSignal<SortState | null>(null);
const [patternFilter, setPatternFilter] = createSignal<string>(ALL_PATTERNS);
const [pickedGroup, setPickedGroup] = createSignal<number | null>(null);
/** The language the places are cut to; `null` for all. */
const [placesLanguage, setPlacesLanguage] = createSignal<string | null>(null);

export {
  language,
  partsOn,
  patternFilter,
  pickedGroup,
  placesLanguage,
  placesSort,
  result,
  setLanguage,
  setPlacesLanguage,
  setPlacesSort,
  stepIndex,
};

/** Opens the page "Patterns in the project" on the places of one pattern (`ALL_PATTERNS`: all). */
export function showPlacesOf(pattern: string): void {
  filterPlaces(pattern);
  navigate(PATTERN_PLACES_ROUTE.path);
}

/** Narrows the places to one pattern; the picked place is forgotten, because it may be gone. */
export function filterPlaces(pattern: string): void {
  setPatternFilter(pattern);
  setPickedGroup(null);
}

/** Picks the place whose roles the side panel shows; the same place again lets go of it. */
export function pickGroup(group: number): void {
  setPickedGroup((now) => (now === group ? null : group));
}

/** The lesson that is open. */
export const lesson = createMemo<Lesson | undefined>(
  () => LESSONS.find((l) => l.id === lessonId()) ?? LESSONS[FIRST_LESSON],
);

/** The view of the code: the choice of the user, or the one the step is about. */
export function codeView(showBefore: boolean): CodeView {
  return viewChoice() ?? (showBefore ? VIEW.without : VIEW.with);
}

/** Opens a lesson from its first step with the switches it starts with. */
export function openLesson(next: Lesson): void {
  setLessonId(next.id);
  setStepIndex(FIRST_STEP);
  setViewChoice(null);
  setPartsOn(startingParts(next));
  setResult(null);
}

/** Goes to a step; the choice of the view is forgotten, because every step has its own code. */
export function goToStep(index: number, count: number): void {
  setStepIndex(Math.min(Math.max(index, FIRST_STEP), count - 1));
  setViewChoice(null);
}

/** Chooses which code is shown in the step: without or with the pattern. */
export function chooseView(view: CodeView): void {
  setViewChoice(view);
}

/** Switches one part of the example on or off; the result of an earlier run is dropped. */
export function togglePart(id: string): void {
  setPartsOn((now) => ({ ...now, [id]: now[id] !== true }));
  setResult(null);
}

/** Runs the example of the lesson with the parts that are switched on and keeps the log. */
export function run(current: Lesson): void {
  setResult(runTryout(current, partsOn()));
}

/** Puts the switches back to their start and drops the log of a run. */
export function reset(current: Lesson): void {
  setPartsOn(startingParts(current));
  setResult(null);
}

/** The state of a part: before the first visit of the lesson the lesson's own start values. */
export function isOn(current: Lesson, id: string): boolean {
  const known = partsOn()[id];
  return known ?? current.tryout.parts.find((p) => p.id === id)?.on ?? false;
}
