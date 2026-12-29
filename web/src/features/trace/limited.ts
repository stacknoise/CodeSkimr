import { SETTLED_FAILED, SETTLED_OK } from "./consts";

/** Runs `read` for every item with at most `limit` calls in flight; the result of each item stands at
 * its own place, a failed call is a rejected result and does not stop the others. */
export async function settledLimited<T, R>(
  items: readonly T[],
  limit: number,
  read: (item: T) => Promise<R>,
): Promise<PromiseSettledResult<R>[]> {
  const results: PromiseSettledResult<R>[] = [];
  let next = 0;
  const worker = async (): Promise<void> => {
    while (next < items.length) {
      const at = next;
      next += 1;
      const item = items[at] as T;
      results[at] = await Promise.resolve()
        .then(() => read(item))
        .then(
          (value): PromiseSettledResult<R> => ({ status: SETTLED_OK, value }),
          (reason: unknown): PromiseSettledResult<R> => ({ status: SETTLED_FAILED, reason }),
        );
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker));
  return results;
}
