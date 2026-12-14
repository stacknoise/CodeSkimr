// No-literals rules for the frontend (blueprint R-06, section 3.2).
// Mirrors the Dylint lint `no_literals` in tools/lints: same exceptions, same intent.
// The CI job `literals` runs this file as soon as web/package.json exists.
// Needs the dev dependencies `eslint`, `typescript-eslint` and `eslint-plugin-i18next`.
import i18next from "eslint-plugin-i18next";
import tseslint from "typescript-eslint";
import { RAW_INPUT_LEGACY } from "./eslint.input-legacy.js";

/** Files where literals are allowed: tests and the `consts.ts` of a feature. */
const TEST_FILES = [
  "**/*.test.ts",
  "**/*.test.tsx",
  "**/*.spec.ts",
  "**/*.spec.tsx",
  "**/tests/**",
];
const CONST_FILES = ["**/consts.ts"];
/** Generated files are checked at their source, see tools/codegen. */
const GENERATED_FILES = ["**/*.generated.ts", "**/shared/i18n/keys.ts", "**/theme/tokens.ts"];

const LITERAL_SELECTOR = {
  selector: "Literal[value>1]",
  message: "A number other than 0 and 1 belongs in consts.ts.",
};

/**
 * Every button and dropdown of the UI is `Button` or `Select` of shared/ui, so that all of them have
 * the same look (issue #1201). A raw element gets the look of the browser, which is how a button
 * ends up unlike the others.
 */
const RAW_CONTROLS = [
  {
    selector: "JSXOpeningElement[name.name='button']",
    message: "Use `Button` of shared/ui/Button.tsx, not a raw <button> (same look everywhere).",
  },
  {
    selector: "JSXOpeningElement[name.name='select']",
    message: "Use `Select` of shared/ui/Select.tsx, not a raw <select> (same look everywhere).",
  },
];

/**
 * Every text input of the UI is `TextInput` of shared/ui (D1, D7 of the style guide). A raw
 * `<input>` is refused unless it is a checkbox, a radio button, a slider or a file picker. The few
 * files that still draw one themselves (an input inside a container of its own) are named in
 * `RAW_INPUT_LEGACY`; that list may only shrink.
 */
const RAW_INPUT = [
  {
    selector:
      "JSXOpeningElement[name.name='input']:not(:has(JSXAttribute[name.name='type'][value.value=/^(checkbox|radio|range|file)$/]))",
    message:
      "Use `TextInput` of shared/ui/TextInput.tsx, not a raw <input> (same look everywhere).",
  },
];

/**
 * `consts.ts` may hold literals only as the value of a `const`. Everything else is refused there:
 * other statements, `let` and `var`, and function bodies (where a literal would hide).
 */
const CONST_FILE_SHAPE = [
  {
    selector:
      "Program > *:not(ImportDeclaration, ExportNamedDeclaration, VariableDeclaration, TSTypeAliasDeclaration, TSInterfaceDeclaration)",
    message: "consts.ts holds only constants, types and imports.",
  },
  {
    selector: "VariableDeclaration[kind!='const']",
    message: "consts.ts holds only const declarations.",
  },
  {
    selector: ":function",
    message: "consts.ts holds values, not functions; a literal in a function is not a constant.",
  },
];

export default tseslint.config(
  {
    files: ["src/**/*.{ts,tsx}", "styleguide/**/*.{ts,tsx}"],
    ignores: [...TEST_FILES, ...CONST_FILES, ...GENERATED_FILES],
    languageOptions: { parser: tseslint.parser },
    plugins: { i18next, "@typescript-eslint": tseslint.plugin },
    rules: {
      // Only 0 and 1 are allowed, exactly as in the Rust lint.
      "no-magic-numbers": [
        "error",
        { ignore: [0, 1], ignoreArrayIndexes: false, enforceConst: true },
      ],
      // `no-magic-numbers` lets `const limit = 4096` pass (a number "defined as a constant"), the
      // Rust lint does not: a number above 1 belongs in consts.ts, whatever it is assigned to.
      "no-restricted-syntax": ["error", LITERAL_SELECTOR, ...RAW_CONTROLS, ...RAW_INPUT],
      // User-visible text lives in locales/, everything else in consts.ts.
      "i18next/no-literal-string": ["error", { mode: "all" }],
      // Functions of at most 40 lines of code (blueprint section 3), like CHK-104.
      "max-lines-per-function": ["error", { max: 40, skipBlankLines: true, skipComments: true }],
      // R-10: no non-null assertion (`value!`); narrow the type instead.
      "@typescript-eslint/no-non-null-assertion": "error",
    },
  },
  {
    files: CONST_FILES.flatMap((file) => [
      file.replace("**/", "src/**/"),
      file.replace("**/", "styleguide/**/"),
    ]),
    languageOptions: { parser: tseslint.parser },
    rules: { "no-restricted-syntax": ["error", ...CONST_FILE_SHAPE] },
  },
  {
    // Files that still draw a raw input (the list may only shrink, see `RAW_INPUT_LEGACY`).
    files: RAW_INPUT_LEGACY,
    rules: { "no-restricted-syntax": ["error", LITERAL_SELECTOR, ...RAW_CONTROLS] },
  },
  {
    // The components that draw the controls.
    files: ["src/shared/ui/**/*.tsx"],
    ignores: TEST_FILES,
    rules: { "no-restricted-syntax": ["error", LITERAL_SELECTOR] },
  },
);
