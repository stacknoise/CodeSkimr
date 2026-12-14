import { For } from "solid-js";
import { Section } from "./Section";
import styles from "./Guide.module.css";

const SPACES = [4, 6, 8, 10, 12, 16, 24, 32] as const;
const RADII = ["badge", "button", "card", "panel", "dialog"] as const;
const SHADOWS = ["dialog", "popup", "drawer"] as const;

/** Type, space, radius and shadow: the values of `design/tokens.toml` that are no colours. */
export function Foundations() {
  return (
    <Section
      id="foundations"
      title="Foundations"
      component="design/tokens.toml"
      importPath="shared/theme/tokens.css"
      rule="8, 10"
      spec={[
        ["Text", "Inter 13 px; small text 12 px; chips and badges 11 to 12 px"],
        ["Code and names", "JetBrains Mono, no ligatures"],
        [
          "Space",
          "4, 6, 8, 10, 12, 16, 24, 32 only. Between cards 16, inside a card 12, label to control 6, groups of a card 24 apart, parts of a group 8",
        ],
        ["Radius", "badge 4, button 6, card 8, panel 10, dialog 14"],
      ]}
      donts={[
        "Use a space off the scale (5, 14, 20 px), a radius of your own, or a shadow with its own value (tests spacing.test.ts, shadows.test.ts).",
      ]}
    >
      <div class={styles.col}>
        <span style={{ font: "13px var(--font-sans)" }}>Inter 13 px: text, labels, buttons</span>
        <span style={{ font: "12px var(--font-mono)" }}>
          JetBrains Mono 12 px: Namespace.Module.Class.method
        </span>
        <div>
          <For each={SPACES}>
            {(px) => (
              <>
                {px} <span class={styles.bar} style={{ width: `var(--space-${px})` }} />{" "}
              </>
            )}
          </For>
        </div>
        <div>
          <For each={RADII}>
            {(name) => (
              <>
                <span class={styles.radius} style={{ "border-radius": `var(--radius-${name})` }} />{" "}
                {name}{" "}
              </>
            )}
          </For>
        </div>
        <div>
          <For each={SHADOWS}>
            {(name) => (
              <>
                <span class={styles.shadow} style={{ "box-shadow": `var(--shadow-${name})` }} />{" "}
                --shadow-{name}{" "}
              </>
            )}
          </For>
        </div>
      </div>
    </Section>
  );
}
