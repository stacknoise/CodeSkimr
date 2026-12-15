// explorer-jump: a file opens its first type in the explorer through openMapFile
import { codeMapHref } from "./address";
import { createMemo, For, type JSX, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel as Frame, SidePanelHead } from "../../shared/layout/SidePanel";
import { Breadcrumb } from "../../shared/ui/Breadcrumb";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { cx } from "../../shared/ui/cx";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { count } from "../projects/format";
import {
  CODE_MAP,
  CODE_MAP_BAND_CLASSES,
  CODE_MAP_BANDS,
  ESCAPE_KEY,
  FOCUSABLE,
  MAP_AREA_LINES,
  MAP_COLOR,
  MAP_ROOT,
  PATH_SEPARATOR,
  ROLE,
} from "./consts";
import { TEXT_SPACE } from "../../shared/ui/consts";
import { baseName } from "./hotGeometry";
import {
  closeMapFolder,
  closeMapRest,
  codeMapFolder,
  codeMapSelected,
  currentMapFile,
  openMapFile,
  openMapFolder,
  openMapRest,
  openedRest,
  selectMapFile,
} from "./codeMap";
import { panelWidth } from "./layout";
import { onSelectKey } from "./selectKey";
import {
  bandOf,
  crumbsOf,
  fitText,
  groupsOf,
  isGroup,
  isRest,
  layoutFolder,
  layoutOverview,
  layoutRest,
  nameFor,
} from "./treemap";
import type { Group, Placed, PlacedGroup, Rect, Rest, Tile } from "./treemap";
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

/** The sentence that names a bundle of small areas, for the tooltip and the reader of the screen. */
function restText(rest: Rest): string {
  return (
    t(I18N_KEYS.STATS_MAP_REST_TEXT, {
      count: rest.count,
      loc: count(rest.loc, currentLanguage()),
      complexity: rest.complexity,
    }) +
    TEXT_SPACE +
    t(I18N_KEYS.STATS_MAP_REST_HINT)
  );
}

/** The sentence that names a folder with its numbers. */
function folderText(group: Group): string {
  return t(I18N_KEYS.STATS_MAP_FOLDER_TEXT, {
    name: group.name,
    loc: count(group.loc, currentLanguage()),
    files: group.files.length,
    complexity: group.complexity,
  });
}

/** The area of a bundle of small areas: hatched, with its number if it fits. A click shows the
 * bundled areas on their own. */
function RestArea(props: { rect: Rect; rest: Rest; limit: number; text: string }) {
  const open = () => openMapRest(props.rest);
  const band = () => bandOf(props.rest.complexity, props.limit);
  const fits = () =>
    props.rect.width >= CODE_MAP.minNameWidth && props.rect.height >= CODE_MAP.minNameHeight;
  return (
    <g
      class={cx(band() >= CODE_MAP_BANDS.length - 1 && styles.dark)}
      role={ROLE.button}
      tabindex={FOCUSABLE}
      aria-label={props.text}
      onClick={open}
      onKeyDown={(event) => onSelectKey(event, open)}
    >
      <title>{props.text}</title>
      <rect
        class={cx(styles.area, styles[CODE_MAP_BAND_CLASSES[band()] ?? CODE_MAP_BAND_CLASSES[0]])}
        x={props.rect.x}
        y={props.rect.y}
        width={props.rect.width}
        height={props.rect.height}
      />
      <rect
        class={styles.hatch}
        x={props.rect.x}
        y={props.rect.y}
        width={props.rect.width}
        height={props.rect.height}
        fill={CODE_MAP.hatchFill}
      />
      <Show when={fits()}>
        <text x={props.rect.x + CODE_MAP.textPadX} y={props.rect.y + CODE_MAP.textBaseline}>
          {t(I18N_KEYS.STATS_MAP_REST_LABEL, { count: props.rest.count })}
        </text>
      </Show>
    </g>
  );
}

