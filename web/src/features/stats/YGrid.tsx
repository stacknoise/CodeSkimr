import { For } from "solid-js";
import { TEXT_ANCHOR } from "./consts";

/** The horizontal grid lines of a chart with the value of every line to the left of it. `class` is
 * the grid line of the chart's own stylesheet. */
export function YGrid(props: {
  ticks: readonly number[];
  y: (value: number) => number;
  left: number;
  right: number;
  labelX: number;
  class: string | undefined;
}) {
  return (
    <For each={props.ticks}>
      {(tick) => (
        <>
          <line
            class={props.class}
            x1={props.left}
            x2={props.right}
            y1={props.y(tick)}
            y2={props.y(tick)}
          />
          <text x={props.labelX} y={props.y(tick)} text-anchor={TEXT_ANCHOR.end}>
            {tick}
          </text>
        </>
      )}
    </For>
  );
}
