import { createMemo, For } from "solid-js";
import { ROLES, TOKEN_HEADS, TOKEN_PREFIX, TOKEN_VAR_END, TOKEN_VAR_START } from "./consts";
import styles from "./Guide.module.css";

/** The value of every token in the shown theme, read from the page; `theme` makes it read again. */
function createTokenValue(theme: () => string) {
  return createMemo(() => {
    theme();
    const style = getComputedStyle(document.documentElement);
    return (token: string) => style.getPropertyValue(`${TOKEN_PREFIX}${token}`).trim();
  });
}

/** One row of a token table: swatch, name, use and the value now. */
function TokenRow(props: { token: string; use: string; value: string }) {
  return (
    <tr>
      <td>
        <span
          class={styles.swatch}
          style={{ background: `${TOKEN_VAR_START}${props.token}${TOKEN_VAR_END}` }}
        />
      </td>
      <td>
        <code>
          {TOKEN_PREFIX}
          {props.token}
        </code>
      </td>
      <td>{props.use}</td>
      <td>
        <code>{props.value}</code>
      </td>
    </tr>
  );
}

/** The tables of the colour tokens by role (the generated `tokens.css` is the only source). */
export function Colors(props: { theme: () => string }) {
  const value = createTokenValue(props.theme);
  return (
    <For each={ROLES}>
      {([group, tokens]) => (
        <>
          <h3>{group}</h3>
          <table class={styles.tokens}>
            <thead>
              <tr>
                <For each={TOKEN_HEADS}>{(head) => <th>{head}</th>}</For>
              </tr>
            </thead>
            <tbody>
              <For each={tokens}>
                {([token, use]) => <TokenRow token={token} use={use} value={value()(token)} />}
              </For>
            </tbody>
          </table>
        </>
      )}
    </For>
  );
}
