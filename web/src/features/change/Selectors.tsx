import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { changePicked, changeReading, changeScans, loadChange, pickScans } from "./change";
import { BASE_FIELD_ID, NOT_FOUND, SCAN_ARROW, TARGET_FIELD_ID } from "./consts";
import { grouped } from "./releaseChoice";
import { optionText } from "./scans";
import parts from "./Parts.module.css";
import styles from "./Selectors.module.css";
import { severalTargets, Timeline } from "./Timeline";

/** The options for the scans at `indexes` into the list of the scans; a release shows its name. */
function ScanOptions(props: { indexes: readonly number[]; value: number | null }) {
  return (
    <For each={props.indexes}>
      {(index) => {
        const scan = () => changeScans()?.snapshots[index];
        return (
          <Show when={scan()}>
            {(entry) => (
              <option value={entry().scan} selected={entry().scan === props.value}>
                {optionText(entry(), index === 0)}
              </option>
            )}
          </Show>
        );
      }}
    </For>
  );
}

/** The choice of one scan: a label and a list of the scans that can be that end of the comparison. */
function ScanField(props: {
  id: string;
  label: string;
  value: number | null;
  /** Indexes into the list of the scans, newest first, that the field offers. */
  indexes: readonly number[];
  onPick: (scan: number) => void;
}) {
  return (
    <div class={styles.field}>
      <label class={parts.figureLabel} for={props.id}>
        {props.label}
      </label>
      {/* dropdown-order: the scans stay in time order, newest first; releases come first */}
      <Select
        id={props.id}
        disabled={changeReading()}
        onChange={(event) => props.onPick(Number(event.currentTarget.value))}
      >
        <Show
          when={grouped(props.indexes).releases.length > 0}
          fallback={<ScanOptions indexes={props.indexes} value={props.value} />}
        >
          <optgroup label={t(I18N_KEYS.CHANGE_VIEW_GROUP_RELEASES)}>
            <ScanOptions indexes={grouped(props.indexes).releases} value={props.value} />
          </optgroup>
          <optgroup label={t(I18N_KEYS.CHANGE_VIEW_GROUP_SNAPSHOTS)}>
            <ScanOptions indexes={grouped(props.indexes).snapshots} value={props.value} />
          </optgroup>
        </Show>
      </Select>
    </div>
  );
}

/** The indexes of the scans that can be the base (older than the target) and the target (newer
 * than the base). If the pair is one snapshot at both ends (the registry's default compares the
 * two newest scans, which can be one snapshot), that snapshot is offered at both ends too, so the
 * selectors name what is compared. */
function offers(): { base: number[]; target: number[] } {
  const scans = changeScans()?.snapshots ?? [];
  const at = (id: number | null, fallback: number) => {
    const found = scans.findIndex((entry) => entry.scan === id);
    return found === NOT_FOUND ? fallback : found;
  };
  const target = at(changePicked().target, 0);
  const base = at(changePicked().base, scans.length - 1);
  const all = scans.map((_, index) => index);
  return {
    base: all.filter((index) => index > target || (index === target && target === base)),
    target: all.filter((index) => index < base || (index === base && target === base)),
  };
}

/** The head of the view: the two selectors of the scans and the button that compares them (mock 29);
 * with several target snapshots the timeline of all chosen ones instead (mock 145 c, ADR 0278). */
export function Selectors(props: { project: number }) {
  return (
    <Show when={!severalTargets()} fallback={<Timeline />}>
      <div class={styles.selectors}>
        <ScanField
          id={BASE_FIELD_ID}
          label={t(I18N_KEYS.CHANGE_VIEW_BASE)}
          value={changePicked().base}
          indexes={offers().base}
          onPick={(base) => pickScans({ base, target: changePicked().target })}
        />
        <span class={styles.arrow} aria-hidden={true}>
          {SCAN_ARROW}
        </span>
        <ScanField
          id={TARGET_FIELD_ID}
          label={t(I18N_KEYS.CHANGE_VIEW_TARGET)}
          value={changePicked().target}
          indexes={offers().target}
          onPick={(target) => pickScans({ base: changePicked().base, target })}
        />
        <BareButton
          class={styles.run}
          disabled={changeReading()}
          onClick={() => void loadChange(props.project, changePicked())}
        >
          {t(I18N_KEYS.CHANGE_VIEW_RUN)}
        </BareButton>
      </div>
    </Show>
  );
}
