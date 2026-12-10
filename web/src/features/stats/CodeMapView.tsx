// explorer-jump: a file opens its first type in the explorer through openMapFile
import { createMemo, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel as Frame, SidePanelHead } from "../../shared/layout/SidePanel";
import { PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { count } from "../projects/format";
import {
  CODE_MAP,
  CODE_MAP_BAND_CLASSES,
  CODE_MAP_BANDS,
  FOCUSABLE,
  MAP_AREA_LINES,
  MAP_COLOR,
  ROLE,
} from "./consts";
import { TEXT_SPACE } from "../../shared/ui/consts";
import { baseName } from "./hotGeometry";
import { codeMapSelected, currentMapFile, openMapFile, selectMapFile } from "./codeMap";
import { panelWidth } from "./layout";
import { onSelectKey } from "./selectKey";
import { bandOf, layoutMap, nameFor } from "./treemap";
import type { Placed, PlacedGroup } from "./treemap";
import type { CodeMapAnswer, MapFile } from "./types";
import styles from "./CodeMapView.module.css";

/** The sentence that names a file with its numbers, for the tooltip and the reader of the screen. */
function areaText(file: MapFile): string {
  return t(I18N_KEYS.STATS_MAP_AREA, {
    path: file.path,
    loc: file.loc,
    complexity: file.complexity,
  });
}

function Bar() {
  return (
    <div class={styles.bar}>
      <div class={styles.field}>
        <span class={styles.label}>{t(I18N_KEYS.STATS_MAP_AREA_LABEL)}</span>
        <ToggleGroup
          label={t(I18N_KEYS.STATS_MAP_AREA_LABEL)}
          options={[{ id: MAP_AREA_LINES, text: t(I18N_KEYS.STATS_MAP_AREA_LINES) }]}
          value={MAP_AREA_LINES}
          onChange={() => undefined}
        />
      </div>
      <div class={styles.field}>
        <span class={styles.label}>{t(I18N_KEYS.STATS_MAP_COLOR_LABEL)}</span>
        <ToggleGroup
          label={t(I18N_KEYS.STATS_MAP_COLOR_LABEL)}
          options={[
            { id: MAP_COLOR.complexity, text: t(I18N_KEYS.STATS_MAP_COLOR_COMPLEXITY) },
            {
              id: MAP_COLOR.violations,
              text: t(I18N_KEYS.STATS_MAP_COLOR_VIOLATIONS),
              off: t(I18N_KEYS.STATS_MAP_COLOR_OFF),
            },
          ]}
          value={MAP_COLOR.complexity}
          onChange={() => undefined}
        />
      </div>
    </div>
  );
}

/** The six colours of the map with the complexity each one stands for. */
function Legend(props: { limit: number }) {
  const text = (band: number) =>
    band < CODE_MAP_BANDS.length
      ? t(I18N_KEYS.STATS_MAP_BAND, { max: Math.floor((CODE_MAP_BANDS[band] ?? 0) * props.limit) })
      : t(I18N_KEYS.STATS_MAP_BAND_LAST, {
          max: Math.floor((CODE_MAP_BANDS[CODE_MAP_BANDS.length - 1] ?? 0) * props.limit),
        });
  return (
    <div class={styles.legend} aria-label={t(I18N_KEYS.STATS_MAP_LEGEND)}>
      {t(I18N_KEYS.STATS_MAP_LEGEND)}
      <For each={CODE_MAP_BAND_CLASSES}>
        {(name, band) => (
          <svg class={styles.swatch} viewBox="0 0 1 1" role={ROLE.img} aria-label={text(band())}>
            <title>{text(band())}</title>
            <rect class={styles[name]} width="1" height="1" />
          </svg>
        )}
      </For>
    </div>
  );
}

function Area(props: { placed: Placed<MapFile>; limit: number }) {
  const file = () => props.placed.item;
  const rect = () => props.placed.rect;
  const band = () => bandOf(file().complexity, props.limit);
  const name = () => nameFor(file(), rect());
  const select = () => selectMapFile(file().path);
  return (
    <g
      class={cx(band() >= CODE_MAP_BANDS.length - 1 && styles.dark)}
      role={ROLE.button}
      tabindex={FOCUSABLE}
      aria-pressed={file().path === codeMapSelected()}
      aria-label={areaText(file())}
      onClick={select}
      onKeyDown={(event) => onSelectKey(event, select)}
    >
      <title>{areaText(file())}</title>
      <rect
        class={cx(
          styles.area,
          styles[CODE_MAP_BAND_CLASSES[band()] ?? CODE_MAP_BAND_CLASSES[0]],
          file().path === codeMapSelected() && styles.chosen,
        )}
        x={rect().x}
        y={rect().y}
        width={rect().width}
        height={rect().height}
      />
      <Show when={name()}>
        {(text) => (
          <text x={rect().x + CODE_MAP.textPadX} y={rect().y + CODE_MAP.textBaseline}>
            {text()}
          </text>
        )}
      </Show>
    </g>
  );
}

function GroupFrame(props: { placed: PlacedGroup; limit: number }) {
  return (
    <g>
      <rect
        class={styles.frame}
        x={props.placed.frame.x}
        y={props.placed.frame.y}
        width={props.placed.frame.width}
        height={props.placed.frame.height}
      />
      <text
        class={styles.heading}
        x={props.placed.frame.x + CODE_MAP.textPadX}
        y={props.placed.frame.y + CODE_MAP.textBaseline}
      >
        {t(I18N_KEYS.STATS_MAP_GROUP, {
          name: props.placed.group.name,
          loc: count(props.placed.group.loc, currentLanguage()),
        })}
      </text>
      <For each={props.placed.files}>
        {(placed) => <Area placed={placed} limit={props.limit} />}
      </For>
    </g>
  );
}

function Treemap(props: { answer: CodeMapAnswer }) {
  const layout = createMemo(() => layoutMap(props.answer.files, CODE_MAP.width, CODE_MAP.height));
  return (
    <svg
      class={styles.chart}
      viewBox={CODE_MAP.viewBox}
      role={ROLE.group}
      aria-label={t(I18N_KEYS.STATS_MAP_CHART_LABEL)}
    >
      <For each={layout()}>
        {(placed) => <GroupFrame placed={placed} limit={props.answer.complexity_limit} />}
      </For>
    </svg>
  );
}

function Stat(props: { value: string; label: string; over?: boolean }) {
  return (
    <div class={styles.stat}>
      <div class={cx(styles.statNumber, props.over === true && styles.over)}>{props.value}</div>
      <div class={styles.statLabel}>{props.label}</div>
    </div>
  );
}

function Details(props: { file: MapFile; limit: number }) {
  const over = () => props.file.complexity > props.limit;
  return (
    <>
      <SidePanelHead title={baseName(props.file.path)} code />
      <div class={styles.path}>{props.file.path}</div>
      <div class={styles.stats}>
        <Stat
          value={count(props.file.loc, currentLanguage())}
          label={t(I18N_KEYS.STATS_MAP_DETAIL_LINES)}
        />
        <Stat
          value={String(props.file.complexity)}
          label={t(I18N_KEYS.STATS_MAP_DETAIL_COMPLEXITY)}
          over={over()}
        />
        <Stat value={props.file.group} label={t(I18N_KEYS.STATS_MAP_DETAIL_GROUP)} />
      </div>
      <p class={styles.note}>
        {t(I18N_KEYS.STATS_MAP_DETAIL_LIMIT, { limit: props.limit })}
        {TEXT_SPACE}
        <Show when={over()}>{t(I18N_KEYS.STATS_MAP_DETAIL_OVER)}</Show>
      </p>
      <Show
        when={props.file.first_type !== null}
        fallback={<p class={styles.note}>{t(I18N_KEYS.STATS_MAP_NO_TYPE)}</p>}
      >
        <PrimaryButton onClick={() => openMapFile(props.file)}>
          {t(I18N_KEYS.STATS_MAP_OPEN_EXPLORER)}
        </PrimaryButton>
      </Show>
      <p class={styles.note}>{t(I18N_KEYS.STATS_MAP_NOTE)}</p>
    </>
  );
}

function Panel(props: { limit: number }) {
  return (
    <Frame pane={panelWidth} label={t(I18N_KEYS.STATS_MAP_DETAIL_TITLE)} sticky>
      <Show
        when={currentMapFile()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.STATS_MAP_DETAIL_SELECT)}</p>}
      >
        {(file) => <Details file={file()} limit={props.limit} />}
      </Show>
    </Frame>
  );
}

