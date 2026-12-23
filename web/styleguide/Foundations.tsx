import { For } from "solid-js";
import {
  FOUNDATION_TEXT,
  RADII,
  RADIUS_VAR,
  SECTIONS,
  SHADOW_VAR,
  SHADOWS,
  SPACE_VAR,
  SPACES,
  TOKEN_VAR_END,
} from "./consts";
import { Section } from "./Section";
import styles from "./Guide.module.css";

/** A bar as long as a step of the space scale. */
function SpaceStep(props: { px: number }) {
  return (
    <span>
      {props.px}
      <span class={styles.bar} style={{ width: `${SPACE_VAR}${props.px}${TOKEN_VAR_END}` }} />
    </span>
  );
}

/** A box with the radius or the shadow of one token. */
function Sample(props: { name: string; shadow?: boolean }) {
  const round = () => ({ "border-radius": `${RADIUS_VAR}${props.name}${TOKEN_VAR_END}` });
  const lift = () => ({ "box-shadow": `${SHADOW_VAR}${props.name}${TOKEN_VAR_END}` });
  return (
    <span class={styles.sample}>
      <span
        class={props.shadow ? styles.shadow : styles.radius}
        style={props.shadow ? lift() : round()}
      />
      {props.name}
    </span>
  );
}

/** A box that scrolls, to see the scroll bar of the theme. */
function ScrollSample() {
  const lines = () => Array.from({ length: FOUNDATION_TEXT.scrollLines }, (_, n) => n);
  return (
    <div class={styles.scrollSample} tabIndex={0}>
      <For each={lines()}>{() => <span>{FOUNDATION_TEXT.scroll}</span>}</For>
    </div>
  );
}

/** Type, space, radius and shadow: the values of `design/tokens.toml` that are no colours. */
export function Foundations() {
  return (
    <Section info={SECTIONS.foundations}>
      <div class={styles.col}>
        <span class={styles.sansText}>{FOUNDATION_TEXT.sans}</span>
        <span class={styles.monoText}>{FOUNDATION_TEXT.mono}</span>
        <div class={styles.row}>
          <For each={SPACES}>{(px) => <SpaceStep px={px} />}</For>
        </div>
        <div class={styles.row}>
          <For each={RADII}>{(name) => <Sample name={name} />}</For>
        </div>
        <div class={styles.row}>
          <For each={SHADOWS}>{(name) => <Sample name={name} shadow />}</For>
        </div>
        <ScrollSample />
      </div>
    </Section>
  );
}
