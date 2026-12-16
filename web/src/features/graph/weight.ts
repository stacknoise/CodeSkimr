/** The links in the order they are drawn: the lightest first, so that a link with a higher weight
 * (more dependencies) lies over one with a lower weight. Equal weights keep their order. */
export function byWeight<T extends { count: number }>(links: readonly T[]): T[] {
  return [...links].sort((a, b) => a.count - b.count);
}

/** Like `byWeight`, but the breaks of the layering come last, so that a violation is never hidden under a heavier
 * strand. */
export function byWeightViolationsLast<T extends { count: number; violation: boolean }>(
  links: readonly T[],
): T[] {
  return [...links].sort((a, b) => Number(a.violation) - Number(b.violation) || a.count - b.count);
}