function FileArea(props: { placed: Placed<MapFile>; limit: number }) {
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

function Area(props: { placed: Placed<Tile>; limit: number }) {
  return (
    <Show
      when={!isRest(props.placed.item)}
      fallback={
        <RestArea
          rect={props.placed.rect}
          rest={props.placed.item as Rest}
          limit={props.limit}
          text={restText(props.placed.item as Rest)}
        />
      }
    >
      <FileArea placed={props.placed as Placed<MapFile>} limit={props.limit} />
    </Show>
  );
}

/** The heading of a folder frame: a button that opens the folder, or plain text for the files
 * that lie directly in the folder that is shown. */
function GroupHeading(props: { placed: PlacedGroup }) {
  const frame = () => props.placed.frame;
  const group = () => props.placed.group;
  const full = () =>
    t(I18N_KEYS.STATS_MAP_GROUP, {
      name: group().name,
      loc: count(group().loc, currentLanguage()),
    });
  const text = () => fitText([full(), group().name], frame().width, true);
  const open = () => openMapFolder(group().name);
  const own = () => group().name === codeMapFolder();
  return (
    <g
      role={own() ? undefined : ROLE.button}
      tabindex={own() ? undefined : FOCUSABLE}
      aria-label={own() ? undefined : t(I18N_KEYS.STATS_MAP_OPEN_FOLDER, { name: group().name })}
      onClick={() => !own() && open()}
      onKeyDown={(event) => !own() && onSelectKey(event, open)}
    >
      <rect
        class={cx(styles.headHit, !own() && styles.clickable)}
        x={frame().x}
        y={frame().y}
        width={frame().width}
        height={props.placed.head}
      />
      <text
        class={styles.heading}
        x={frame().x + CODE_MAP.textPadX}
        y={frame().y + CODE_MAP.textBaseline}
      >
        {text()}
      </text>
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
      >
        <title>{folderText(props.placed.group)}</title>
      </rect>
      <Show when={props.placed.head > 0}>
        <GroupHeading placed={props.placed} />
      </Show>
      <For each={props.placed.files}>
        {(placed) => <Area placed={placed} limit={props.limit} />}
      </For>
    </g>
  );
}

/** The texts of a folder area of the overview, each with the room it needs: the name may be cut,
 * the numbers are shown whole or not at all. */
function folderLines(group: Group, rect: Rect): string[] {
  if (rect.width < CODE_MAP.minNameWidth) {
    return [];
  }
  const lines = [
    fitText([group.name], rect.width, true),
    fitText(
      [t(I18N_KEYS.STATS_MAP_FOLDER_LINES, { loc: count(group.loc, currentLanguage()) })],
      rect.width,
      false,
    ),
    fitText(
      [t(I18N_KEYS.STATS_MAP_FOLDER_FILES, { files: group.files.length })],
      rect.width,
      false,
    ),
  ];
  return lines.filter(
    (line, index): line is string =>
      line !== null &&
      CODE_MAP.textBaseline + index * CODE_MAP.lineHeight + CODE_MAP.textPadX <= rect.height,
  );
}

/** A folder of the overview: a button that opens the folder. */
function FolderArea(props: { placed: Placed<Group>; limit: number }) {
  const group = () => props.placed.item;
  const rect = () => props.placed.rect;
  const band = () => bandOf(group().complexity, props.limit);
  const open = () => openMapFolder(group().name);
  return (
    <g
      class={cx(band() >= CODE_MAP_BANDS.length - 1 && styles.dark)}
      role={ROLE.button}
      tabindex={FOCUSABLE}
      aria-label={folderText(group())}
      onClick={open}
      onKeyDown={(event) => onSelectKey(event, open)}
    >
      <title>{folderText(group())}</title>
      <rect
        class={cx(styles.area, styles[CODE_MAP_BAND_CLASSES[band()] ?? CODE_MAP_BAND_CLASSES[0]])}
        x={rect().x}
        y={rect().y}
        width={rect().width}
        height={rect().height}
      />
      <For each={folderLines(group(), rect())}>
        {(line, index) => (
          <text
            class={cx(index() === 0 && styles.heading)}
            x={rect().x + CODE_MAP.textPadX}
            y={rect().y + CODE_MAP.textBaseline + index() * CODE_MAP.lineHeight}
          >
            {line}
          </text>
        )}
      </For>
    </g>
  );
}

function Chart(props: { children: JSX.Element }) {
  return (
    <svg
      class={styles.chart}
      viewBox={CODE_MAP.viewBox}
      role={ROLE.group}
      aria-label={t(I18N_KEYS.STATS_MAP_CHART_LABEL)}
    >
      <defs>
        <pattern
          id={CODE_MAP.hatchId}
          width={CODE_MAP.hatchStep}
          height={CODE_MAP.hatchStep}
          patternUnits="userSpaceOnUse"
          patternTransform={CODE_MAP.hatchTurn}
        >
          <line class={styles.hatchLine} x1="0" y1="0" x2="0" y2={CODE_MAP.hatchStep} />
        </pattern>
      </defs>
      {props.children}
    </svg>
  );
}

/** The map of the folders, or of the files inside one folder. */
function FolderView(props: { answer: CodeMapAnswer }) {
  const overview = createMemo(() =>
    layoutOverview(props.answer.files, CODE_MAP.width, CODE_MAP.height),
  );
  const inside = createMemo(() =>
    layoutFolder(props.answer.files, codeMapFolder(), CODE_MAP.width, CODE_MAP.height),
  );
  const limit = () => props.answer.complexity_limit;
  return (
    <Show
      when={codeMapFolder() === MAP_ROOT}
      fallback={
        <For each={inside()}>{(placed) => <GroupFrame placed={placed} limit={limit()} />}</For>
      }
    >
      <For each={overview()}>
        {(placed) => (
          <Show
            when={!isRest(placed.item)}
            fallback={
              <RestArea
                rect={placed.rect}
                rest={placed.item as Rest}
                limit={limit()}
                text={restText(placed.item as Rest)}
              />
            }
          >
            <FolderArea placed={placed as Placed<Group>} limit={limit()} />
          </Show>
        )}
      </For>
    </Show>
  );
}

function Treemap(props: { answer: CodeMapAnswer }) {
  return (
    <Chart>
      <Show
        when={openedRest() === null}
        fallback={<RestView rest={openedRest() as Rest} limit={props.answer.complexity_limit} />}
      >
        <FolderView answer={props.answer} />
      </Show>
    </Chart>
  );
}

/** The areas of a bundle laid out on their own: folders or files, each as it is on the map. */
function RestView(props: { rest: Rest; limit: number }) {
  const placed = createMemo(() => layoutRest(props.rest, CODE_MAP.width, CODE_MAP.height));
  return (
    <For each={placed()}>
      {(entry) => (
        <Show
          when={isGroup(entry.item)}
          fallback={<FileArea placed={entry as Placed<MapFile>} limit={props.limit} />}
        >
          <FolderArea placed={entry as Placed<Group>} limit={props.limit} />
        </Show>
      )}
    </For>
  );
}

/** The way from the root to the shown folder, and a dropdown to jump to any folder of the project. */
function FolderChoice(props: { files: MapFile[] }) {
  const options = createMemo(() => {
    const names = groupsOf(props.files).map((group) => group.name);
    const all =
      names.includes(codeMapFolder()) || codeMapFolder() === MAP_ROOT
        ? names
        : [...names, codeMapFolder()];
    return [
      { id: MAP_ROOT, text: t(I18N_KEYS.STATS_MAP_FOLDER_ALL) },
      ...sortedOptions(
        all.map((name) => ({ id: name, text: name })),
        (option) => option.text,
      ),
    ];
  });
  return (
    <ChoiceSelect
      label={t(I18N_KEYS.STATS_MAP_FOLDER_LABEL)}
      options={options()}
      value={codeMapFolder()}
      onChange={openMapFolder}
      ordered
    />
  );
}

/** The way from the root to the shown folder: every level that the map can show is a step, every
 * step but the last one is a link. Folders that only lead to one subfolder join the next step. */
function Crumbs(props: { files: MapFile[] }) {
  const steps = () => {
    const folders = crumbsOf(props.files, codeMapFolder());
    const way = folders.map((folder, index) => ({
      id: folder,
      text: crumbText(folder, folders[index - 1] ?? MAP_ROOT),
      onSelect: () => openMapFolder(folder),
      href: codeMapHref(folder),
    }));
    const rest = openedRest();
    return rest === null
      ? way
      : [
          ...way,
          {
            id: CODE_MAP.restStepId,
            text: t(I18N_KEYS.STATS_MAP_REST_STEP, { count: rest.count }),
            onSelect: closeMapRest,
          },
        ];
  };
  return <Breadcrumb steps={steps()} label={t(I18N_KEYS.STATS_MAP_CRUMBS)} />;
}

/** The way above the map, and a dropdown to jump to any folder of the project. */
function FolderBar(props: { files: MapFile[] }) {
  return (
    <div class={styles.folderBar}>
      <Crumbs files={props.files} />
      <FolderChoice files={props.files} />
    </div>
  );
}

/** The name of a step: the root has a text of its own, any other folder its path below the step
 * before. */
function crumbText(folder: string, before: string): string {
  if (folder === MAP_ROOT) {
    return t(I18N_KEYS.STATS_MAP_FOLDER_ALL);
  }
  return before === MAP_ROOT ? folder : folder.slice(before.length + PATH_SEPARATOR.length);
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

/** Goes one folder back on Escape. */
function backOnEscape(event: KeyboardEvent): void {
  if (event.key !== ESCAPE_KEY) {
    return;
  }
  if (openedRest() !== null) {
    event.preventDefault();
    closeMapRest();
  } else if (codeMapFolder() !== MAP_ROOT) {
    event.preventDefault();
    closeMapFolder();
  }
}

/** The card with the way above the map, the map and its notes. */
function MapCard(props: { answer: CodeMapAnswer }) {
  return (
    <div class={styles.card} onKeyDown={backOnEscape}>
      <FolderBar files={props.answer.files} />
      <Treemap answer={props.answer} />
      <p class={styles.note}>{t(I18N_KEYS.STATS_MAP_HINT)}</p>
      <Show when={props.answer.others_loc > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.STATS_MAP_OTHERS, {
            count: count(props.answer.others_loc, currentLanguage()),
            total: props.answer.total,
          })}
        </p>
      </Show>
    </div>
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
          <MapCard answer={props.answer} />
          <Panel limit={props.answer.complexity_limit} />
        </div>
      </Show>
    </>
  );
}
