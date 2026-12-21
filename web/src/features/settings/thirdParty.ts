import {
  ANCHOR_TAG,
  COPYRIGHT_LINE,
  LINE_BREAK,
  NAME_SEPARATOR,
  PARAGRAPH_BREAK,
  REVOKE_DELAY_MS,
  NOTICE_RULE,
  NOTICE_MEDIA_TYPE,
  THIRD_PARTY_FILE_NAME,
  THIRD_PARTY_SCHEMA,
  THIRD_PARTY_URL,
} from "./consts";

/** One package that is part of the program. */
export interface ThirdPartyPackage {
  name: string;
  version: string;
  kind: string;
}

/** The packages that are covered by one licence text. */
export interface ThirdPartyGroup {
  id: string;
  license: string;
  /** True when the text was composed from the standard text because the package has no licence file. */
  composed: boolean;
  text: string;
  packages: ThirdPartyPackage[];
}

/** The file `third-party/licenses.json` that the build writes (tools/third_party/licenses.py). */
export interface ThirdPartyFile {
  schema: number;
  groups: ThirdPartyGroup[];
}

/** Reads the licence file served with the UI; `null` if it is missing or not of the known version. */
export async function loadThirdParty(): Promise<ThirdPartyFile | null> {
  try {
    const response = await fetch(THIRD_PARTY_URL);
    if (!response.ok) {
      return null;
    }
    const file = (await response.json()) as ThirdPartyFile;
    return file.schema === THIRD_PARTY_SCHEMA ? file : null;
  } catch {
    return null;
  }
}

/** The line that names the holder (the first with "Copyright"), else the first line with text. */
export function headline(text: string): string {
  const lines = text.split(LINE_BREAK).map((line) => line.trim());
  return lines.find((line) => COPYRIGHT_LINE.test(line)) ?? lines.find((line) => line !== "") ?? "";
}

/** The groups with a package, a licence id or a heading that holds `query` (case ignored). */
export function filterGroups(groups: ThirdPartyGroup[], query: string): ThirdPartyGroup[] {
  const needle = query.trim().toLowerCase();
  if (needle === "") {
    return groups;
  }
  return groups.filter(
    (group) =>
      group.license.toLowerCase().includes(needle) ||
      headline(group.text).toLowerCase().includes(needle) ||
      group.packages.some((pkg) => pkg.name.toLowerCase().includes(needle)),
  );
}

/** How many packages the groups hold. */
export function packageCount(groups: ThirdPartyGroup[]): number {
  return groups.reduce((sum, group) => sum + group.packages.length, 0);
}

/** All texts as one plain file for a person who wants the notices without the program. */
export function noticesText(groups: ThirdPartyGroup[]): string {
  return groups
    .map((group) => {
      const names = group.packages.map((pkg) => `${pkg.name} ${pkg.version}`).join(NAME_SEPARATOR);
      return [names, group.text.trim(), ""].join(PARAGRAPH_BREAK);
    })
    .join([LINE_BREAK, NOTICE_RULE, PARAGRAPH_BREAK].join(""));
}

/** Starts the download of the notices file in the browser. */
export function saveNotices(groups: ThirdPartyGroup[]): void {
  const blob = new Blob([noticesText(groups)], { type: NOTICE_MEDIA_TYPE });
  const link = document.createElement(ANCHOR_TAG);
  const url = URL.createObjectURL(blob);
  link.href = url;
  link.download = THIRD_PARTY_FILE_NAME;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), REVOKE_DELAY_MS);
}
