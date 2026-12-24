/** The commands of the explanations that agents write (crates/screens/src/explain_agents.rs). The
 * ones that change something are commands of the UI: the server wants the proof of the page. */
export const COMMAND = {
  settings: "explain_agents.settings_get",
  settingsSet: "explain_agents.settings_set",
  text: "explain_agents.get",
  remove: "explain_agents.delete",
} as const;

/** The values of the setting `explain.agent_write`. */
export const AGENT_WRITE = { off: "off", on: "on" } as const;

/** The states of a text of an agent against the newest snapshot. */
export const TEXT_STATE = { current: "current", outdated: "outdated" } as const;

/** Separates the two counters in the line under the switch. */
export const COUNTS_SEPARATOR = " · ";
