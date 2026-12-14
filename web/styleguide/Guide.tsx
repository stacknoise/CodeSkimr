import { createSignal, For } from "solid-js";
import { Button, PrimaryButton } from "../src/shared/ui/Button";
import { Colors } from "./Colors";
import { Buttons, Dropdowns, Inputs } from "./Controls";
import { Foundations } from "./Foundations";
import { Navigation, Panels, CodeColours } from "./Structure";
import { Badges, Tables } from "./Views";
import styles from "./Guide.module.css";

const THEMES = [
  ["hell", "Hell"],
  ["petrol", "Petrol"],
  ["dunkel", "Dunkel"],
] as const;
const NAV = [
  "colors",
  "foundations",
  "button",
  "select",
  "input",
  "table",
  "pill",
  "tabs",
  "panel",
  "code",
  "deviations",
  "checklist",
];

const DEVIATIONS: ReadonlyArray<readonly [string, string]> = [
  [
    "D1",
    "No shared text input; about 40 files style a raw input themselves (heights 30, 34, 36; radius card or badge instead of button).",
  ],
  ["D2", "Search fields above lists have no common width (480, 320, 280, 200 px)."],
  ["D3", "12 or more own .chip classes with different height, radius and padding."],
  ["D4", "--kind-interface is used as a highlight colour (usages/GraphView, usages/HitList)."],
  [
    "D5",
    "Different kinds share one colour in KIND_TONE (method and function, property and class, constant and interface, event and enum).",
  ],
  [
    "D6",
    "Several own .badge classes next to Pill (Level2Panel, RulesScreen, ScopePanel, BridgesScreen, Explain, Sequence, scan/Lists).",
  ],
  ["D7", "The ESLint rule against raw controls covers button and select, not input."],
  [
    "D8",
    "ToggleGroup is still used in 10 features although choices with more than one option become dropdowns.",
  ],
  ["D9", "NoticeBox has no look of its own; every screen styles it."],
  [
    "D10",
    "No shared table style: cell padding, head colour, row lines and left alignment of heads are drawn per screen (a bare table has centred heads). The guide's table uses a reference block in Guide.module.css.",
  ],
];

const CHECKLIST = [
  "Every button, dropdown, switch, tab, dialog and table comes from shared/; class only places.",
  "Tokens only; checked in Hell, Petrol and Dunkel.",
  'Tables sort, widen and are left aligned; the action column is headed "Actions".',
  'Path, file, folder as in design.md section 12; button texts without "…".',
  "Disabled things say why; texts in de and en.",
  "The PR names the rules of docs/design.md it touches.",
];

/** The style guide page: the shared components, as the app draws them. */
export function Guide() {
  const [theme, setTheme] = createSignal("petrol");
  const choose = (name: string) => {
    document.documentElement.setAttribute("data-theme", name);
    setTheme(name);
  };
  return (
    <>
      <header class={styles.top}>
        <h1>CodeSkimr UI style guide</h1>
        <div class={styles.themes} role="group" aria-label="Theme">
          <For each={THEMES}>
            {([id, label]) =>
              theme() === id ? (
                <PrimaryButton small onClick={() => choose(id)}>
                  {label}
                </PrimaryButton>
              ) : (
                <Button small onClick={() => choose(id)}>
                  {label}
                </Button>
              )
            }
          </For>
        </div>
        <nav class={styles.nav}>
          <For each={NAV}>{(id) => <a href={`#${id}`}>{id}</a>}</For>
        </nav>
      </header>
      <main class={styles.page}>
        <p class={styles.lead}>
          Every example is the real component of web/src/shared, drawn with the real style files, so
          a change to a component shows here at once. Rules: docs/design.md (ADR 0169, binding).
          Agents: read the component named in each section (data-component, data-import) and copy
          its usage.
        </p>
        <section id="colors" class={styles.el} data-rule="8">
          <h2>Colors</h2>
          <p class={styles.cap}>
            Values are read from the shown theme; the source is design/tokens.toml. Use the role,
            not the look.
          </p>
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
        <section id="deviations" class={styles.el}>
          <h2>Known deviations (2026-12-14, not changed)</h2>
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
          <h2>Checklist for a UI pull request</h2>
          <ol>
            <For each={CHECKLIST}>{(item) => <li>{item}</li>}</For>
          </ol>
        </section>
      </main>
    </>
  );
}
