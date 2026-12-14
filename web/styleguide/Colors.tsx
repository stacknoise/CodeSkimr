import { createMemo, For } from "solid-js";
import styles from "./Guide.module.css";

/** The colour tokens by role, with the use of each. The values are read from the page, so they are
 * the ones of the theme that is shown (the generated `tokens.css` is the only source). */
const ROLES: ReadonlyArray<readonly [string, ReadonlyArray<readonly [string, string]>]> = [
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

/** The tables of the tokens; `theme` makes the values read again when the theme changes. */
export function Colors(props: { theme: () => string }) {
  const value = createMemo(() => {
    props.theme();
    const style = getComputedStyle(document.documentElement);
    return (token: string) => style.getPropertyValue(`--${token}`).trim();
  });
  return (
    <For each={ROLES}>
      {([group, tokens]) => (
        <>
          <h3>{group}</h3>
          <table class={styles.tokens}>
            <thead>
              <tr>
                <th>Swatch</th>
                <th>Token</th>
                <th>Use</th>
                <th>Value now</th>
              </tr>
            </thead>
            <tbody>
              <For each={tokens}>
                {([token, use]) => (
                  <tr>
                    <td>
                      <span class={styles.swatch} style={{ background: `var(--${token})` }} />
                    </td>
                    <td>
                      <code>--{token}</code>
                    </td>
                    <td>{use}</td>
                    <td>
                      <code>{value()(token)}</code>
                    </td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </>
      )}
    </For>
  );
}
