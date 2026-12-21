import { createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Select } from "../../shared/ui/Select";
import { TextInput } from "../../shared/ui/TextInput";
import { compareWithCurrent } from "../change/change";
import { failed } from "../explorer/failure";
import type { ProjectRow } from "../projects/types";
import { busyReason } from "../projects/busy";
import {
  BASE_KIND,
  COMMAND_RESOLVE_BASE,
  SINCE_NAMES_ID,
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

/** "Change since" (mock 126, ADR 0263): the base is named by a tag, a commit or a branch that a
 * scan read; the view Change then compares it with the current snapshot. A state no scan read is
 * not guessed, the failure says to scan it first. */
export function ChangeSince(props: { row: ProjectRow; snapshots: readonly SnapshotEntry[] }) {
  const [kind, setKind] = createSignal<BaseKind>(BASE_KIND.tag);
  const [name, setName] = createSignal("");
  const [failure, setFailure] = createSignal<
    ErrorCode | (typeof SINCE_NOTE)[keyof typeof SINCE_NOTE] | null
  >(null);
  const reason = () =>
    busyReason(props.row.id) ?? (name().trim() === "" ? t(I18N_KEYS.SCAN_SINCE_VALUE) : undefined);
  const show = async () => {
    setFailure(null);
    try {
      const found = await runCommand<BaseAnswer>(COMMAND_RESOLVE_BASE, {
        project: props.row.id,
        kind: kind(),
        name: name().trim(),
      });
      const scan = baseScan(found, props.snapshots);
      if (scan === null) setFailure(SINCE_NOTE.current);
      else if (scan === undefined) setFailure(SINCE_NOTE.other);
      else compareWithCurrent(props.row.id, scan);
    } catch (error) {
      setFailure(failed(error).code ?? SINCE_NOTE.other);
    }
  };
  return (
    <div class={styles.since}>
      <span>{t(I18N_KEYS.SCAN_SINCE_LABEL)}</span>
      <Select
        small
        aria-label={t(I18N_KEYS.SCAN_SINCE_KIND)}
        value={kind()}
        onChange={(event) => setKind(event.currentTarget.value as BaseKind)}
      >
        <For each={Object.values(BASE_KIND)}>
          {(id) => <option value={id}>{t(KIND_TEXTS[id])}</option>}
        </For>
      </Select>
      <TextInput
        aria-label={t(I18N_KEYS.SCAN_SINCE_VALUE)}
        list={SINCE_NAMES_ID}
        value={name()}
        onInput={(event) => setName(event.currentTarget.value)}
      />
      <datalist id={SINCE_NAMES_ID}>
        <For each={knownNames(kind(), props.snapshots)}>{(known) => <option value={known} />}</For>
      </datalist>
      <Button
        small
        disabled={reason() !== undefined}
        title={reason() ?? t(I18N_KEYS.SCAN_SINCE_HINT)}
        onClick={() => void show()}
      >
        {t(I18N_KEYS.SCAN_SINCE_SHOW)}
      </Button>
      <Show when={failure()}>
        {(code) => (
          <NoticeBox
            alert={code() !== SINCE_NOTE.current}
            text={
              code() === SINCE_NOTE.current
                ? t(I18N_KEYS.SCAN_SINCE_CURRENT)
                : code() === SINCE_NOTE.other
                  ? t(I18N_KEYS.SCAN_SINCE_FAILED)
                  : errorText(code() as ErrorCode)
            }
            code={
              code() === SINCE_NOTE.current || code() === SINCE_NOTE.other
                ? null
                : (code() as ErrorCode)
            }
          />
        )}
      </Show>
    </div>
  );
}
