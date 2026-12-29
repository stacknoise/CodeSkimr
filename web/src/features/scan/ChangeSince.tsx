import { createSignal, For, Show, type Accessor, type ComponentProps } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Select } from "../../shared/ui/Select";
import { SuggestInput } from "../../shared/ui/SuggestInput";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { compareWithCurrent } from "../change/change";
import { failed } from "../explorer/failure";
import type { ProjectRow } from "../projects/types";
import { busyReason } from "../projects/busy";
import { BaseOffer } from "./BaseOffer";
import {
  BASE_KIND,
  BASE_NEVER_SCANNED,
  COMMAND_RESOLVE_BASE,
  SINCE_NOTE,
  type BaseKind,
} from "./consts";
import type { BaseAnswer, SnapshotEntry } from "./types";
import styles from "./Lists.module.css";

const KIND_TEXTS: Record<BaseKind, MessageKey> = {
  tag: I18N_KEYS.SCAN_SINCE_KIND_TAG,
  commit: I18N_KEYS.SCAN_SINCE_KIND_COMMIT,
  branch: I18N_KEYS.SCAN_SINCE_KIND_BRANCH,
};

/** The names the stored snapshots already know for a kind, as suggestions. */
export function knownNames(kind: BaseKind, snapshots: readonly SnapshotEntry[]): string[] {
  const names = snapshots
    .map((entry) => entry[kind])
    .filter((name): name is string => typeof name === "string");
  return [...new Set(names)];
}

/** What the answer of a lookup leads to: the scan that wrote the snapshot to compare with the
 * current one, or `null` if the base is the current snapshot itself. */
export function baseScan(
  answer: BaseAnswer,
  snapshots: readonly SnapshotEntry[],
): number | null | undefined {
  if (snapshots[0]?.snapshot === answer.snapshot) return null;
  return snapshots.find((entry) => entry.snapshot === answer.snapshot)?.scan;
}

type Failure = ErrorCode | (typeof SINCE_NOTE)[keyof typeof SINCE_NOTE];

/** The error code of a failure, `null` for the two notes that have none. */
function codeOf(failure: Failure): ErrorCode | null {
  return failure === SINCE_NOTE.current || failure === SINCE_NOTE.other ? null : failure;
}

const NOTE_TEXTS = {
  [SINCE_NOTE.current]: I18N_KEYS.SCAN_SINCE_CURRENT,
  [SINCE_NOTE.other]: I18N_KEYS.SCAN_SINCE_FAILED,
} as const;

/** What a lookup found, as text: a note, or the text of the error code. */
function failureText(failure: Failure): string {
  const code = codeOf(failure);
  return code === null ? t(NOTE_TEXTS[failure as keyof typeof NOTE_TEXTS]) : errorText(code);
}

/** Looks the base up and opens the view Change with it; the failure, if any, is the result. */
async function lookUp(
  row: ProjectRow,
  wanted: { kind: BaseKind; name: string },
  snapshots: readonly SnapshotEntry[],
  fresh = false,
): Promise<Failure | null> {
  try {
    const found = await runCommand<BaseAnswer>(COMMAND_RESOLVE_BASE, {
      project: row.id,
      ...wanted,
    });
    // Right after a base scan the list of snapshots is older than the answer: trust the answer.
    const listed = baseScan(found, snapshots);
    const scan = listed === undefined && fresh ? found.scan : listed;
    if (scan === null) return SINCE_NOTE.current;
    if (scan === undefined) return SINCE_NOTE.other;
    compareWithCurrent(row.id, scan);
    return null;
  } catch (error) {
    return failed(error).code ?? SINCE_NOTE.other;
  }
}

/** The result of a failed lookup as a notice. */
function Result(props: { failure: Failure }) {
  return (
    <NoticeBox
      alert={props.failure !== SINCE_NOTE.current}
      text={failureText(props.failure)}
      code={codeOf(props.failure)}
    />
  );
}

