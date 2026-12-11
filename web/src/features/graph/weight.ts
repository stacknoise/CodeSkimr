/** The links in the order they are drawn: the lightest first, so that a link with a higher weight
 * (more dependencies) lies over one with a lower weight. Equal weights keep their order. */
export function byWeight<T extends { count: number }>(links: readonly T[]): T[] {
  return [...links].sort((a, b) => a.count - b.count);
}
