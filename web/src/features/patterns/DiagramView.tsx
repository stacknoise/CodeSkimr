import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import {
  ARROW_ID,
  ARROW_URL,
  ARROW_REF,
  ARROW_SHAPE,
  ARROW_SIZE,
  ARROW_VIEW_BOX,
  BOX_HEIGHT,
  BOX_RADIUS,
  DIAGRAM_VIEW_BOX,
  HALF,
  SUB_OFFSET,
  TEXT_MIDDLE,
  TITLE_OFFSET,
} from "./consts";
import type { Lesson, LessonEdge, LessonNode, LessonStep } from "./types";
import styles from "./PatternsScreen.module.css";

function Marker() {
  return (
    <defs>
      <marker
        id={ARROW_ID}
        viewBox={ARROW_VIEW_BOX}
        refX={ARROW_REF.x}
        refY={ARROW_REF.y}
        markerWidth={ARROW_SIZE}
        markerHeight={ARROW_SIZE}
        orient="auto"
      >
        <path d={ARROW_SHAPE} class={styles.head} />
      </marker>
    </defs>
  );
}

function EdgeView(props: { edge: LessonEdge; on: boolean }) {
  return (
    <>
      <path
        d={props.edge.path}
        marker-end={ARROW_URL}
        class={cx(styles.arrow, props.on && styles.active)}
      />
      <Show when={props.edge.label}>
        {(label) => (
          <text x={label().x} y={label().y} text-anchor={TEXT_MIDDLE} class={styles.word}>
            {t(label().key)}
          </text>
        )}
      </Show>
    </>
  );
}

function NodeView(props: { node: LessonNode; on: boolean }) {
  const middle = () => props.node.x + props.node.w / HALF;
  return (
    <>
      <rect
        x={props.node.x}
        y={props.node.y}
        width={props.node.w}
        height={BOX_HEIGHT}
        rx={BOX_RADIUS}
        class={cx(styles.box, props.node.dashed && styles.dashed, props.on && styles.active)}
      />
      <text x={middle()} y={props.node.y + TITLE_OFFSET} text-anchor={TEXT_MIDDLE}>
        {props.node.title}
      </text>
      <text x={middle()} y={props.node.y + SUB_OFFSET} text-anchor={TEXT_MIDDLE} class={styles.sub}>
        {props.node.sub}
      </text>
    </>
  );
}

/** The diagram of a lesson: boxes and arrows; those the step is about are drawn in the accent
 * colour. The text of the boxes names classes of the example, so it is not translated. */
export function DiagramView(props: { lesson: Lesson; step: LessonStep }) {
  return (
    <svg
      class={styles.diagram}
      viewBox={DIAGRAM_VIEW_BOX}
      role="img"
      aria-label={t(I18N_KEYS.PATTERNS_DIAGRAM_LABEL)}
    >
      <Marker />
      <For each={props.lesson.diagram.edges}>
        {(edge) => <EdgeView edge={edge} on={props.step.edges.includes(edge.id)} />}
      </For>
      <For each={props.lesson.diagram.nodes}>
        {(node) => <NodeView node={node} on={props.step.nodes.includes(node.id)} />}
      </For>
    </svg>
  );
}
