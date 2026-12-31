/** Drawing of an icon: a 24 by 24 grid, strokes only (blueprint 15.2). */
export const ICON_VIEW_BOX = "0 0 24 24";
export const ICON_SIZE = 20;
/** Icons that the top bar names. */
export const ICON_SEARCH = "search";
export const ICON_BRANCH = "branch";
export const ICON_BELL = "bell";
export const ICON_BUSY = "busy";
export const ICON_CLOCK = "clock";
export const ICON_HELP = "help";
export const ICON_ALERT = "alert";
export const ICON_HALT = "halt";
export const ICON_CHECK = "check";
export const ICON_DOWNLOAD = "download";
/** Sizes of the small icons of the top bar. */
export const ICON_SIZE_SMALL = 13;
export const ICON_SIZE_MEDIUM = 16;
export const ICON_STROKE = "currentColor";
export const ICON_STROKE_WIDTH = 1.8;
export const ICON_NONE = "none";
export const ICON_ROUND = "round";

/** Paths of the icons of the rail. */
export const ICON_PATHS = {
  projects: ["M3 7h6l2 2h10v10H3z"],
  explorer: ["M4 5h7M8 10h8M8 15h8M4 20h7M4 5v15"],
  collapse: ["M7 15l5-5 5 5", "M7 9l5-5 5 5"],
  expand: ["M7 9l5 5 5-5", "M7 15l5 5 5-5"],
  locate: ["M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z", "M12 2v4M12 18v4M2 12h4M18 12h4"],
  refresh: ["M20 11a8 8 0 1 0-2.3 5.7", "M20 4v7h-7"],
  graph: [
    "M3.5 6a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M15.5 8a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M7.5 18a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M8.4 6.4l7.2 1.2M7 8.3l2.2 7.4M16.6 10.2l-5 6",
  ],
  scan: ["M13 3L5 14h6l-1 7 8-11h-6z"],
  patterns: ["M4 4h7v7H4zM13 13h7v7h-7z", "M13 7.5h7M7.5 13v7"],
  patternPlaces: ["M4 4h7v7H4zM4 13h7v7H4zM13 13h7v7h-7z", "M14 7.5l2 2 3.5-4.5"],
  compare: ["M9 4H5v16h4M15 4h4v16h-4M12 3v18"],
  pulse: ["M3 12h4l3-8 4 16 3-8h4"],
  trace: ["M4 5h16", "M4 10h12", "M4 15h8", "M4 20h4"],
  pen: ["M4 20l4-1 11-11-3-3L5 16z"],
  bin: ["M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"],
  conventions: [
    "M5 4h14v16H5z",
    "M8.5 9l1.5 1.5 3-3",
    "M8.5 15l1.5 1.5 3-3",
    "M14.5 10h2.5",
    "M14.5 16h2.5",
  ],
  layers: ["M12 3l9 5-9 5-9-5z", "M3 12.5l9 5 9-5", "M3 17l9 5 9-5"],
  rules: ["M12 3l8 3v6c0 4.5-3.2 7.8-8 9-4.8-1.2-8-4.5-8-9V6z", "M8.5 12l2.5 2.5 4.5-5"],
  bridge: ["M3 16h18", "M5 16v-4a7 7 0 0 1 14 0v4", "M8 16v-3M12 16v-6M16 16v-3"],
  diff: [
    "M3.5 6a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M15.5 18a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M6 9v9M18 15V9a3 3 0 0 0-3-3h-3l2-2m-2 2l2 2",
  ],
  instructions: ["M5 3h11l3 3v15H5z", "M9 10h6M9 14h6M9 18h4"],
  tests: ["M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4a2 2 0 0 0 1.8-3l-5-9V3", "M8 15h8"],
  stats: ["M4 20V10", "M10 20V4", "M16 20v-8", "M2 20h20"],
  drift: ["M3 17l5-6 4 3 5-8 4 5", "M3 21h18"],
  mcp: ["M9 3v5M15 3v5M6 8h12v4a6 6 0 0 1-12 0z", "M12 18v3"],
  route: [
    "M3.5 19a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M15.5 5a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0",
    "M8.5 19H14a4 4 0 0 0 0-8h-4a4 4 0 0 1 0-6h5.5",
  ],
  swap: ["M4 8h14M14 4l4 4-4 4", "M20 16H6M10 12l-4 4 4 4"],
  search: ["M11 5a6 6 0 1 0 0 12 6 6 0 0 0 0-12z", "M20 20l-4.5-4.5"],
  branch: [
    "M4 5a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
    "M4 19a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
    "M16 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
    "M6 7v10M18 9c0 5-12 3-12 8",
  ],
  download: ["M12 4v11M7 10l5 5 5-5", "M5 20h14"],
  copy: ["M9 9h11v11H9z", "M5 15H4V4h11v1"],
  check: ["M5 12.5l4.5 4.5L19 7"],
  cross: ["M6 6l12 12M18 6L6 18"],
  busy: ["M12 3a9 9 0 1 0 9 9"],
  clock: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M12 7v5l3 2"],
  alert: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M12 8v5M12 16v.5"],
  halt: ["M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z", "M8 12h8"],
  help: [
    "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z",
    "M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 .9-1 1.7",
    "M12 17v.5",
  ],
  bell: ["M6 8a6 6 0 0 1 12 0c0 7 3 8 3 8H3s3-1 3-8", "M10 20a2 2 0 0 0 4 0"],
  annotations: [
    "M9 6h11M9 12h11M9 18h11",
    "M3.5 6l1.2 1.2L7 5M3.5 12l1.2 1.2L7 11M3.5 18l1.2 1.2L7 17",
  ],
  edit: ["M4 20l1-4L16.5 4.5a2 2 0 0 1 3 3L8 19z", "M14 7l3 3"],
  trash: ["M4 7h16", "M9 7V4h6v3", "M6 7l1 13h10l1-13", "M10 11v6M14 11v6"],
  pin: ["M7 3h10v18l-5-4-5 4z"],
  eye: ["M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z", "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"],
  undo: ["M9 14L4 9l5-5", "M4 9h10a6 6 0 0 1 0 12h-3"],
  settings: [
    "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z",
    "M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1",
  ],
  grip: ["M9 6h.5M15 6h.5M9 12h.5M15 12h.5M9 18h.5M15 18h.5"],
  gear: [
    "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z",
    "M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
  ],
} as const;

