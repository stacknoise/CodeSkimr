/** Everything the guide page says and shows as data: the texts of the sections, the sample rows and
 * the values of the examples. The components of the page hold no literals (CHK-101). */

/** One section of the guide: what an agent needs to find and use the component. */
export interface SectionInfo {
  id: string;
  title: string;
  component: string;
  importPath: string;
  rule: string;
  usage: string;
  spec: ReadonlyArray<readonly [string, string]>;
  dos: readonly string[];
  donts: readonly string[];
}

export const THEME_ATTRIBUTE = "data-theme";
export const THEME_START = "petrol";
export const THEMES: ReadonlyArray<readonly [string, string]> = [
  ["hell", "Hell"],
  ["petrol", "Petrol"],
  ["dunkel", "Dunkel"],
];
export const PAGE_TITLE = "CodeSkimr UI style guide";
export const PAGE_LEAD =
  "Every example is the real component of web/src/shared, drawn with the real style files, so a change to a component shows here at once. Rules: docs/design.md (ADR 0169, binding). Agents: read the component named in each section (data-component, data-import) and copy its usage.";
export const THEME_LABEL = "Theme";
export const COMPONENT_LABEL = "Component: ";
export const IN_LABEL = " in web/src/";
export const RULE_LABEL = " (design.md section ";
export const RULE_END = ")";
export const NO_REASON = "The reason why it cannot be used now";

export const COLORS_TITLE = "Colors";
export const COLORS_NOTE =
  "Values are read from the shown theme; the source is design/tokens.toml. Use the role, not the look.";
export const COLORS_RULE = "8";
export const TOKEN_HEADS = ["Swatch", "Token", "Use", "Value now"] as const;
export const TOKEN_PREFIX = "--";
export const TOKEN_VAR_START = "var(--";
export const TOKEN_VAR_END = ")";

export const DEVIATIONS_TITLE = "Known deviations (2026-12-14, not changed)";
export const CHECKLIST_TITLE = "Checklist for a UI pull request";
export const NAV = [
  "colors",
  "foundations",
  "button",
  "select",
  "input",
  "table",
  "pill",
  "tabs",
  "panel",
  "code",
  "deviations",
  "checklist",
] as const;
export const ANCHOR = "#";

export const DEVIATIONS: ReadonlyArray<readonly [string, string]> = [
  ["D3", "12 or more own .chip classes with different height, radius and padding."],
  ["D4", "--kind-interface is used as a highlight colour (usages/GraphView, usages/HitList)."],
  [
    "D5",
    "Different kinds share one colour in KIND_TONE (method and function, property and class, constant and interface, event and enum).",
  ],
  [
    "D6",
    "Several own .badge classes next to Pill (Level2Panel, RulesScreen, ScopePanel, BridgesScreen, Explain, Sequence, scan/Lists).",
  ],
  [
    "D8",
    "ToggleGroup is still used in 10 features although choices with more than one option become dropdowns.",
  ],
  ["D9", "NoticeBox has no look of its own; every screen styles it."],
];
export const CHECKLIST = [
  "Every button, dropdown, switch, tab, dialog and table comes from shared/; class only places.",
  "Tokens only; checked in Hell, Petrol and Dunkel.",
  'Tables sort, widen and are left aligned; the action column is headed "Actions".',
  'Path, file, folder as in design.md section 12; button texts without "…".',
  "Disabled things say why; texts in de and en.",
  "The PR names the rules of docs/design.md it touches.",
];

