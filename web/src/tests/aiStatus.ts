import type { AiStatus } from "../features/explain/aiSetup";

/** An AI that is set up and ready, as `explain_ai.status` says it. */
export const STATUS: AiStatus = {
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
