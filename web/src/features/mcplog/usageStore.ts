import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { ALL, COMMAND } from "./consts";
import type { McpStats, UsageFilter } from "./types";

/** The filter that lets every call pass. */
export const NO_USAGE_FILTER: UsageFilter = { client: ALL, tool: ALL, errorsOnly: false };

const [usage, setUsage] = createSignal<McpStats | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [filter, setFilter] = createSignal<UsageFilter>(NO_USAGE_FILTER);

/** The figures of the last read; `null` before the first answer. */
export const mcpUsage = usage;
/** The failure of the last read, `null` if it worked. */
export const mcpUsageFailure = failure;
/** What the filter above the figures asks for. */
export const usageFilter = filter;
export const setUsageFilter = setFilter;

/** The input of a read: the filter as the server takes it. */
function statsInput(): Record<string, unknown> {
  const asked = filter();
  return {
    ...(asked.client === ALL ? {} : { client: asked.client }),
    ...(asked.tool === ALL ? {} : { tool: asked.tool }),
    ...(asked.errorsOnly ? { errors_only: true } : {}),
  };
}

/** The number of the newest read; an older answer that comes late is dropped. */
let latestRead = 0;

/** Reads the figures of the calls that pass the filter. A failed read keeps the figures shown. */
export async function loadMcpUsage(signal?: AbortSignal): Promise<void> {
  const mine = ++latestRead;
  try {
    const answer = await runCommand<McpStats>(COMMAND.stats, statsInput(), signal);
    if (mine === latestRead) {
      setUsage(answer);
      setFailure(null);
    }
  } catch (error) {
    if (mine === latestRead) {
      setFailure(failed(error));
    }
  }
}

/** Forgets what was read (the tests of the screen). */
export function resetMcpUsage(): void {
  setUsage(null);
  setFailure(null);
  setFilter(NO_USAGE_FILTER);
}