export const ROLES: ReadonlyArray<readonly [string, ReadonlyArray<readonly [string, string]>]> = [
  [
    "Surfaces",
    [
      ["bg", "page background"],
      ["surface", "cards, dialogs, controls, table body"],
      ["line", "borders of controls and tables"],
      ["line-soft", "light dividers, neutral pill"],
    ],
  ],
  [
    "Text",
    [
      ["ink", "main text"],
      ["ink-2", "secondary text"],
      ["muted", "labels, place column, hints"],
      ["faint", "disabled text"],
    ],
  ],
  [
    "Accent",
    [
      ["accent", "main action, selection, links, sort mark"],
      ["accent-bg", "selected background, accent pill"],
      ["accent-hover", "hover of the main action and links"],
      ["accent-fg", "text on accent"],
    ],
  ],
  [
    "State",
    [
      ["good", "ok"],
      ["good-bg", "ok background"],
      ["warn", "attention"],
      ["warn-bg", "attention background"],
      ["bad", "error, violation, destroying action"],
      ["bad-bg", "error background"],
    ],
  ],
  [
    "Marks",
    [
      ["outgoing", "outgoing edge in diagrams"],
      ["highlight", "row highlight"],
      ["mark", "text match, focus ring"],
      ["critical", "critical mark"],
      ["critical-bg", "critical background"],
    ],
  ],
  [
    "Symbol kind (KindBadge only)",
    [
      ["kind-class", "class, property"],
      ["kind-interface", "interface, trait, constant"],
      ["kind-record", "record, function, method"],
      ["kind-struct", "struct, constructor, enum member"],
      ["kind-enum", "enum, union, event"],
    ],
  ],
  [
    "Layers (diagrams)",
    [
      ["layer-1", "layer 1"],
      ["layer-2", "layer 2"],
      ["layer-3", "layer 3"],
      ["layer-4", "layer 4"],
      ["layer-5", "layer 5"],
      ["layer-6", "layer 6"],
    ],
  ],
  [
    "Syntax (Code only)",
    [
      ["syn-keyword", "keyword"],
      ["syn-string", "string"],
      ["syn-number", "number"],
      ["syn-comment", "comment"],
      ["syn-type", "type"],
      ["syn-function", "function"],
      ["syn-attribute", "attribute"],
    ],
  ],
];

export const SPACES = [4, 6, 8, 10, 12, 16, 24, 32] as const;
export const RADII = ["badge", "button", "card", "panel", "dialog"] as const;
export const SHADOWS = ["dialog", "popup", "drawer"] as const;
export const SPACE_VAR = "var(--space-";
export const RADIUS_VAR = "var(--radius-";
export const SHADOW_VAR = "var(--shadow-";
export const FOUNDATION_TEXT = {
  sans: "Inter 13 px: text, labels, buttons",
  mono: "JetBrains Mono 12 px: Namespace.Module.Class.method",
  scroll:
    "Scroll bar: thin, no arrows, thumb in --faint (--accent on the dark theme) on a track without colour",
  scrollLines: 12,
} as const;

