import { useEmptyText } from "../src/shared/table/emptyText";
import { createSignal, For } from "solid-js";
import { Button, PrimaryButton } from "../src/shared/ui/Button";
import { Colors } from "./Colors";
import { Buttons, Dropdowns, Inputs } from "./Controls";
import { Foundations } from "./Foundations";
import { Navigation, Panels, CodeColours } from "./Structure";
import { Badges, Tables } from "./Views";
import {
  ANCHOR,
  CHECKLIST,
  CHECKLIST_TITLE,
  COLORS_NOTE,
  COLORS_RULE,
  COLORS_TITLE,
  DEVIATIONS,
  DEVIATIONS_TITLE,
  NAV,
  PAGE_LEAD,
  PAGE_TITLE,
  THEME_ATTRIBUTE,
  THEME_LABEL,
  THEME_START,
  THEMES,
} from "./consts";
import styles from "./Guide.module.css";

/** The buttons that switch the theme; the one that is shown is the main action. */
function ThemeSwitch(props: { theme: () => string; onChoose: (id: string) => void }) {
  return (
    <div class={styles.themes} role="group" aria-label={THEME_LABEL}>
      <For each={THEMES}>
        {([id, label]) =>
          props.theme() === id ? (
            <PrimaryButton small onClick={() => props.onChoose(id)}>
              {label}
            </PrimaryButton>
          ) : (
            <Button small onClick={() => props.onChoose(id)}>
              {label}
            </Button>
          )
        }
      </For>
    </div>
  );
}

/** The two lists at the end: what is known to differ and what a pull request checks. */
function Closing() {
  return (
    <>
      <section id="deviations" class={styles.el}>
        <h2>{DEVIATIONS_TITLE}</h2>
        <table class={styles.spec}>
          <tbody>
            <For each={DEVIATIONS}>
              {([id, text]) => (
                <tr>
                  <th>{id}</th>
                  <td>{text}</td>
                </tr>
              )}
            </For>
          </tbody>
        </table>
      </section>
      <section id="checklist" class={styles.el}>
        <h2>{CHECKLIST_TITLE}</h2>
        <ol>
          <For each={CHECKLIST}>{(item) => <li>{item}</li>}</For>
        </ol>
      </section>
    </>
  );
}

/** The style guide page: the shared components, as the app draws them. */
export function Guide() {
  useEmptyText();
  const [theme, setTheme] = createSignal(THEME_START);
  const choose = (name: string) => {
    document.documentElement.setAttribute(THEME_ATTRIBUTE, name);
    setTheme(name);
  };
  return (
    <>
      <header class={styles.top}>
        <h1>{PAGE_TITLE}</h1>
        <ThemeSwitch theme={theme} onChoose={choose} />
        <nav class={styles.nav}>
          <For each={NAV}>{(id) => <a href={`${ANCHOR}${id}`}>{id}</a>}</For>
        </nav>
      </header>
      <main class={styles.page}>
        <p class={styles.lead}>{PAGE_LEAD}</p>
        <section id="colors" class={styles.el} data-rule={COLORS_RULE}>
          <h2>{COLORS_TITLE}</h2>
          <p class={styles.cap}>{COLORS_NOTE}</p>
          <Colors theme={theme} />
        </section>
        <Foundations />
        <Buttons />
        <Dropdowns />
        <Inputs />
        <Tables />
        <Badges />
        <Navigation />
        <Panels />
        <CodeColours />
        <Closing />
      </main>
    </>
  );
}