/** Names of icons that several features use, so that none of them repeats the text. */
export const ICON_NAMES = { trash: "trash" } as const satisfies Record<
  string,
  keyof typeof ICON_PATHS
>;

/** Separates class names in the `class` attribute. */
export const CLASS_SEPARATOR = " ";

/** A space between two inline elements (the JSX text `{" "}`) or two joined words. */
export const TEXT_SPACE = " ";
/** What stands between the name of a greyed-out choice and its reason. */
export const REASON_JOIN = ": ";
/** What stands between the reasons of several greyed-out choices. */
export const REASON_LINES = "\n";

/** The start and end of a reference to an SVG element by id (`url(#id)`). */
export const URL_REF = { open: "url(#", close: ")" } as const;

/** Tone of a pill that has none. */
export const NEUTRAL_TONE = "neutral";

/** The tones of a pill. */
export const TONE = {
  neutral: "neutral",
  accent: "accent",
  good: "good",
  warn: "warn",
  bad: "bad",
} as const;
/** Where a name may break: right after `.`, `_` or `:`. */
export const BREAK_AFTER = /(?<=[._:])/;

/** The ARIA role of a note that screen readers announce at once. */
export const ALERT_ROLE = "alert";

/** How long the button that copies details says that it did. */
export const COPIED_MS = 2000;
/** Height of the box that shows the details when they cannot be copied. */
export const DETAILS_ROWS = 4;
/** What stands between the code and the message in the details of an error note. */
export const DETAILS_SEPARATOR = ": ";
/** How long an answer may take before the screen says that it is still loading, in milliseconds. */
export const SLOW_LOAD_DELAY_MS = 1000;

