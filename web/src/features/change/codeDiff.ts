import { createResource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND } from "./consts";
import { itemInput, itemKey } from "./reviewRows";
import type { CodeAnswer, ReviewItem } from "./reviewTypes";

/** What is asked: the item of a review whose code is read. */
export interface CodeAsk {
  project: number;
  review: number;
  item: ReviewItem;
}

/** What was read for one item, with the key of the item so that the code of another item is never
 * shown under this one. */
interface Read {
  key: string;
  /** The answer; `null` if the read failed, for example without the right to read source. */
  answer: CodeAnswer | null;
}

const keyOf = (ask: CodeAsk): string => `${ask.review}${itemKey(ask.item)}`;

/** Reads the code of an item before and after, again for another item. `undefined` while it is
 * read, `null` if the read failed. */
export function createCodeDiff(ask: () => CodeAsk) {
  const [read] = createResource(ask, async (asked): Promise<Read> => {
    const key = keyOf(asked);
    try {
      const answer = await runCommand<CodeAnswer>(COMMAND.reviewCodeDiff, {
        project: asked.project,
        review: asked.review,
        ...itemInput(asked.item),
      });
      return { key, answer };
    } catch {
      return { key, answer: null };
    }
  });
  return (): CodeAnswer | null | undefined => {
    const found = read.latest;
    return found !== undefined && found.key === keyOf(ask()) ? found.answer : undefined;
  };
}
