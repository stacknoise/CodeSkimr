import { createSignal, For, Show } from "solid-js";
import { CHIP_SEPARATOR } from "../../app/consts";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { POPUP_TITLE_ID, REVIEW_CHANGED_CODE, HINT_LABELS, SIGN } from "./consts";
import type { Failure } from "../explorer/failure";
import { Button, DangerButton, PrimaryButton } from "../../shared/ui/Button";
import { droppedLines, hintKinds, markedLines } from "./hints";
import { whenLong } from "./format";
import { AuthorMark } from "./Marks";
import { Problem } from "./Problem";
import { ScopeLink } from "./Scope";
import { Frame } from "./Popup";
import { startEditingProposal } from "./state";
import { BodyLimit } from "./Limits";
import { approveReview, rejectReview } from "./store";
import type { MarkedLine, Review } from "./types";
import styles from "./Instructions.module.css";
import popup from "./Popup.module.css";

/** One line of the raw text: its number, the sign of the comparison, the text with invisible
 * characters spelled out, and the marks on it. The text is a text node, never markup. */
function Line(props: { line: MarkedLine }) {
  return (
    <span
      class={cx(props.line.hints.length > 0 && styles.flagged, props.line.added && styles.added)}
    >
      <span class={styles.lineNumber}>{props.line.number}</span>
      <span class={styles.sign}>{props.line.added ? SIGN.added : SIGN.same}</span>
      <span class={styles.lineText}>{props.line.text}</span>
      <Show when={props.line.hints.length > 0}>
        <span class={styles.lineHints}>
          <For each={props.line.hints}>
            {(kind) => <span class={styles.lineHint}>{t(HINT_LABELS[kind])}</span>}
          </For>
        </span>
      </Show>
    </span>
  );
}

/** The raw text of a proposal, and the lines of the approved text that it drops. It is not drawn
 * from Markdown: a person reads exactly what the agents would be handed. */
function RawText(props: { review: Review }) {
  const dropped = () => droppedLines(props.review.text, props.review.approved);
  return (
    // code-plain: the raw text of a proposal with the marks of the checks, no code.
    <pre class={styles.raw} aria-label={t(I18N_KEYS.INSTR_REVIEW_RAW)}>
      <For each={markedLines(props.review.text, props.review.approved)}>
        {(line) => <Line line={line} />}
      </For>
      <For each={dropped()}>
        {(line) => (
          <span class={styles.removed}>
            <span class={styles.lineNumber} />
            <span class={styles.sign}>{SIGN.removed}</span>
            <span>{line}</span>
          </span>
        )}
      </For>
    </pre>
  );
}

/** What is marked, line by line, and what the marks cannot do. */
function HintSummary(props: { review: Review }) {
  const lines = () => markedLines(props.review.text, props.review.approved);
  const kinds = () => hintKinds(props.review.text);
  return (
    <div class={styles.hints} role="note">
      <Show when={kinds().length > 0}>
        <ul>
          <For each={kinds()}>
            {(kind) => (
              <li>
                {t(I18N_KEYS.INSTR_REVIEW_HINT_LINES, {
                  what: t(HINT_LABELS[kind]),
                  lines: lines()
                    .filter((line) => line.hints.includes(kind))
                    .map((line) => line.number)
                    .join(t(I18N_KEYS.INSTR_REVIEW_LIST_SEPARATOR)),
                })}
              </li>
            )}
          </For>
        </ul>
        <p>{t(I18N_KEYS.INSTR_REVIEW_HINT_MARKED_ONLY)}</p>
      </Show>
      <p>{t(I18N_KEYS.INSTR_REVIEW_HINT_LIMITS)}</p>
    </div>
  );
}

/** The text that says who made the proposal, when and why. The reason was written by the agent. */
function Meta(props: { review: Review }) {
  return (
    <p class={styles.meta}>
      <AuthorMark name={props.review.author} agent />
      {CHIP_SEPARATOR}
      {whenLong(props.review.created, currentLanguage())}
      <Show when={props.review.reason}>
        {(reason) => (
          <>
            {CHIP_SEPARATOR}
            {t(I18N_KEYS.INSTR_REVIEW_REASON, { reason: reason() })}
          </>
        )}
      </Show>
    </p>
  );
}

/** Opens the editor on the text of a proposal. */
function editProposal(review: Review, onClose: () => void): void {
  onClose();
  startEditingProposal({ ...review.instruction, title: review.title, text: review.text });
}