/** The states of a try to copy to the clipboard. */
export const COPY = { copied: "copied", failed: "failed" } as const;

/** Tab, and what a dialog lets the Tab key reach. */
export const TAB_KEY = "Tab";
export const FOCUSABLE =
  "button:not(:disabled):not([tabindex='-1']), input:not(:disabled):not([tabindex='-1']), select:not(:disabled):not([tabindex='-1'])";

/** Where a search text breaks into its words. */
export const SEARCH_WORD_BREAK = /\s+/u;

/** Looks of a button (`Button.tsx`): the main action, the usual one, the two that destroy, a link. */
export const BUTTON_VARIANT = {
  primary: "primary",
  secondary: "secondary",
  danger: "danger",
  dangerFilled: "dangerFilled",
  link: "link",
  bare: "bare",
} as const;
/** The `type` of a button that does not submit a form. */
export const BUTTON_TYPE = "button";
/** The properties of `Button` and `Select` that are not passed on to the element. `variant` is no
 * property of `ButtonProps`: only the named buttons set it, on their way to `Base`. */
export const BUTTON_OWN_PROPS = ["variant", "small", "icon", "class", "ref"] as const;
export const SELECT_OWN_PROPS = ["small", "class", "ref"] as const;
/** Properties of a `TextInput` that it handles itself. */
export const TEXT_INPUT_OWN_PROPS = ["mono", "class", "ref", "type", "action"] as const;
/** The type of an input that is a search field (it gets the common width). */
export const SEARCH_TYPE = "search";
export const TEXT_TYPE = "text";
/** Values of `autocomplete` and `inputmode` that screens pass to a `TextInput`; the input itself
 * switches the browser's autofill off unless a screen says otherwise. */
export const AUTOCOMPLETE_OFF = "off";
export const AUTOCOMPLETE_NEW_PASSWORD = "new-password";
export const INPUT_MODE = { numeric: "numeric", decimal: "decimal" } as const;

/** Roles and popup kinds that a `Button` takes (a literal text on a component is refused by lint). */
export const ARIA_ROLE = {
  tab: "tab",
  radio: "radio",
  checkbox: "checkbox",
  switch: "switch",
  menuitem: "menuitem",
} as const;
/** The role of a row of related buttons. */
export const ARIA_ROLE_GROUP = "group";
export const ARIA_POPUP = { dialog: "dialog", menu: "menu" } as const;

export const SWITCH_MENU_OUTSIDE_EVENT = "pointerdown";

/** The sign between two steps of a breadcrumb. */
export const BREADCRUMB_SEPARATOR = "›";

/** Value of the language dropdown that stands for all languages. */
export const LANGUAGE_FILTER_ALL = "";

/** The role of the list under a `SuggestInput` and of its entries. */
export const SUGGEST_ROLE = { list: "listbox", option: "option", input: "combobox" } as const;
/** The keys of a `SuggestInput`: the arrows open the list and move through it, Enter picks. */
export const SUGGEST_KEY = { down: "ArrowDown", up: "ArrowUp", pick: "Enter" } as const;
/** The step through the list per arrow key, and the "nothing marked" position. */
export const SUGGEST_STEP = 1;
export const SUGGEST_NONE = -1;
/** The popup kind that a `SuggestInput` announces for its list. */
export const SUGGEST_POPUP = "listbox";
/** The properties of a `SuggestInput` that are not those of its text input. */
export const SUGGEST_OWN_PROPS = ["suggestions", "onPick"] as const;
/** Where the marked entry of a `SuggestInput` stays: scrolled only as far as needed. */
export const SUGGEST_SCROLL = { block: "nearest" } as const;
