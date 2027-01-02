import { createSignal } from "solid-js";
import { itemKey } from "../change/reviewRows";
import type { ReviewItem } from "../change/reviewTypes";
import { OBJECTION_FIRST } from "./consts";

/** What a person has typed for an objection that is not sent yet. */
export interface ObjectionDraft {
  /** Whether the form is open for the item. */
  open: boolean;
  kind: string;
  reason: string;
}

const EMPTY: ObjectionDraft = { open: false, kind: OBJECTION_FIRST, reason: "" };

const [drafts, setDrafts] = createSignal<Record<string, ObjectionDraft>>({});

/** The draft of an item; an empty one while nothing was typed. The drafts live in the memory of the
 * page only and go when the review is left, so that walking on does not lose a half written reason. */
export function draftOf(item: ReviewItem): ObjectionDraft {
  return drafts()[itemKey(item)] ?? EMPTY;
}

/** Changes a part of the draft of an item. */
export function changeDraft(item: ReviewItem, change: Partial<ObjectionDraft>): void {
  const key = itemKey(item);
  setDrafts((all) => ({ ...all, [key]: { ...(all[key] ?? EMPTY), ...change } }));
}

/** Forgets the draft of an item: it was sent or given up. */
export function dropDraft(item: ReviewItem): void {
  const key = itemKey(item);
  setDrafts((all) => Object.fromEntries(Object.entries(all).filter(([each]) => each !== key)));
}

/** Forgets all drafts. */
export function dropDrafts(): void {
  setDrafts({});
}