/** The code map of a project (ADR 0195, mock 79): every file is an area, sized by its lines and
 * coloured by its highest complexity, grouped by folder, with the details of the chosen file. */
export function CodeMapView(props: { answer: CodeMapAnswer }) {
  return (
    <>
      <p class={styles.subtitle}>{t(I18N_KEYS.STATS_MAP_SUBTITLE)}</p>
      <div class={styles.bar}>
        <Bar />
        <Legend limit={props.answer.complexity_limit} />
      </div>
      <Show
        when={props.answer.files.length > 0}
        fallback={
          <p class={styles.empty}>
            {t(
              props.answer.snapshot === null ? I18N_KEYS.STATS_NO_SCAN : I18N_KEYS.STATS_MAP_EMPTY,
            )}
          </p>
        }
      >
        <div class={styles.split}>
          <div class={styles.card}>
            <Treemap answer={props.answer} />
            <Show when={props.answer.others_loc > 0}>
              <p class={styles.note}>
                {t(I18N_KEYS.STATS_MAP_OTHERS, {
                  count: count(props.answer.others_loc, currentLanguage()),
                  total: props.answer.total,
                })}
              </p>
            </Show>
          </div>
          <Panel limit={props.answer.complexity_limit} />
        </div>
      </Show>
    </>
  );
}