/** The note of a failed lookup; a base that was never scanned comes with the offer to scan it. */
function Outcome(props: { failure: Failure; offer: ComponentProps<typeof BaseOffer> }) {
  return props.failure === BASE_NEVER_SCANNED ? (
    <BaseOffer {...props.offer} />
  ) : (
    <Result failure={props.failure} />
  );
}

/** The dropdown of the kind of the base. */
function KindSelect(props: { kind: Accessor<BaseKind>; onChange: (kind: BaseKind) => void }) {
  return (
    <Select
      small
      aria-label={t(I18N_KEYS.SCAN_SINCE_KIND)}
      value={props.kind()}
      onChange={(event) => props.onChange(event.currentTarget.value as BaseKind)}
    >
      <For each={sortedOptions(Object.values(BASE_KIND), (id) => t(KIND_TEXTS[id]))}>
        {(id) => <option value={id}>{t(KIND_TEXTS[id])}</option>}
      </For>
    </Select>
  );
}

/** The name of the base: free text, the names that stored snapshots know are the suggestions, so
 * that a tag that was never scanned can be named too (ADR 0305). */
function NameInput(props: {
  names: readonly string[];
  name: Accessor<string>;
  onChange: (name: string) => void;
}) {
  return (
    <SuggestInput
      aria-label={t(I18N_KEYS.SCAN_SINCE_VALUE)}
      placeholder={t(I18N_KEYS.SCAN_SINCE_VALUE)}
      value={props.name()}
      suggestions={props.names}
      onInput={(event) => props.onChange(event.currentTarget.value)}
      onPick={props.onChange}
    />
  );
}

/** The state of "Change since": the kind and the name, the failure of the last lookup and the
 * lookup itself; `fresh` trusts the answer over the list, as after a base scan. */
function createSince(props: { row: ProjectRow; snapshots: readonly SnapshotEntry[] }) {
  const [kind, setKind] = createSignal<BaseKind>(BASE_KIND.tag);
  const [name, setName] = createSignal("");
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const [scanning, setScanning] = createSignal(false);
  // A notice belongs to the name that was asked for: another kind or name closes it.
  const changeName = (next: string) => {
    setName(next);
    if (!scanning()) setFailure(null);
  };
  const changeKind = (next: BaseKind) => {
    setKind(next);
    changeName("");
  };
  const wanted = () => ({ kind: kind(), name: name().trim() });
  const show = async (fresh = false, asked = wanted()) => {
    setFailure(null);
    setFailure(await lookUp(props.row, asked, props.snapshots, fresh));
  };
  const reason = () =>
    busyReason(props.row.id) ?? (name().trim() === "" ? t(I18N_KEYS.SCAN_SINCE_VALUE) : undefined);
  return {
    kind,
    changeKind,
    name,
    changeName,
    setScanning,
    failure,
    setFailure,
    wanted,
    show,
    reason,
  };
}

/** "Change since" (mock 126, ADR 0263): the base is named by a tag, a commit or a branch; the view
 * Change then compares it with the current snapshot. A state no scan read is not guessed: the
 * notice offers to scan it first (ADR 0305, mock 164). */
export function ChangeSince(props: { row: ProjectRow; snapshots: readonly SnapshotEntry[] }) {
  const since = createSince(props);
  return (
    <div class={styles.since}>
      <span>{t(I18N_KEYS.SCAN_SINCE_LABEL)}</span>
      <KindSelect kind={since.kind} onChange={since.changeKind} />
      <NameInput
        names={knownNames(since.kind(), props.snapshots)}
        name={since.name}
        onChange={since.changeName}
      />
      <Button
        small
        disabled={since.reason() !== undefined}
        title={since.reason() ?? t(I18N_KEYS.SCAN_SINCE_HINT)}
        onClick={() => void since.show()}
      >
        {t(I18N_KEYS.SCAN_SINCE_SHOW)}
      </Button>
      <Show when={since.failure()}>
        {(found) => (
          <Outcome
            failure={found()}
            offer={{
              project: props.row.id,
              wanted: since.wanted(),
              onScanned: (asked) => void since.show(true, asked),
              onRunning: since.setScanning,
              onOther: () => since.setFailure(null),
            }}
          />
        )}
      </Show>
    </div>
  );
}