export const SECTIONS = {
  foundations: {
    id: "foundations",
    title: "Foundations",
    component: "design/tokens.toml",
    importPath: "shared/theme/tokens.css",
    rule: "8, 10",
    usage: "",
    spec: [
      ["Text", "Inter 13 px; small text 12 px; chips and badges 11 to 12 px"],
      ["Code and names", "JetBrains Mono, no ligatures"],
      [
        "Space",
        "4, 6, 8, 10, 12, 16, 24, 32 only. Between cards 16, inside a card 12, label to control 6, groups of a card 24 apart, parts of a group 8",
      ],
      ["Radius", "badge 4, button 6, card 8, panel 10, dialog 14"],
      [
        "Scroll bar",
        "thin, no arrows, in the colours of the theme (global.css, ::-webkit-scrollbar); a box that scrolls only sets overflow",
      ],
    ],
    dos: [],
    donts: [
      "Use a space off the scale (5, 14, 20 px), a radius of your own, or a shadow with its own value (tests spacing.test.ts, shadows.test.ts), or scrollbar-color / scrollbar-width anywhere (they bring back the system bar with arrows).",
    ],
  },
  button: {
    id: "button",
    title: "Buttons",
    component: "Button, PrimaryButton, DangerButton, DangerFilledButton, LinkButton, BareButton",
    importPath: "shared/ui/Button.tsx",
    rule: "4",
    usage: `<PrimaryButton onClick={save}>{t(I18N_KEYS.SAVE)}</PrimaryButton>
<Button small disabled={!ready()} title={ready() ? undefined : t(I18N_KEYS.WHY_OFF)}>...</Button>
<Button icon title={t(I18N_KEYS.REFRESH)} aria-label={t(I18N_KEYS.REFRESH)}><Icon name="refresh" /></Button>`,
    spec: [
      ["Height", "32; small 26; icon 26 by 26"],
      [
        "Look",
        "1 px --line, --radius-button, 13 px (small 12); main action --accent; destroying --bad",
      ],
      ["Off", "half strength; the reason that lasts is the tooltip"],
      ["BareButton", "only for a widget with a look of its own (tab, option card, column head)"],
    ],
    dos: [
      "One PrimaryButton per screen or dialog.",
      "class only places a button (margin, width, flex).",
      'Write the action out ("Update baseline"); the label while it works is "Saving".',
    ],
    donts: [
      'A raw <button> (ESLint refuses it), a .primary class in a feature file, a text ending in "…" or "...".',
    ],
  },
  select: {
    id: "select",
    title: "Dropdowns and choices",
    component: "Select, ChoiceSelect, ToggleGroup",
    importPath: "shared/ui/Select.tsx, ChoiceSelect.tsx, ToggleGroup.tsx",
    rule: "4",
    usage: `<ChoiceSelect label={t(I18N_KEYS.VIEW)} options={views} value={view()} onChange={setView} />
<ChoiceSelect ordered label={t(I18N_KEYS.DEPTH)} options={depths} ... />   // fixed order: numbers, "all" first
<Select small>{sortedOptions(items, (i) => i.text).map(...)}</Select>`,
    spec: [
      ["Select", "height of a button (32, small 26), --radius-button, padding 0 8"],
      [
        "ChoiceSelect",
        "label in front, vertically centred, values alphabetical; ordered keeps the given order",
      ],
      [
        "ToggleGroup",
        "the one named exception: the level switch of the dependency page, shown in every view",
      ],
    ],
    dos: [
      "More than one choice is a ChoiceSelect.",
      "A choice that is not possible stays in the list, greyed out, with the reason.",
    ],
    donts: [
      "A row of buttons for a choice (only the level switch is the exception).",
      "A raw <select>; options in the order of the data (marker dropdown-order: with a reason).",
    ],
  },
  input: {
    id: "input",
    title: "Switches, checkboxes and input fields",
    component: "ToggleSwitch, CheckboxLabel, TextInput, SearchField",
    importPath: "shared/ui/ToggleSwitch.tsx, CheckboxLabel.tsx, TextInput.tsx, SearchField.tsx",
    rule: "4",
    usage: `<ToggleSwitch checked={on()} onChange={setOn} title={reason}>{t(I18N_KEYS.LABEL)}</ToggleSwitch>
<CheckboxLabel class={styles.row} checked={c()} onChange={setC}>{name}</CheckboxLabel>   // a choice in a list or tree
<TextInput value={name()} onInput={(e) => setName(e.currentTarget.value)} />           // text, number, password; mono for code and paths
<TextInput type="search" placeholder={label} aria-label={label} ... />                   // a search field in a toolbar, 320 px, never shrunk by its row
<TextInput type="search" action={{ icon: "search", label, title, onClick }} ... />       // a helper of the field (a picker) is an icon button inside the field, never a button beside it
<SearchField value={query()} label={t(I18N_KEYS.SEARCH)} onInput={setQuery} />          // the search field above a list, on a row of its own`,
    spec: [
      [
        "Switch",
        "an option that is on or off: a setting, a filter, a form option; the text beside it is its name",
      ],
      [
        "Checkbox",
        "only for choosing items of a list or tree, or a confirmation sent with a button",
      ],
      [
        "Input field",
        "TextInput: height 32, --radius-button, padding 0 10, 13 px, accent border and ring on focus; mono for code, paths and values. Every search field (type search) has the one width of 320 px, never shrunk by its row. A helper that belongs to one field (a picker, a paste) is the `action` of the TextInput: an icon button of 26 px inside the frame at the right end, with a label and a tooltip, greyed out when it cannot be used; it is never a button beside or below the field. A raw <input> is refused by the ESLint rule (checkbox, radio, range and file excepted)",
      ],
    ],
    dos: [],
    donts: [
      "A checkbox for an on/off option.",
      "A raw <input> or a text field with its own height, radius, padding or width; class only places it.",
      "A search field of another width than the common one.",
    ],
  },
  table: {
    id: "table",
    title: "Tables and lists",
    component: "createSorting, createTableColumns, SortedHead, ActionHead, Pill, ExplorerLink",
    importPath: "shared/table/*",
    rule: "1, 6",
    usage: `const columns = createTableColumns("my-table", ids, true);    // true: the last column holds actions
const order = createSorting(rows, valueOf, "sort");              // remembered in the address
<table {...columns.attrs()}><SortedHead columns={columns} heads={heads} order={order} /> ...`,
    spec: [
      [
        "Head",
        'press sorts, the handle on the right edge changes only that column; the column of buttons is headed "Actions"',
      ],
      [
        "Columns",
        "the gear at the right end of the head of the last shown column (it moves to the new last column when columns are moved or hidden; no column gets narrower than the gear) opens the column menu: a switch and a grip for every column (the first column stays first and shown; the column of buttons is one of them), the band above the table counts hidden columns; kept per table in the browser, nothing to build per screen",
      ],
      ["Alignment", "left for heads and values, numbers too"],
      [
        "Empty",
        'no rows: "No data available" under the head (CSS, from the table style); own text in a row keeps it',
      ],
      ["Width", "first from the longest content, a cell at most 28 rem, then wrap or ellipsis"],
      [
        "Symbol",
        "name (the link) and place (grey) in two columns; only the name opens the explorer",
      ],
      ["Words", "Path = qualified symbol path, File = source file, Folder = folder on disk"],
    ],
    dos: ["A matrix that is no list says table-plain: with the reason."],
    donts: [
      "A table without sorting and handles, right-aligned numbers, a click on the whole row that leaves the screen.",
    ],
  },
  pill: {
    id: "pill",
    title: "Pills and KindBadge",
    component: "Pill, KindBadge, Spinner",
    importPath: "shared/ui/Pill.tsx, features/explorer/KindBadge.tsx, shared/ui/Spinner.tsx",
    rule: "1, 8",
    usage: `<Pill tone={TONE.good} title={hint}>{t(I18N_KEYS.VERIFIED)}</Pill>
<KindBadge kind={symbol.kind} />   // always in front of the symbol name`,
    spec: [
      [
        "Pill",
        "tones neutral, accent (selected), good, warn, bad; compact for miniatures; in a cell it ends in an ellipsis",
      ],
      [
        "KindBadge",
        "16 by 16, bold letter on --kind-*; the letter repeats the kind, colour is never the only carrier",
      ],
      [
        "Spinner",
        "12 px ring with the accent on top, beside a role=status note; stands still with reduced motion",
      ],
    ],
    dos: [],
    donts: [
      "A new .chip, .badge or .pill class in a feature style file.",
      "A new copy of the turning ring or of @keyframes turn in a feature style file.",
      "Use --kind-* for any other meaning.",
    ],
  },
  tabs: {
    id: "tabs",
    title: "Tabs, menus and folding areas",
    component: "TabBar, SwitchMenu, ActionMenu, FoldSummary",
    importPath: "shared/ui/TabBar.tsx, SwitchMenu.tsx, ActionMenu.tsx, FoldSummary.tsx",
    rule: "4, 5, 5a",
    usage: `<TabBar tabs={[{ id, label, count, off: reason }]} current={tab()} idPrefix="x-tab-" onSelect={setTab} />
<SwitchMenu label={t(I18N_KEYS.DISPLAY)} items={[{ id, label, checked, onChange, off: reason }]} />  // one "Display (n)" per diagram toolbar
<details><FoldSummary>{title}</FoldSummary>...</details>`,
    spec: [],
    dos: [
      "Every diagram toolbar has the same Display menu, also with a single option.",
      "A tab that cannot be shown is greyed out with the reason.",
    ],
    donts: ["Own tab buttons.", "A details area without the shared arrow."],
  },
  panel: {
    id: "panel",
    title: "Side panel, facts and dialogs",
    component: "SidePanel, SidePanelHead, Facts, Modal",
    importPath: "shared/layout/SidePanel.tsx, shared/ui/Facts.tsx, shared/ui/Modal.tsx",
    rule: "3, 9",
    usage: `<SidePanel pane={pane} label={t(...)}><SidePanelHead kind={t(...)} title={name} code /><Facts items={[{ label, value }]} /></SidePanel>
.box { composes: sized from "../../shared/ui/Dialog.module.css"; width: 480px; }   /* preferred width only */
<Modal labelledBy="id" onClose={close} dialogRef={...} boxClass={styles.box} scrimClass={styles.scrim}>...</Modal>`,
    spec: [
      [
        "Side panel",
        "full height, divider left, --surface, resizable by a Splitter; width 300 (280 to 480); details of the selection only",
      ],
      [
        "Dialog",
        "width follows the content between 360 and 960, height up to 85 % then it scrolls inside; main action bottom right, Close or Cancel next to it; a destroying action asks first",
      ],
    ],
    dos: [],
    donts: [
      "Filters or global settings in a side panel.",
      "A fixed dialog height, window.confirm, a dialog without Esc.",
    ],
  },
  code: {
    id: "code",
    title: "Code",
    component: "Code",
    importPath: "shared/code/Code.tsx",
    rule: "7",
    usage:
      "<Code path={file} text={source} />   // syntax colours --syn-*, fixed-width font, always complete",
    spec: [],
    dos: ["Always show the whole code, never cut after N lines."],
    donts: ["A plain <pre> for code (marker code-plain: with a reason)."],
  },
} satisfies Record<string, SectionInfo>;

