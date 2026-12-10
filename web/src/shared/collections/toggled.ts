/** A copy of the set with the value in it when `on` is true and without it otherwise. */
export function withMember<T>(set: ReadonlySet<T>, value: T, on: boolean): Set<T> {
  const next = new Set(set);
  if (on) next.add(value);
  else next.delete(value);
  return next;
}
