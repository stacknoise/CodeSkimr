import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach } from "vitest";
import { setLanguage } from "../shared/i18n/i18n";
import { openProject } from "../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "./commands";
import { PROJECT_ROW } from "./project-row";
import { resetStats } from "../features/stats/stats";
import { StatsScreen } from "../features/stats/StatsScreen";
import type { Overview } from "../features/stats/types";

/** An overview with nothing in it, which every tab of the statistics loads next to its own view. */
const OVERVIEW = {
  snapshot: 5,
  unused: { likely: 0, public: 0, approximate: 0, tests_hidden: 0, left_out: 0 },
  complexity: { limit: 10, over_limit: 0, histogram: [] },
} as unknown as Overview;

/** The one language of the project the tabs are opened for. */
const CSHARP = {
  language: "csharp",
  files: 1,
  loc: 10,
  symbols: 3,
  parse_micros: null,
  tier: "full",
} as const;

/** Starts every test of a file of the statistics with a fresh screen state and the English texts. */
export function useStatsSession(): void {
  useServerSession();
  beforeEach(() => {
    resetStats();
    openProject(1);
    setLanguage("en");
  });
}

/** Serves the project list, the overview and the given commands, opens the screen and presses the
 * tab with the given name. */
export async function openStatsTab(
  tab: RegExp,
  commands: Record<string, () => Response>,
): Promise<void> {
  serve({
    "projects.list": () => answer([{ ...PROJECT_ROW, languages: [CSHARP] }]),
    "stats.overview": () => answer(OVERVIEW),
    ...commands,
  });
  render(() => <StatsScreen />);
  fireEvent.click(await screen.findByRole("tab", { name: tab }));
}

/** The language the last call of the command `command` asked for. */
export function lastAskedLanguage(command: string): unknown {
  return fetchMock.mock.calls
    .filter(([path]) => path === `/api/v1/commands/${command}`)
    .map(([, init]) => JSON.parse((init as RequestInit).body as string).language)
    .at(-1);
}
export { answer, fetchMock } from "./commands";