export const BUTTON_TEXT = {
  plain: "Button",
  primary: "PrimaryButton",
  danger: "DangerButton",
  dangerFilled: "DangerFilledButton",
  link: "LinkButton",
  bare: "BareButton",
  off: "Off with reason",
  small: "small",
  smallPrimary: "small primary",
  refresh: "Refresh",
  remove: "Remove",
} as const;
export const ICON_SIZE = 14;
export const ICON_REFRESH = "refresh";
export const ICON_BIN = "bin";
export const ICON_PEN = "pen";

export const SELECT_TEXT = {
  select: "Select",
  view: "View",
  depth: "Depth",
  off: "Off",
  level: "Level",
} as const;
export const VIEWS = [
  { id: "map", text: "Map" },
  { id: "matrix", text: "Matrix" },
];
export const DEPTHS = [
  { id: "1", text: "1" },
  { id: "2", text: "2" },
  { id: "3", text: "3" },
  { id: "all", text: "all" },
];
export const LEVELS = [
  { id: "layers", text: "Layers" },
  { id: "namespaces", text: "Namespaces" },
  { id: "modules", text: "Modules" },
  { id: "focus", text: "Type focus", off: "Select a type first" },
];
export const DEPTH_START = "1";
export const VIEW_START = "map";
export const LEVEL_START = "layers";

