import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { levelLabel } from "./LevelPill";
import { LEVEL_ORDER, LEVEL_UNKNOWN_ORDER } from "./consts";
import { MD_LINE, MD_PARAGRAPH } from "./reviewConsts";
import { isLeft, itemKey, type LevelIndex } from "./reviewRows";
import type { ReviewAnswer, ReviewItem, ReviewLevel } from "./reviewTypes";
import { reasonsText } from "./risk";

/** The place of an item in the list of what is open: by level, the highest first. */
function orderOf(level: ReviewLevel | undefined): number {
  return level === undefined
    ? LEVEL_UNKNOWN_ORDER
    : (LEVEL_ORDER[level.level] ?? LEVEL_UNKNOWN_ORDER);
}

/** The line of one open symbol: its name in a code span, its level and why, if the level is known. */
function openLine(item: ReviewItem, level: ReviewLevel | undefined): string {
  const name = t(I18N_KEYS.CHANGE_REVIEW_MD_NAME, { name: item.name });
  return level === undefined
    ? t(I18N_KEYS.CHANGE_REVIEW_MD_PLAIN, { name })
    : t(I18N_KEYS.CHANGE_REVIEW_MD_LINE, {
        name,
        level: t(levelLabel(level.level)),
        reasons: reasonsText(level),
      });
}

/** A review as Markdown for a pull request or a message to the agent: the name, how far it is and
 * the symbols that are still open, the highest level first, each with the reasons for its level. */
export function reviewMarkdown(review: ReviewAnswer, levels: LevelIndex): string {
  const progress = review.progress;
  const head = t(I18N_KEYS.CHANGE_REVIEW_MD_HEAD, { name: review.name });
  const done = t(I18N_KEYS.CHANGE_REVIEW_MD_PROGRESS, {
    checked: progress.checked,
    total: progress.total,
    later: progress.later,
    again: progress.changed_again,
  });
  const open = review.items
    .filter(isLeft)
    .map((item) => ({ item, level: levels.get(itemKey(item)) }))
    .sort((a, b) => orderOf(a.level) - orderOf(b.level))
    .map(({ item, level }) => openLine(item, level));
  const parts = [head, done];
  if (open.length > 0) {
    parts.push(t(I18N_KEYS.CHANGE_REVIEW_MD_OPEN), open.join(MD_LINE));
  }
  return parts.join(MD_PARAGRAPH) + MD_LINE;
}
