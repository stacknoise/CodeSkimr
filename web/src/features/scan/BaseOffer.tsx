import { createSignal, Match, Switch } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { failed } from "../explorer/failure";
import { cancelScan } from "./cancel";
import {
  COMMAND_SCAN_BASE,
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

const PHASE = { offer: "offer", running: "running", failed: "failed" } as const;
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

/** The offer to scan a base that no scan read, its running state with stop, and the failure. A
 * finished scan hands over to `onScanned`, which opens the comparison. */
export function BaseOffer(props: {
  project: number;
  wanted: Wanted;
  onScanned: () => void;
  onOther: () => void;
}) {
  // The name that was looked up and found missing; the field may change while the notice stays.
  const wanted = { ...props.wanted };
  const [phase, setPhase] = createSignal<Phase>(PHASE.offer);
  const [code, setCode] = createSignal<ErrorCode | null>(null);
  const start = async () => {
    setPhase(PHASE.running);
    try {
      await runCommand(COMMAND_SCAN_BASE, { project: props.project, ...wanted });
      props.onScanned();
    } catch (error) {
      setCode(failed(error).code);
      setPhase(PHASE.failed);
    }
  };
  return (
    <Switch>
      <Match when={phase() === PHASE.running}>
        <Running project={props.project} name={wanted.name} />
      </Match>
      <Match when={phase() === PHASE.failed}>
        <Failure code={code()} onBack={() => setPhase(PHASE.offer)} />
      </Match>
      <Match when={phase() === PHASE.offer}>
        <Offer wanted={wanted} start={() => void start()} onOther={props.onOther} />
      </Match>
    </Switch>
  );
}
