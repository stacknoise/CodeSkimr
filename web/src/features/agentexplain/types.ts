/** The counters of a project (`StateCountsOut`). */
export interface Counts {
  missing: number;
  outdated: number;
  current: number;
}

/** The answer of `explain_agents.settings_get` and `explain_agents.settings_set`. */
export interface AgentSetting {
  agent_write: string;
  values: string[];
  kept: number;
  counts: Counts | null;
}

/** The text of an agent for one symbol (`AgentTextOut`); plain text, never markup. */
export interface AgentText {
  text: string;
  change_note: string | null;
  client_name: string;
  revision: string | null;
  written: string;
  state: string;
}
