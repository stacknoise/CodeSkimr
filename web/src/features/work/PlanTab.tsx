import { createSignal, Match, Show, Switch } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { TextInput } from "../../shared/ui/TextInput";
import { ago } from "../projects/format";
import { PLAN_COMMENT_MAX, PLAN_DECISION, PLAN_STATE_TEXT, PLAN_STATE_TONE, TASK } from "./consts";
import { openWork } from "./page";
import { decidePlan, workPlan, type PlanAnswer } from "./plan";
import styles from "./WorkScreen.module.css";
import own from "./PlanTab.module.css";

/** The line above the plan: its version, its state and when an agent handed it in. */
function Meta(props: { plan: PlanAnswer }) {
  return (
    <p class={own.meta}>
      <Pill>{t(I18N_KEYS.WORK_PLAN_VERSION, { version: props.plan.version })}</Pill>
      <Pill tone={PLAN_STATE_TONE[props.plan.state] as never}>
        {t(PLAN_STATE_TEXT[props.plan.state] ?? I18N_KEYS.WORK_PLAN_STATE_WAITING)}
      </Pill>
      <span>
        {t(I18N_KEYS.WORK_PLAN_WRITTEN, {
          when: ago(props.plan.written, Date.now(), currentLanguage()),
        })}
      </span>
    </p>
  );
}

/** The comment and the two decisions. A decision names the version that is shown. */
function Decision() {
  const [comment, setComment] = createSignal("");
  const decide = (decision: (typeof PLAN_DECISION)[keyof typeof PLAN_DECISION]) =>
    void decidePlan(decision, comment().trim());
  return (
    <div class={own.form}>
      <label class={own.field}>
        {t(I18N_KEYS.WORK_PLAN_COMMENT_LABEL)}
        <TextInput
          value={comment()}
          maxLength={PLAN_COMMENT_MAX}
          placeholder={t(I18N_KEYS.WORK_PLAN_COMMENT_PLACEHOLDER)}
          onInput={(event) => setComment(event.currentTarget.value)}
        />
      </label>
      <PrimaryButton onClick={() => decide(PLAN_DECISION.approved)}>
        {t(I18N_KEYS.WORK_PLAN_APPROVE)}
      </PrimaryButton>
      <Button onClick={() => decide(PLAN_DECISION.changesRequested)}>
        {t(I18N_KEYS.WORK_PLAN_CHANGES)}
      </Button>
    </div>
  );
}

/** The plan as text, its state, the comment of the person and the decision. The text is untrusted:
 * it is set as a text node, which the browser never runs. */
function Plan(props: { plan: PlanAnswer }) {
  return (
    <div class={styles.notice}>
      <p>{t(I18N_KEYS.WORK_PLAN_UNTRUSTED)}</p>
      <Meta plan={props.plan} />
      <p class={own.text}>{props.plan.text}</p>
      <Show when={props.plan.comment}>
        {(comment) => (
          <p>
            <strong>{t(I18N_KEYS.WORK_PLAN_COMMENT_SHOWN)}</strong> {comment()}
          </p>
        )}
      </Show>
      <Show when={workPlan().stale}>
        <p role="status">{t(I18N_KEYS.WORK_PLAN_STALE)}</p>
      </Show>
      <Show when={workPlan().failed}>
        <p role="alert">{t(I18N_KEYS.WORK_PLAN_DECIDE_FAILED)}</p>
      </Show>
      <Decision />
    </div>
  );
}

/** The tab "Plan" of the page of a work: what an agent handed in through MCP, for the person to
 * approve or to send back with a comment (ADR 0317). */
export function PlanTab() {
  const current = () => workPlan().work === openWork();
  return (
    <Switch>
      <Match when={workPlan().status === TASK.failed && current()}>
        <LoadFailure
          failure={{ code: workPlan().code }}
          fallback={I18N_KEYS.WORK_PLAN_LOAD_FAILED}
        />
      </Match>
      <Match when={workPlan().status === TASK.ready && current()}>
        <Show
          when={workPlan().plan}
          fallback={
            <div class={styles.notice} role="status">
              <h2>{t(I18N_KEYS.WORK_PLAN_NONE_TITLE)}</h2>
              <p>{t(I18N_KEYS.WORK_PLAN_NONE)}</p>
            </div>
          }
        >
          {(plan) => <Plan plan={plan()} />}
        </Show>
      </Match>
      <Match when={true}>
        <p class={styles.empty}>{t(I18N_KEYS.WORK_PLAN_LOADING)}</p>
      </Match>
    </Switch>
  );
}
