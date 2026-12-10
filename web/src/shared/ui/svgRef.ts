import { URL_REF } from "./consts";

/** The reference to the SVG element with `id`, as an attribute like `marker-end` wants it. */
export function svgRef(id: string): string {
  return `${URL_REF.open}${id}${URL_REF.close}`;
}
