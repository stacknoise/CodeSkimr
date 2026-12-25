// @vitest-environment node
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

/** The folder of the Fluent files, seen from `web/`. */
const LOCALES_DIR = join(process.cwd(), "..", "locales");
/** The two UI languages. */
const LANGUAGES = ["de", "en"];
/** A label that ends in a mark for an unfinished text: `…` or three dots. */
const ELLIPSIS_END = /(…|\.\.\.)\s*$/;
/** Text of a Fluent line `key = value`. */
const MESSAGE = /^([a-z][a-z0-9-]*) = (.*)$/;

/** The texts of buttons (the action and the busy label of the button). Design rule 13: no ellipsis. */
const BUTTON_KEYS = [
  "change-review-delete",
  "explorer-git-all-commits",
  "change-review-later",
  "change-review-later-undo",
  "change-review-mode-overview",
  "change-review-mode-work",
  "change-review-scope-change",
  "change-review-scope-change-apply",
  "change-review-scope-change-cancel",
  "change-review-start",
  "change-review-work-next",
  "change-review-work-task",
  "stats-kn-open-settings",
  "stats-kn-change-display",
  "stats-kn-running",
  "stats-kn-read-again",
  "stats-kn-read",
  "conventions-baseline-update",
  "conventions-baseline-writing",
  "conventions-dialog-saving",
  "conventions-entries-open",
  "conventions-entries-saving",
  "conventions-running",
  "explain-choose",
  "explain-option-ai-setup",
  "explorer-git-off-open",
  "export-button-busy",
  "instr-conflict-merge",
  "instr-saving",
  "jobs-cancel-asked",
  "layers-saving",
  "layers-suggest-open",
  "layers-suggest-writing",
  "lookup-finding",
  "projects-adding",
  "projects-browse",
  "projects-credential-saving",
  "projects-git-ticket-link-save",
  "projects-git-ticket-pattern-add",
  "projects-rename-saving",
  "projects-scope-saving",
  "projects-tools-checking",
  "rename-action",
  "rename-checking",
  "rules-saving",
  "scan-action-cancelling",
  "scan-ambiguous-close",
  "scan-ambiguous-link",
  "settings-ai-key-add",
  "settings-ai-key-change",
  "settings-editors-close",
  "settings-editors-connect",
  "settings-editors-new-code",
  "settings-editors-revoke",
  "settings-editors-revoke-cancel",
  "settings-indexers-checking",
  "symbolcompare-action",
];

/** Reads all messages of one language into a map key to text. */
function messages(language: string): Map<string, string> {
  const result = new Map<string, string>();
  const dir = join(LOCALES_DIR, language);
  for (const file of readdirSync(dir).filter((name) => name.endsWith(".ftl"))) {
    for (const line of readFileSync(join(dir, file), "utf8").split("\n")) {
      const match = MESSAGE.exec(line);
      if (match?.[1] !== undefined) result.set(match[1], match[2] ?? "");
    }
  }
  return result;
}

describe("button texts have no ellipsis (design rule 13)", () => {
  for (const language of LANGUAGES) {
    it(`${language}: no button text ends in an ellipsis`, () => {
      const all = messages(language);
      for (const key of BUTTON_KEYS) {
        expect(all.has(key), `${language}/${key} exists`).toBe(true);
        expect(ELLIPSIS_END.test(all.get(key) ?? ""), `${language}/${key}`).toBe(false);
      }
    });
  }
});