export const INPUT_TEXT = {
  switchOn: "Switch (on or off)",
  switchOff: "Not available",
  checkbox: "Checkbox (item of a list)",
  search: "Search",
  text: "Text input",
  mono: "Mono input (code, paths)",
  withAction: "Input with an action",
  actionLabel: "Pick one",
} as const;
export const ICON_SEARCH = "search";

export interface Row {
  name: string;
  path: string;
  lines: number;
  state: "good" | "warn";
}
export const ROWS: readonly Row[] = [
  { name: "OrderService", path: "Shop.Orders.Service", lines: 1204, state: "good" },
  { name: "PriceCalculator.Total", path: "Shop.Pricing.PriceCalculator", lines: 87, state: "warn" },
  { name: "Cart", path: "Shop.Cart", lines: 311, state: "good" },
];
export const TABLE_KEY = "styleguide";
/** Key of the sample table without rows. */
export const EMPTY_TABLE_KEY = "styleguide-empty";
export const OPEN_IN_EDITOR = "Open in editor";
export const PILL_TEXT = ["neutral", "accent", "good", "warn", "bad"] as const;
export const COMPACT_TEXT = "compact";
export const KINDS = ["class", "interface", "record", "struct", "enum", "other"] as const;
export const KIND_UNKNOWN = "unknown";
export const KIND_OTHER = "other";

export const NAV_TEXT = {
  info: "Info",
  notes: "Notes",
  tasks: "Tasks",
  tasksOff: "Select a symbol first",
  display: "Display",
  weights: "Show weights",
  cycles: "Show cycles",
  violations: "Only violations",
  violationsOff: "Needs layers",
  path: "Path",
  from: "From object",
  to: "To object",
  fold: "Folding area",
  foldText: "The arrow points right when folded and down when open.",
  tabPrefix: "guide-tab-",
} as const;
export const NOTES_COUNT = 3;

export const PANEL_TEXT = {
  kind: "Method",
  title: "PriceCalculator.Total",
  layer: "Layer",
  domain: "Domain",
  file: "File",
  filePath: "src/pricing/price_calculator.rs",
  lines: "Lines",
  range: "12 to 54",
  open: "Open in explorer",
  dialogId: "guide-dialog",
  dialogTitle: "Remove baseline entries",
  dialogText: "The question names what is destroyed.",
  cancel: "Cancel",
  remove: "Remove",
} as const;

export const CODE_TEXT = {
  comment: "// Total of an order",
  fn: "pub fn",
  name: "total",
  params: "(items: &[",
  item: "Item",
  open: "]) {",
  attribute: "#[allow(unused)]",
  let: "let",
  label: " label = ",
  string: '"sum"',
  n: " n = ",
  number: "42",
  close: "}",
  semi: ";",
  indent: "    ",
  newline: "\n",
  space: " ",
} as const;
