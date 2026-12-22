import { createEffect, createSignal, For, Show, type Accessor } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Select } from "../../shared/ui/Select";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { compareWithCurrent } from "../change/change";
import { failed } from "../explorer/failure";
import type { ProjectRow } from "../projects/types";
import { busyReason } from "../projects/busy";
import { BASE_KIND, COMMAND_RESOLVE_BASE, SINCE_NOTE, type BaseKind } from "./consts";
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
): Promise<Failure | null> {
  try {
    const found = await runCommand<BaseAnswer>(COMMAND_RESOLVE_BASE, {
      project: row.id,
      ...wanted,
    });
    const scan = baseScan(found, snapshots);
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

/** The dropdown of the known names of the kind, all of them whatever is chosen; no free text. */
function NameSelect(props: {
  names: readonly string[];
  name: Accessor<string>;
  onChange: (name: string) => void;
}) {
  return (
    <Select
      small
      aria-label={t(I18N_KEYS.SCAN_SINCE_VALUE)}
      value={props.name()}
      onChange={(event) => props.onChange(event.currentTarget.value)}
    >
      <option value="">{t(I18N_KEYS.SCAN_SINCE_VALUE)}</option>
      <For each={sortedOptions(props.names, (known) => known)}>
        {(known) => <option value={known}>{known}</option>}
      </For>
    </Select>
  );
}

/** "Change since" (mock 126, ADR 0263): the base is named by a tag, a commit or a branch that a
 * scan read; the view Change then compares it with the current snapshot. A state no scan read is
 * not guessed, the failure says to scan it first. */
export function ChangeSince(props: { row: ProjectRow; snapshots: readonly SnapshotEntry[] }) {
  const [kind, setKind] = createSignal<BaseKind>(BASE_KIND.tag);
  const [name, setName] = createSignal("");
  const [failure, setFailure] = createSignal<Failure | null>(null);
  // A name that the snapshots no longer know (they changed under the dropdown) is dropped.
  createEffect(() => {
    if (name() !== "" && !knownNames(kind(), props.snapshots).includes(name())) setName("");
  });
  const reason = () =>
    busyReason(props.row.id) ?? (name().trim() === "" ? t(I18N_KEYS.SCAN_SINCE_VALUE) : undefined);
  const show = async () => {
    setFailure(null);
    setFailure(await lookUp(props.row, { kind: kind(), name: name().trim() }, props.snapshots));
  };
  return (
    <div class={styles.since}>
      <span>{t(I18N_KEYS.SCAN_SINCE_LABEL)}</span>
      <KindSelect
        kind={kind}
        onChange={(next) => {
          setKind(next);
          setName("");
        }}
      />
      <NameSelect names={knownNames(kind(), props.snapshots)} name={name} onChange={setName} />
      <Button
        small
        disabled={reason() !== undefined}
        title={reason() ?? t(I18N_KEYS.SCAN_SINCE_HINT)}
        onClick={() => void show()}
      >
        {t(I18N_KEYS.SCAN_SINCE_SHOW)}
      </Button>
      <Show when={failure()}>{(found) => <Result failure={found()} />}</Show>
    </div>
  );
}
