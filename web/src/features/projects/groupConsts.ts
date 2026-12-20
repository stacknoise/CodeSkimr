/** Separates the parts of a path in the answers of the server. */
export const PATH_SEPARATOR = "/";

/** Ids of the commands of main projects (crates/screens/src/consts.rs). */
export const GROUP_COMMAND = {
  browse: "projects.browse",
  browseCancel: "projects.browse_cancel",
  groups: "projects.groups",
  addGroup: "projects.add_group",
  addSubs: "projects.add_subs",
} as const;

/** Starts the name that a browse takes, so that the server can stop it when the dialog closes. */
export const BROWSE_REQUEST_PREFIX = "browse-";

/** The event of an `AbortSignal`, listened to once. */
export const ABORT_EVENT = "abort";
export const LISTEN_ONCE: AddEventListenerOptions = { once: true };

/** Why a folder is blocked, as `projects.browse` names it. */
export const BLOCK_REASON = {
  same: "same",
  inside: "inside",
  contains: "contains",
} as const;

/** A blocked folder: the reason and the chosen folder that blocks it. */
export interface BlockReason {
  reason: (typeof BLOCK_REASON)[keyof typeof BLOCK_REASON];
  by: string;
}

/** One folder of the answer of `projects.browse`. */
export interface BrowseFolder {
  path: string;
  files: number;
  lines: number;
  languages: { language: string; files: number }[];
  markers: string[];
  suggested: boolean;
  blocked: BlockReason | null;
}

/** The answer of `projects.browse`. */
export interface Browsed {
  supported: boolean;
  root: string | null;
  folders: BrowseFolder[];
}

/** One main project of `projects.groups` with its sub projects. */
export interface GroupInfo {
  main: number;
  subs: { project: number; path: string }[];
}

/** One sub project as the dialog sends it. */
export interface SubChoice {
  name: string;
  path: string;
}

/** What `projects.add_group` and `projects.add_subs` answer. */
export interface CreatedGroup {
  main: number;
  subs: { project: number; name: string; path: string }[];
}

/** Which of the two ways of adding the first card of the dialog "Add project" chose. */
export const LAYOUT = { single: "single", group: "group" } as const;
export type Layout = (typeof LAYOUT)[keyof typeof LAYOUT];

/** The two kinds of target of the dialog: a main project that is created, or one that exists. */
export const GROUP_TARGET = { new: "new", existing: "existing" } as const;

/** What happens to the sub projects when their main project is removed (`projects.remove`). */
export const SUBS_CHOICE = {
  keep: "keep",
  remove: "remove",
} as const;

/** One of the [`SUBS_CHOICE`] values. */
export type SubsChoice = (typeof SUBS_CHOICE)[keyof typeof SUBS_CHOICE];