/** The three buttons of the decision. Approving needs the confirmation; the reason it is off is
 * the tooltip. */
function DecisionButtons(props: {
  review: Review;
  confirmed: boolean;
  busy: boolean;
  onClose: () => void;
  onDecide: (run: typeof approveReview) => void;
}) {
  return (
    <div class={styles.actions}>
      <PrimaryButton
        disabled={!props.confirmed || props.busy}
        title={props.confirmed ? undefined : t(I18N_KEYS.INSTR_REVIEW_APPROVE_HINT)}
        onClick={() => props.onDecide(approveReview)}
      >
        {t(I18N_KEYS.INSTR_REVIEW_APPROVE)}
      </PrimaryButton>
      <Button disabled={props.busy} onClick={() => editProposal(props.review, props.onClose)}>
        {t(I18N_KEYS.INSTR_REVIEW_EDIT)}
      </Button>
      <DangerButton disabled={props.busy} onClick={() => props.onDecide(rejectReview)}>
        {t(I18N_KEYS.INSTR_REVIEW_REJECT)}
      </DangerButton>
    </div>
  );
}

/** The decision of a review: approve (after the person confirmed they read the whole text), edit
 * and approve, or reject. The decision is bound to the revision the person saw. */
function Decision(props: {
  project: number;
  review: Review;
  onClose: () => void;
  onFailed: (f: Failure | null) => void;
}) {
  const [confirmed, setConfirmed] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const decide = async (run: typeof approveReview) => {
    setBusy(true);
    props.onFailed(await run(props.project, props.review));
    setBusy(false);
  };
  return (
    <div class={styles.decision}>
      <label class={styles.confirm}>
        <input
          type="checkbox"
          checked={confirmed()}
          onChange={(event) => setConfirmed(event.currentTarget.checked)}
        />
        <span>{t(I18N_KEYS.INSTR_REVIEW_CONFIRM)}</span>
      </label>
      <DecisionButtons
        review={props.review}
        confirmed={confirmed()}
        busy={busy()}
        onClose={props.onClose}
        onDecide={(run) => void decide(run)}
      />
    </div>
  );
}

/** The scrolling part of the popup: who, when and why, the raw text with the marks, what the marks
 * cannot do, and what went wrong with the last decision. */
function ReviewBody(props: { review: Review; failure: Failure | null }) {
  return (
    <div class={popup.body}>
      <Meta review={props.review} />
      <Show when={props.review.outdated}>
        <p class={styles.warning} role="status">
          {t(I18N_KEYS.INSTR_REVIEW_OUTDATED_HINT)}
        </p>
      </Show>
      <RawText review={props.review} />
      <p class={styles.note}>
        {t(I18N_KEYS.INSTR_REVIEW_BYTES, { bytes: new Blob([props.review.text]).size })}
        <BodyLimit />
      </p>
      <HintSummary review={props.review} />
      <Show when={props.failure}>
        {(failed) => (
          <>
            <Problem failure={failed()} />
            <Show when={failed().code === REVIEW_CHANGED_CODE}>
              <p class={styles.warning} role="status">
                {t(I18N_KEYS.INSTR_REVIEW_CHANGED)}
              </p>
            </Show>
          </>
        )}
      </Show>
    </div>
  );
}

/** The popup for reviewing one proposal (mock 57 c in the frame of mock 72): who, when and why, the
 * raw text with the marks, what the marks cannot do, and the decision. Esc, the cross and a click
 * on the scrim close it without a decision. */
export function ReviewDetail(props: {
  project: number;
  review: Review;
  failure: Failure | null;
  onFailed: (failure: Failure | null) => void;
  onClose: () => void;
}) {
  return (
    <Frame
      onClose={props.onClose}
      onEscape={props.onClose}
      head={
        <div class={popup.title}>
          <h2 id={POPUP_TITLE_ID}>{props.review.title}</h2>
          <p class={styles.meta}>
            {t(I18N_KEYS.INSTR_APPLIES_TO)} <ScopeLink scope={props.review.instruction.scope} />
          </p>
        </div>
      }
    >
      <ReviewBody review={props.review} failure={props.failure} />
      <div class={popup.foot}>
        <Decision
          project={props.project}
          review={props.review}
          onClose={props.onClose}
          onFailed={props.onFailed}
        />
      </div>
    </Frame>
  );
}
