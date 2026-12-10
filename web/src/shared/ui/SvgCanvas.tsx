import type { JSX } from "solid-js";

/** The separator of the four numbers of a view box. */
const VIEW_BOX_SEPARATOR = " ";
/** The corner of every picture that is drawn in units of its own size. */
const ORIGIN = 0;

/** The frame of a picture that is drawn in layout units: an SVG as big as its units, so that the
 * picture scrolls in its box instead of shrinking. */
export function SvgCanvas(props: {
  class?: string | undefined;
  width: number;
  height: number;
  label: string;
  children: JSX.Element;
}): JSX.Element {
  return (
    <svg
      class={props.class}
      viewBox={[ORIGIN, ORIGIN, props.width, props.height].join(VIEW_BOX_SEPARATOR)}
      width={props.width}
      height={props.height}
      aria-label={props.label}
    >
      {props.children}
    </svg>
  );
}
