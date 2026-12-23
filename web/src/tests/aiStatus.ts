import type { AiStatus } from "../features/explain/aiSetup";

/** The status of an AI that is set up and ready, for the tests of the views that need one. */
export const READY_AI_STATUS: AiStatus = {
  enabled: true,
  provider: "anthropic",
  anthropic_model: "claude-sonnet-5-5",
  local_endpoint: "http://127.0.0.1:11434",
  local_model: "llama3.2",
  key_stored: true,
  ready: true,
  max_chars: 20000,
  cached_answers: 0,
  timeout_seconds: 60,
  max_output_tokens: 4096,
};
