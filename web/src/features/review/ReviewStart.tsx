import { type JSX, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { Facts, type FactItem } from "../../shared/ui/Facts";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { ReviewCode } from "./ReviewCode";
import {
  FACT_JOINER,
  FOCUS_CHOICES,
  KEY_CHECK_CLEAN,
  PROVIDER_KEY,
  type ReviewFocus,
} from "./consts";
import {
  loadReviewPreview,
  reviewFocus,
  reviewPreview,
  reviewPreviewFailure,
  reviewPreviewing,
  setReviewFocus,
} from "./review";
import type { ReviewPreview } from "./types";
import { reviewUnitBlocked } from "./unit";
import styles from "./Review.module.css";

/** The name of the provider as the user knows it. */
function providerName(provider: string): string {
  const key = PROVIDER_KEY[provider];
  return key === undefined ? provider : t(key);
}

/** The keys check as a pill: green if none was found in the text that is sent. */
function KeyCheck(props: { result: string }) {
  const clean = () => props.result === KEY_CHECK_CLEAN;
  return (
    <Pill tone={clean() ? TONE.good : TONE.warn}>
      {t(clean() ? I18N_KEYS.REVIEW_KEYS_CLEAN : I18N_KEYS.REVIEW_KEYS_FOUND)}
    </Pill>
  );
}

/** The facts of what is sent. The file name is never sent for a single symbol (ADR 0257
 * point 3), so the row says so. */
function factsOf(preview: ReviewPreview): FactItem[] {
  const size = { lines: preview.lines, chars: preview.chars, tokens: preview.tokens_estimate };
  return [
    { label: t(I18N_KEYS.REVIEW_FACT_SYMBOL), value: `${preview.name} (${preview.kind})` },
    { label: t(I18N_KEYS.REVIEW_FACT_SIZE), value: t(I18N_KEYS.REVIEW_FACT_SIZE_VALUE, size) },
    {
      label: t(I18N_KEYS.REVIEW_FACT_PATH),
      value: t(
        preview.unit === true ? I18N_KEYS.REVIEW_UNIT_PATH_VALUE : I18N_KEYS.REVIEW_FACT_PATH_VALUE,
      ),
    },
    {
      label: t(I18N_KEYS.REVIEW_FACT_PROVIDER),
      value: [providerName(preview.provider), preview.model].join(FACT_JOINER),
    },
    { label: t(I18N_KEYS.REVIEW_FACT_KEYS), value: <KeyCheck result={preview.key_check} /> },
  ];
}

/** What is sent and what is not (mock 111 A, left column). */
function Sent(props: { preview: ReviewPreview }) {
  return (
    <>
      <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_SENT_HEADING)}</h4>
      <Facts items={factsOf(props.preview)} />
      <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_NOT_SENT_HEADING)}</h4>
      <p class={styles.dim}>{t(I18N_KEYS.REVIEW_NOT_SENT)}</p>
    </>
  );
}

/** The dropdown of the focus; a new focus changes the instruction, so the preview is read anew. */
function Focus(props: { project: number; symbol: number }) {
  return (
    <ChoiceSelect<ReviewFocus>
      ordered
      label={t(I18N_KEYS.REVIEW_FOCUS)}
      options={FOCUS_CHOICES.map((choice) => ({ id: choice.id, text: t(choice.key) }))}
      value={reviewFocus()}
      onChange={(next) => {
        setReviewFocus(next);
        void loadReviewPreview(props.project, props.symbol);
      }}
    />
  );
}

/** The instruction and the exact code (mock 111 A, right column). */
function Instruction(props: { project: number; symbol: number; preview: ReviewPreview }) {
  return (
    <section class={styles.card}>
      <div class={styles.head}>
        <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_INSTRUCTION_HEADING)}</h4>
        <Focus project={props.project} symbol={props.symbol} />
      </div>
      <p class={styles.instruction}>{props.preview.instruction}</p>
      <Show when={props.preview.unit !== true}>
        <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_CODE_HEADING)}</h4>
        <ReviewCode lines={props.preview.code} />
      </Show>
    </section>
  );
}

/** The button that sends, the way back to a result that is still there and the notes. */
function Send(props: {
  provider: string;
  unit: boolean;
  disabled: boolean;
  hasResult: boolean;
  onStart: () => void;
  onBack: () => void;
}) {
  return (
    <>
      <div class={styles.row}>
        <PrimaryButton disabled={props.disabled} onClick={() => props.onStart()}>
          {t(props.unit ? I18N_KEYS.REVIEW_UNIT_START : I18N_KEYS.REVIEW_START)}
        </PrimaryButton>
        <Show when={props.hasResult}>
          <Button onClick={() => props.onBack()}>{t(I18N_KEYS.REVIEW_BACK)}</Button>
        </Show>
        <span class={styles.dim}>
          {t(I18N_KEYS.REVIEW_START_NOTE, { provider: providerName(props.provider) })}
        </span>
      </div>
      <p class={styles.dim}>{t(I18N_KEYS.REVIEW_START_KEEPS)}</p>
    </>
  );
}

/** The left column: the box of what is sent, the choice of files of a unit and, directly under
 * them, the button that sends with its notes. */
function Left(props: {
  preview: ReviewPreview;
  starting: boolean;
  hasResult: boolean;
  unit?: JSX.Element;
  onStart: () => void;
  onBack: () => void;
}) {
  const isUnit = () => props.preview.unit === true;
  return (
    <div class={styles.column}>
      <section class={styles.card}>
        <Sent preview={props.preview} />
        {props.unit}
      </section>
      <Send
        provider={props.preview.provider}
        unit={isUnit()}
        disabled={props.starting || reviewPreviewing() || (isUnit() && reviewUnitBlocked())}
        hasResult={props.hasResult}
        onStart={props.onStart}
        onBack={props.onBack}
      />
    </div>
  );
}

/** The start page of the tab (mock 111 A): on the left the facts of what is sent with the button
 * that sends directly under them, on the right the instruction and the exact code. Opening the tab
 * sends nothing. `unit` is the choice of files of a module or a namespace; it stands under the
 * facts (ADR 0257 point 3). */
export function ReviewStart(props: {
  project: number;
  symbol: number;
  /** Whether a result is still behind this page ("run again"). */
  hasResult: boolean;
  starting: boolean;
  unit?: JSX.Element;
  onStart: () => void;
  onBack: () => void;
}) {
  return (
    <>
      <LoadFailure failure={reviewPreviewFailure()} fallback={I18N_KEYS.REVIEW_FAILED} />
      <Show when={reviewPreview()?.symbol === props.symbol ? reviewPreview() : null}>
        {(preview) => (
          <div class={styles.grid}>
            <Left
              preview={preview()}
              starting={props.starting}
              hasResult={props.hasResult}
              unit={props.unit}
              onStart={props.onStart}
              onBack={props.onBack}
            />
            <Instruction project={props.project} symbol={props.symbol} preview={preview()} />
          </div>
        )}
      </Show>
    </>
  );
}
