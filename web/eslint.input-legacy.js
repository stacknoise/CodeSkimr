/**
 * The files that still draw a raw `<input>` instead of `TextInput`, each for a reason: an input
 * that sits without a border inside a container of its own (the search field of the top bar, the
 * search palette) or a stepper (rule limit). The list may only shrink: a file that no longer has a
 * raw input must leave it (checked by src/tests/raw-input-legacy.test.ts).
 */
export const RAW_INPUT_LEGACY = [
  "src/features/search/SearchField.tsx",
  "src/features/search/QuickSearch.tsx",
  "src/features/conventions/RuleLimitDialog.tsx",
];
