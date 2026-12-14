import { resolve } from "node:path";
import { ESLint } from "eslint";

const WEB_DIR = resolve(import.meta.dirname, "../..");

/** Lints `code` as the file `file` of the UI, with the config that CI uses; the messages. */
export async function lintMessages(file: string, code: string) {
  const eslint = new ESLint({
    overrideConfigFile: resolve(WEB_DIR, "eslint.literals.config.js"),
    cwd: WEB_DIR,
  });
  const [result] = await eslint.lintText(code, { filePath: resolve(WEB_DIR, file) });
  return result?.messages ?? [];
}

/** The rule ids that came up when `code` is linted as `file`. */
export async function lintRules(file: string, code: string): Promise<string[]> {
  return (await lintMessages(file, code)).map((message) => message.ruleId ?? "parse-error");
}
