import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton, PrimaryButton } from "../../shared/ui/Button";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { RISK_PILL } from "./consts";
import { reviewBusy, reviewLevels, setItemState } from "./review";
import {
  EVENT_KEYDOWN,
  ITEM_STATE,
  KEY_ENTER,
  KEY_NEXT,
  KEY_PREVIOUS,
  TYPING_TAGS,
} from "./reviewConsts";
import { isLeft, itemKey } from "./reviewRows";
import { reasonText } from "./risk";
import type { ReviewAnswer, ReviewItem, ReviewLevel } from "./reviewTypes";
import styles from "./ReviewWork.module.css";

/** The level of an item, once the levels are read. */
function levelOf(item: ReviewItem | undefined): ReviewLevel | undefined {
  return item === undefined ? undefined : reviewLevels().get(itemKey(item));
}

/** The pill of a level, or nothing for an item without one. */
function LevelPill(props: { level: ReviewLevel | undefined }) {
  return (
    <Show when={props.level}>
      {(level) => (
        <Pill tone={RISK_PILL[level().level]?.tone ?? TONE.neutral}>
          {t(RISK_PILL[level().level]?.label ?? I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE)}
        </Pill>
      )}
    </Show>
  );
}

/** Why a symbol is where it is in the queue: every reason, with whether it is hard or soft. */
function Why(props: { level: ReviewLevel | undefined }) {
  const reasons = () => props.level?.reasons ?? [];
  return (
    <>
      <h3>{t(I18N_KEYS.CHANGE_REVIEW_WORK_WHY)}</h3>
      <Show when={reasons().length > 0} fallback={<p>{t(I18N_KEYS.CHANGE_VIEW_RISK_NONE)}</p>}>
        <ul class={styles.reasons}>
          <For each={reasons()}>
            {(reason) => (
              <li class={styles.reason}>
                <Pill tone={reason.hard ? TONE.bad : TONE.warn}>
                  {t(
                    reason.hard
                      ? I18N_KEYS.CHANGE_REVIEW_WORK_HARD
                      : I18N_KEYS.CHANGE_REVIEW_WORK_SOFT,
                  )}
                </Pill>
                <span>{reasonText(reason)}</span>
              </li>
            )}
          </For>
        </ul>
      </Show>
      <Show when={props.level !== undefined && !props.level.usages_read}>
        <p>{t(I18N_KEYS.CHANGE_REVIEW_WORK_UNREAD)}</p>
      </Show>
    </>
  );
}

/** The walk through the queue of what is left: the position, the item at it and the moves. The
 * queue shrinks when an item is checked, so the position then points at the next one. */
function useQueue(review: () => ReviewAnswer) {
  const [position, setPosition] = createSignal(0);
  const queue = createMemo(() => review().items.filter(isLeft));
  const clamped = () => Math.min(position(), Math.max(queue().length - 1, 0));
  return {
    queue,
    clamped,
    current: () => queue()[clamped()],
    go: (index: number) => setPosition(Math.max(index, 0)),
  };
}

/** Whether a key press belongs to a field or a choice and not to the working mode. */
function isTyping(event: KeyboardEvent): boolean {
  const target = event.target;
  return target instanceof HTMLElement && TYPING_TAGS.includes(target.tagName);
}

/** Calls the moves of the working mode for Enter, J and K while the mode is shown. */
function onKeys(moves: { check: () => void; next: () => void; back: () => void }): void {
  createEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (isTyping(event) || reviewBusy()) {
        return;
      }
      if (event.key === KEY_ENTER) {
        event.preventDefault();
        moves.check();
      } else if (event.key === KEY_NEXT) {
        moves.next();
      } else if (event.key === KEY_PREVIOUS) {
        moves.back();
      }
    };
    window.addEventListener(EVENT_KEYDOWN, onKey);
    onCleanup(() => window.removeEventListener(EVENT_KEYDOWN, onKey));
  });
}

type Walk = ReturnType<typeof useQueue>;

/** The queue of what is left: a click puts the position on an entry. */
function Queue(props: { walk: Walk }) {
  return (
    <nav class={styles.queue} aria-label={t(I18N_KEYS.CHANGE_REVIEW_WORK_QUEUE)}>
      <For each={props.walk.queue()}>
        {(each, index) => (
          <BareButton
            class={index() === props.walk.clamped() ? styles.current : styles.entry}
            aria-current={index() === props.walk.clamped()}
            onClick={() => props.walk.go(index())}
          >
            <span class={styles.symbol}>{each.name}</span>
            <LevelPill level={levelOf(each)} />
          </BareButton>
        )}
      </For>
    </nav>
  );
}

/** The symbol at the position with the reasons for its place, and what can be done with it. */
function Detail(props: { item: ReviewItem; walk: Walk; onCheck: () => void; onLater: () => void }) {
  return (
    <section class={styles.detail}>
      <div class={styles.head}>
        <LevelPill level={levelOf(props.item)} />
        <span>
          {t(I18N_KEYS.CHANGE_REVIEW_WORK_POSITION, {
            position: props.walk.clamped() + 1,
            total: props.walk.queue().length,
          })}
        </span>
      </div>
      <span class={styles.symbol}>{props.item.name}</span>
      <Why level={levelOf(props.item)} />
      <div class={styles.actions}>
        <PrimaryButton disabled={reviewBusy()} onClick={props.onCheck}>
          {t(I18N_KEYS.CHANGE_REVIEW_WORK_NEXT)}
        </PrimaryButton>
        <BareButton disabled={reviewBusy()} onClick={props.onLater}>
          {t(I18N_KEYS.CHANGE_REVIEW_LATER)}
        </BareButton>
        <span class={styles.keys}>{t(I18N_KEYS.CHANGE_REVIEW_WORK_KEYS)}</span>
      </div>
    </section>
  );
}

/** The working mode (ADR 0291, mock 147 b): the queue of what is left on the one side, one symbol
 * with the reasons for its place on the other. Enter checks it and goes on, J and K walk. */
export function ReviewWork(props: { project: number; review: ReviewAnswer }) {
  const walk = useQueue(() => props.review);
  const act = (item: ReviewItem, state: string) =>
    setItemState(props.project, props.review, item, state);
  const check = () => {
    const item = walk.current();
    if (item !== undefined) {
      void act(item, ITEM_STATE.checked);
    }
  };
  const later = async (item: ReviewItem) => {
    await act(item, ITEM_STATE.later);
    walk.go(walk.clamped() + 1);
  };
  onKeys({
    check,
    next: () => walk.go(walk.clamped() + 1),
    back: () => walk.go(walk.clamped() - 1),
  });
  return (
    <Show when={walk.current()} fallback={<p>{t(I18N_KEYS.CHANGE_REVIEW_WORK_DONE)}</p>}>
      {(item) => (
        <div class={styles.work}>
          <Queue walk={walk} />
          <Detail item={item()} walk={walk} onCheck={check} onLater={() => void later(item())} />
        </div>
      )}
    </Show>
  );
}
