import { createSignal, Match, Show, Switch } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { BaseAnswer } from "./types";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { failed } from "../explorer/failure";
import { cancelScan } from "./cancel";
import {
  BASE_KIND,
  COMMAND_DELETE_BASE,
  COMMAND_RESOLVE_BASE,
  COMMAND_SCAN_BASE,
  SHORT_COMMIT_LENGTH,
  PERCENT_SIGN,
  PROGRESS_MAX,
  PROGRESS_MIN,
  type BaseKind,
} from "./consts";
import { scanRuns } from "./events";
import { latestRun, percent } from "./run";
import progress from "./Progress.module.css";

/** What the user asked for: the kind and the name of the base. */
export interface Wanted {
  kind: BaseKind;
  name: string;
}

const PHASE = { offer: "offer", running: "running", failed: "failed", done: "done" } as const;
type Phase = (typeof PHASE)[keyof typeof PHASE];

/** The bar of the running base scan, fed by the stream of the scan (mock 164 b). */
function RunningBar(props: { project: number }) {
  const value = () => {
    const run = latestRun(scanRuns(), props.project);
    return run === undefined ? PROGRESS_MIN : percent(run);
  };
  return (
    <div
      class={progress.track}
      role="progressbar"
      aria-label={t(I18N_KEYS.SCAN_BASE_PROGRESS)}
      aria-valuemin={PROGRESS_MIN}
      aria-valuemax={PROGRESS_MAX}
      aria-valuenow={value()}
    >
      <div class={progress.fill} style={{ width: value() + PERCENT_SIGN }} />
    </div>
  );
}

/** The notice of a base that was never scanned (mock 164 a): what the scan does and its two
 * buttons. The call that scans is run by the parent through `start`. */
function Offer(props: { wanted: Wanted; start: () => void; onOther: () => void }) {
  return (
    <NoticeBox
      title={t(I18N_KEYS.SCAN_BASE_MISSING, { name: props.wanted.name })}
      text={t(I18N_KEYS.SCAN_BASE_OFFER)}
    >
      <Show when={props.wanted.kind === BASE_KIND.commit}>
        <p>{t(I18N_KEYS.SCAN_BASE_COMMIT_NOTE)}</p>
      </Show>
      <h3>{t(I18N_KEYS.SCAN_BASE_STORAGE_TITLE)}</h3>
      <p>{t(I18N_KEYS.SCAN_BASE_STORAGE)}</p>
      <PrimaryButton
        small
        title={t(I18N_KEYS.SCAN_BASE_SCAN_HINT, { name: props.wanted.name })}
        onClick={props.start}
      >
        {t(I18N_KEYS.SCAN_BASE_SCAN)}
      </PrimaryButton>
      <Button small onClick={props.onOther}>
        {t(I18N_KEYS.SCAN_BASE_OTHER)}
      </Button>
    </NoticeBox>
  );
}

/** The running state (mock 164 b): the bar and the button that stops the scan. */
function Running(props: { project: number; name: string }) {
  return (
    <NoticeBox text={t(I18N_KEYS.SCAN_BASE_RUNNING, { name: props.name })}>
      <RunningBar project={props.project} />
      <Button small onClick={() => void cancelScan(props.project)}>
        {t(I18N_KEYS.SCAN_BASE_STOP)}
      </Button>
    </NoticeBox>
  );
}

/** The failure of the base scan, with its code and the way back to the offer. */
function Failure(props: { code: ErrorCode | null; onBack: () => void }) {
  return (
    <NoticeBox alert text={t(I18N_KEYS.SCAN_BASE_FAILED)} code={props.code}>
      <Button small onClick={props.onBack}>
        {t(I18N_KEYS.SCAN_BASE_OTHER)}
      </Button>
    </NoticeBox>
  );
}

/** The finished state (mock 164 c): what was read, and the buttons that open the comparison and
 * delete the base scans. */
function Done(props: {
  name: string;
  commit: string | null;
  onShow: () => void;
  onDeleted: () => void;
  project: number;
}) {
  const [refused, setRefused] = createSignal<ErrorCode | null | undefined>(undefined);
  const remove = async () => {
    try {
      await runCommand(COMMAND_DELETE_BASE, { project: props.project });
      props.onDeleted();
    } catch (error) {
      setRefused(failed(error).code);
    }
  };
  return (
    <NoticeBox text={t(I18N_KEYS.SCAN_BASE_DONE, { name: props.name })}>
      <Show when={props.commit}>
        {(commit) => (
          <p>
            {t(I18N_KEYS.SCAN_BASE_DONE_COMMIT, { commit: commit().slice(0, SHORT_COMMIT_LENGTH) })}
          </p>
        )}
      </Show>
      <p>{t(I18N_KEYS.SCAN_BASE_DONE_NOTE)}</p>
      <PrimaryButton small onClick={props.onShow}>
        {t(I18N_KEYS.SCAN_SINCE_SHOW)}
      </PrimaryButton>
      <Button small onClick={() => void remove()}>
        {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_BASE)}
      </Button>
      <Show when={refused() !== undefined}>
        <NoticeBox alert text={t(I18N_KEYS.SCAN_BASE_DELETE_FAILED)} code={refused() ?? null} />
      </Show>
    </NoticeBox>
  );
}

/** The state of the scan of one base: the phase, the commit that was read, the failure code and
 * the call that scans and then looks the base up. */
function createBaseScan(project: number, wanted: Wanted, onRunning: (running: boolean) => void) {
  const [phase, setPhase] = createSignal<Phase>(PHASE.offer);
  const [commit, setCommit] = createSignal<string | null>(null);
  const [code, setCode] = createSignal<ErrorCode | null>(null);
  const start = async () => {
    setPhase(PHASE.running);
    onRunning(true);
    try {
      await runCommand(COMMAND_SCAN_BASE, { project, ...wanted });
      setCommit(
        (await runCommand<BaseAnswer>(COMMAND_RESOLVE_BASE, { project, ...wanted })).commit,
      );
      setPhase(PHASE.done);
    } catch (error) {
      setCode(failed(error).code);
      setPhase(PHASE.failed);
    }
    onRunning(false);
  };
  return { phase, setPhase, commit, code, start };
}

/** The offer to scan a base that no scan read, its running state with stop, and the failure. A
 * finished scan hands over to `onScanned`, which opens the comparison. */
export function BaseOffer(props: {
  project: number;
  wanted: Wanted;
  onScanned: (wanted: Wanted) => void;
  onOther: () => void;
  /** Tells the parent whether the scan runs, so that it keeps the notice open meanwhile. */
  onRunning: (running: boolean) => void;
}) {
  // The name that was looked up and found missing; the field may change while the notice stays.
  const wanted = { ...props.wanted };
  const scan = createBaseScan(props.project, wanted, props.onRunning);
  const { phase, setPhase, commit, code, start } = scan;
  return (
    <Switch>
      <Match when={phase() === PHASE.running}>
        <Running project={props.project} name={wanted.name} />
      </Match>
      <Match when={phase() === PHASE.failed}>
        <Failure code={code()} onBack={() => setPhase(PHASE.offer)} />
      </Match>
      <Match when={phase() === PHASE.done}>
        <Done
          project={props.project}
          name={wanted.name}
          commit={commit()}
          onShow={() => props.onScanned(wanted)}
          onDeleted={() => setPhase(PHASE.offer)}
        />
      </Match>
      <Match when={phase() === PHASE.offer}>
        <Offer wanted={wanted} start={() => void start()} onOther={props.onOther} />
      </Match>
    </Switch>
  );
}
