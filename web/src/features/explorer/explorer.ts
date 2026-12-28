import { batch, createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { tooMany } from "../../shared/live/changes";
import { TOO_MANY } from "../../shared/live/consts";
import { createMarks } from "../../shared/live/marks";
import { highlightChanges } from "../../shared/live/preference";
import {
  pendingFocus,
  requestFocus,
  type RowFocus,
  type TypeFocus,
} from "../../shared/navigation/navigation";
import { CHIP, COMMAND, GROUP, NOT_FOUND, READ_PARALLEL, TYPE_KINDS, type ChipId } from "./consts";
import { failed, type Failure } from "./failure";
import { clearSourceChanges } from "./source";
import { renamedKey, renamedMember, renamedTypes } from "./remapIds";
import { keepRemoved, outlineMarks, typeCount, withoutRemoved, withRemoved } from "./liveOutline";
import { expandOutline, type WireOutline } from "./outlineWire";
import { INITIAL_SORT, tableRows, type MemberSort } from "./memberSort";
import {
  groupKey,
  groupOfKind,
  layerKey,
  memberKey,
  revealKeys,
  revealNamespace,
  typeKey,
} from "./tree";
import type { MemberRow, Outline, SymbolInfo } from "./types";

export type { Failure };

const [outline, setOutline] = createSignal<Outline | null>(null);
const [outlineFailure, setOutlineFailure] = createSignal<Failure | null>(null);
const [symbolFailure, setSymbolFailure] = createSignal<Failure | null>(null);
const [loading, setLoading] = createSignal(false);
const [details, setDetails] = createSignal<ReadonlyMap<number, SymbolInfo>>(new Map());
const [expanded, setExpanded] = createSignal<ReadonlySet<string>>(new Set<string>());
const [selectedType, setSelectedType] = createSignal<number | null>(null);
const [selectedMember, setSelectedMember] = createSignal<number | null>(null);
const [fromTable, setFromTable] = createSignal(false);
const [filter, setFilter] = createSignal("");
const [cursor, setCursor] = createSignal<string | null>(null);
const [markedLine, setMarkedLine] = createSignal<{ symbol: number; line: number } | null>(null);
const [sort, setSort] = createSignal<MemberSort | null>(INITIAL_SORT);
const [chip, setChip] = createSignal<ChipId>(CHIP.all);

/** What the last scan did to the types of the tree (ADR 0275). Cleared when the screen closes. */
export const explorerMarks = createMarks();
const [bulk, setBulk] = createSignal(false);
/** Whether the last scan changed so many types that none is marked singly: the screen shows one
 * mark for all of it instead. */
export const explorerBulkChange = bulk;

/** Counts the projects read so far; an answer for an earlier one is dropped. */
let generation = 0;

/** The tree of the project, `null` until it has been read. */
export const treeOutline = outline;
/** The failure of reading the tree. It leaves nothing to show but the message. */
export const outlineError = outlineFailure;
/** The failure of reading one symbol. The tree stays; the details show the message. */
export const symbolError = symbolFailure;
/** Where the explorer is now, as a focus the way back from another screen can lead to: the type
 * with the table of its members, or the member that is shown. `null` without a type. */
export function explorerPlace(): TypeFocus | null {
  const type = selectedType();
  const member = selectedMember();
  if (type === null) {
    return null;
  }
  return { type, member, kind: member === null ? null : (details().get(member)?.kind ?? null) };
}

/** Whether the tree is being read. */
export const outlineLoading = loading;
/** The symbols read so far, by id. */
export const symbolDetails = details;
/** Keys of the opened rows. */
export const expandedRows = expanded;
/** The type that the middle column shows. */
export const currentType = selectedType;
/** The project the selected type was chosen in. */
// Not a signal: read when the map loads, which is after the explorer chose the type.
let selectedIn: number | null = null;
/** The type of the explorer, but only if it was chosen in `project`; the id of a type of another
 * project means nothing here and would end in `MCP-202`. */
export function typeChosenIn(project: number | null): number | null {
  return project !== null && selectedIn === project ? selectedType() : null;
}
/** The member that is highlighted in the tree and in the table. */
export const currentMember = selectedMember;
/** The line that a jump from another screen asked for, with the symbol whose code holds it; the
 * code view scrolls to it and marks it. `null` if the jump had no line. */
export const focusedLine = markedLine;
/** Whether the shown member was picked in the member table, so a way back to the table makes
 * sense; a member reached through the tree or by a key has none. */
export const memberFromTable = fromTable;
/** The row of the tree that the keys act on. */
export const treeCursor = cursor;
export const setTreeCursor = setCursor;
/** How the member table is sorted. It stays when another type is shown. */
export const memberSort = sort;
export const setMemberSort = setSort;
/** Which members the table shows (all, properties, methods, public only). */
export const memberChip = chip;
export const setMemberChip = setChip;
/** What the filter field holds. */
export const treeFilter = filter;
export const setTreeFilter = setFilter;

/** The project whose tree is held, `null` if none was read yet. */
let heldProject: number | null = null;

/** The scroll position of the tree, kept so that it is the same when the screen comes back. */
const [scroll, setScroll] = createSignal(0);
export const treeScroll = scroll;
export const setTreeScroll = setScroll;

/** Forgets the held tree, so the next visit reads it from nothing (the tests start so). */
export function forgetExplorer(): void {
  heldProject = null;
}

/** Shows the tree of `project`. If the screen comes back to the project it showed before, the open
 * rows, the selection, the cursor and the scroll position stay and the tree is only read again
 * quietly, so a scan in between shows up. Another project starts from nothing. */
export async function loadOutline(project: number): Promise<void> {
  if (heldProject === project && outline() !== null) {
    await refreshOutline(project);
    return;
  }
  await readOutline(project);
}

/** Reads one symbol again; `null` if it is gone (a scan removed it) or cannot be read. */
async function rereadSymbol(project: number, id: number): Promise<SymbolInfo | null> {
  try {
    return await runCommand<SymbolInfo>(COMMAND.symbol, { project, symbol: id });
  } catch {
    return null;
  }
}

/** The held symbols after a new read: those read again replace the old ones (a symbol that cannot
 * be read any more is dropped; one that has a new id after a scan is held under it), and a symbol
 * that was read meanwhile, by a navigation from another screen, stays. */
function keepRead(
  now: ReadonlyMap<number, SymbolInfo>,
  known: readonly number[],
  symbols: readonly (SymbolInfo | null)[],
): Map<number, SymbolInfo> {
  const next = new Map<number, SymbolInfo>();
  for (const [id, info] of now) {
    if (!known.includes(id)) {
      next.set(id, info);
    }
  }
  for (const info of symbols) {
    if (info) {
      next.set(info.id, info);
    }
  }
  return next;
}

const [remapped, setRemapped] = createSignal<number | null>(null);
/** The id that the shown symbol got in the scan that just ended, while the screen reads its code
 * quietly; `null` otherwise. The code is not cleared for a symbol that only has a new id. */
export const remappedSymbol = remapped;
/** The screen has read the code of the remapped symbol. */
export function clearRemapped(): void {
  setRemapped(null);
}

/** After a scan an edited file has new symbol ids: what the user holds by id (the selection, the
 * open rows, the cursor) is moved to the new ids of the same qualified names. */
function followRenames(
  renamed: ReadonlyMap<number, number>,
  before: ReadonlyMap<number, SymbolInfo>,
  after: ReadonlyMap<number, SymbolInfo>,
): void {
  if (renamed.size === 0) {
    return;
  }
  const type = selectedType();
  const now = type === null ? undefined : renamed.get(type);
  if (type !== null && now !== undefined) {
    const member = renamedMember(selectedMember(), before.get(type), after.get(now));
    // The id that the code is shown for is named first, so the screen does not clear the code.
    setRemapped(member ?? now);
    batch(() => {
      setSelectedType(now);
      setSelectedMember(member);
    });
  }
  setExpanded((previous) => new Set([...previous].map((key) => renamedKey(key, renamed))));
  setCursor((key) => (key === null ? null : renamedKey(key, renamed)));
}

/** Reads the tree and the symbols read so far again, and keeps what the user did with them. A
 * symbol that cannot be read any more is dropped from the held ones; the tree is still replaced. */
async function refreshOutline(project: number, live = false): Promise<void> {
  const mine = generation;
  try {
    const read = expandOutline(await runCommand<WireOutline>(COMMAND.outline, { project }));
    const held = outline();
    const renamed =
      held === null ? new Map<number, number>() : renamedTypes(withoutRemoved(held), read);
    const known = [...details().keys()];
    const symbols = await Promise.all(
      known.map((id) => rereadSymbol(project, renamed.get(id) ?? id)),
    );
    if (mine === generation) {
      const before = details();
      setOutline(live ? markedOutline(read) : read);
      setDetails((now) => keepRead(now, known, symbols));
      followRenames(renamed, before, details());
    }
  } catch {
    // The old tree is still right for what the user sees; the next scan or visit tries again.
  }
}

/** The tree that a live refresh shows: the marks of what the scan did are kept, the types it
 * removed stay in their place, also when the same scan is read again. A scan that changed too
 * many types marks none singly. */
function markedOutline(read: Outline): Outline {
  const before = outline();
  if (before === null || !highlightChanges()) {
    return read;
  }
  if (before.snapshot === read.snapshot) {
    // The same scan read again (stage 2 ended): its marks stay, and so do its removed types.
    return keepRemoved(before, read);
  }
  const old = withoutRemoved(before);
  const marks = outlineMarks(old, read);
  const many = tooMany(marks, typeCount(old), TOO_MANY);
  setBulk(many);
  explorerMarks.replace(many ? new Map() : marks);
  return many ? read : withRemoved(old, read, marks);
}

/** Reads the tree again because a scan ended while the screen is open, and shows what changed.
 * Selection, open rows and scroll position stay (ADR 0275). */
export function refreshLive(project: number): Promise<void> {
  return heldProject === project ? refreshOutline(project, true) : Promise.resolve();
}

/** The screen is left: no mark is kept for later, and the removed types go (ADR 0275). */
export function endMarks(): void {
  explorerMarks.clear();
  clearSourceChanges();
  setBulk(false);
  const held = outline();
  if (held !== null) {
    setOutline(withoutRemoved(held));
  }
}

/** The member row that is selected in the shown type, `null` if no member is selected (or it is
 * not a member of the shown type). The details then show the member, not the type. */
export function shownMember(): MemberRow | null {
  const type = selectedType();
  const id = selectedMember();
  const info = type === null || id === null ? undefined : details().get(type);
  return info?.members.find((member) => member.id === id) ?? null;
}

/** Whether the shown symbol belongs to a layer of the dependency map. A member belongs to the
 * layer of its type. */
export function shownHasLayer(): boolean {
  const type = selectedType();
  return type !== null && (details().get(type)?.layer ?? null) !== null;
}

/** Reads the tree of `project` and forgets everything that was read for another one. */
async function readOutline(project: number): Promise<void> {
  heldProject = project;
  setScroll(0);
  generation += 1;
  const mine = generation;
  setOutline(null);
  setDetails(new Map());
  setExpanded(new Set<string>());
  setSelectedType(null);
  setSelectedMember(null);
  setChip(CHIP.all);
  setCursor(null);
  setSymbolFailure(null);
  setOutlineFailure(null);
  setLoading(true);
  try {
    const read = expandOutline(await runCommand<WireOutline>(COMMAND.outline, { project }));
    if (mine === generation) {
      setOutline(read);
    }
  } catch (error) {
    if (mine === generation) {
      setOutlineFailure(failed(error));
    }
  } finally {
    if (mine === generation) {
      setLoading(false);
    }
  }
}

/** The reads of symbols that are under way, so a symbol asked for twice is read once. */
const reading = new Map<number, Promise<SymbolInfo | null>>();

/** Reads a symbol unless it is known already or being read. Returns it, or `null` if the read
 * failed or the project changed meanwhile. */
export function loadSymbol(project: number, id: number): Promise<SymbolInfo | null> {
  const known = details().get(id);
  if (known) {
    return Promise.resolve(known);
  }
  const running = reading.get(id);
  if (running) {
    return running;
  }
  const read = readSymbol(project, id).finally(() => reading.delete(id));
  reading.set(id, read);
  return read;
}

async function readSymbol(project: number, id: number): Promise<SymbolInfo | null> {
  const mine = generation;
  try {
    const info = await runCommand<SymbolInfo>(COMMAND.symbol, { project, symbol: id });
    if (mine !== generation) {
      return null;
    }
    setDetails((previous) => new Map(previous).set(id, info));
    if (selectedType() === id) {
      setSymbolFailure(null);
    }
    return info;
  } catch (error) {
    // Only the selected type has a message of its own: a late failure of a symbol that is not
    // selected any more (the user went back to the overview) must not replace what is shown.
    if (mine === generation && selectedType() === id) {
      setSymbolFailure(failed(error));
    }
    return null;
  }
}

/** Reads the symbols that are not known yet, at most `READ_PARALLEL` at a time. */
export async function loadSymbols(project: number, ids: readonly number[]): Promise<void> {
  const queue = [...ids];
  const worker = async () => {
    for (let id = queue.shift(); id !== undefined; id = queue.shift()) {
      await loadSymbol(project, id);
    }
  };
  await Promise.all(Array.from({ length: READ_PARALLEL }, worker));
}

/** Opens a row if it is closed, closes it if it is open. Returns whether it is open now. */
export function toggleRow(key: string): boolean {
  const open = !expanded().has(key);
  setExpanded((previous) => {
    const next = new Set(previous);
    if (open) {
      next.add(key);
    } else {
      next.delete(key);
    }
    return next;
  });
  return open;
}

/** Opens rows. */
export function openRows(keys: readonly string[]): void {
  setExpanded((previous) => new Set([...previous, ...keys]));
}

/** Closes every row. */
export function collapseAll(): void {
  setExpanded(new Set<string>());
}

/** Shows a type in the middle column. The open rows stay as they are: a selection from inside the
 * tree never opens or closes anything (blueprint 15.4). */
export async function selectType(
  project: number,
  id: number,
  member: number | null = null,
  picked = false,
): Promise<void> {
  setSelectedType(id);
  selectedIn = project;
  setSelectedMember(member);
  setFromTable(picked && member !== null);
  setSymbolFailure(null);
  await loadSymbol(project, id);
}

/** Takes the selection away and shows the overview again. Open rows, filter, cursor and scroll
 * position stay as they are. */
export function showOverview(): void {
  setSelectedType(null);
  setSelectedMember(null);
  setFromTable(false);
  setMarkedLine(null);
  setSymbolFailure(null);
}

/** Moves the selection to the previous (`-1`) or next (`1`) member of the shown type, in the order
 * of the member table; with no member selected it starts at the first or the last one. A nested
 * type is not a member of the source and is skipped. Stops at the ends. */
export async function stepMember(project: number, step: number): Promise<void> {
  const type = selectedType();
  const members = (type === null ? undefined : details().get(type))?.members ?? [];
  const own = tableRows(members, chip(), sort()).filter(
    (member) => !TYPE_KINDS.includes(member.kind),
  );
  if (type === null || own.length === 0) {
    return;
  }
  const at = own.findIndex((member) => member.id === selectedMember());
  const start = step > 0 ? NOT_FOUND : own.length;
  const next = Math.min(own.length - 1, Math.max(0, (at === NOT_FOUND ? start : at) + step));
  await selectType(project, type, own[next]?.id ?? null);
}

/** Opens or closes a type row; an opened type is read, so its groups can show. */
export async function toggleType(project: number, id: number): Promise<void> {
  if (toggleRow(typeKey(id))) {
    await loadSymbol(project, id);
  }
}

/** Shows a type that was reached from outside the tree (a link in the member table, the
 * selection reveal): its parent type opens its group of nested types, so the row is visible. */
export async function revealNested(project: number, parent: number, id: number): Promise<void> {
  openRows([typeKey(parent), groupKey(parent, GROUP.nested)]);
  await selectType(project, id);
}

/** Shows a layer or a namespace that a map asked for: opens the rows down to it, opens it, and
 * puts the cursor on its row. */
function applyRowFocus(tree: Outline, target: RowFocus): void {
  if ("layer" in target) {
    if (tree.layers.some((layer) => layer.name === target.layer)) {
      openRows([layerKey(target.layer)]);
      setCursor(layerKey(target.layer));
    }
    return;
  }
  const found = revealNamespace(tree, target.namespace);
  if (found !== null) {
    openRows(found.open);
    setCursor(found.cursor);
  }
}

/** Goes where the pending navigation asks: opens the rows down to the type (and the group of the
 * member), shows the type and puts the cursor on the row. External navigation opens nodes
 * (blueprint 15.4). */
export async function applyFocus(project: number, tree: Outline): Promise<void> {
  const target = pendingFocus();
  if (target === null) {
    return;
  }
  requestFocus(null);
  setMarkedLine(null);
  if (!("type" in target)) {
    applyRowFocus(tree, target);
    return;
  }
  setFilter("");
  const group = target.kind === null ? null : groupOfKind(target.kind);
  const owners = await nestedOwners(project, target.type);
  const way = revealKeys(tree, owners[0] ?? target.type);
  openRows([
    ...way,
    ...owners.flatMap((owner) => [typeKey(owner), groupKey(owner, GROUP.nested)]),
    typeKey(target.type),
    ...(target.member !== null && group !== null ? [groupKey(target.type, group)] : []),
  ]);
  // The row of a module is its namespace row, the last key of the way; a type has its own row.
  const own = owners.length === 0 && way.length > 0 && !way.includes(typeKey(target.type));
  setCursor(
    target.member !== null
      ? memberKey(target.member)
      : own
        ? (way[way.length - 1] ?? typeKey(target.type))
        : typeKey(target.type),
  );
  const shown = target.member ?? target.type;
  setMarkedLine(
    target.line === undefined || target.line === null ? null : { symbol: shown, line: target.line },
  );
  await selectType(project, target.type, target.member);
}

/** The types that hold a nested type, outermost first; none for a type that stands in a
 * namespace. The tree only lists the types of the namespaces, so the way down to a nested type
 * is read from its breadcrumb, and each holder is read so that its rows can show. */
async function nestedOwners(project: number, type: number): Promise<number[]> {
  const info = await loadSymbol(project, type);
  const owners = (info?.breadcrumb ?? [])
    .filter((crumb) => crumb.id !== type && TYPE_KINDS.includes(crumb.kind))
    .map((crumb) => crumb.id);
  await Promise.all(owners.map((owner) => loadSymbol(project, owner)));
  return owners;
}
