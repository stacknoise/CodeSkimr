// Pure helpers of the agent A/B script: reading the stream of the claude CLI and scoring an answer.
// No I/O here, so that `node --test tools/agent-bench` can check them without a model.

export const TOKEN_FIELDS = ['input_tokens', 'cache_creation_input_tokens', 'cache_read_input_tokens', 'output_tokens'];

/** Reads the `stream-json` lines of one run: tool calls (all and of the MCP server), turns, tokens, cost, text. */
export function readStream(text, mcpPrefix) {
  const run = { tools: {}, calls: 0, mcpCalls: 0, turns: 0, usage: {}, costUsd: 0, durationMs: 0, result: '', error: false };
  for (const line of text.split('\n')) {
    const event = parseLine(line);
    if (event?.type === 'assistant') countTools(run, event, mcpPrefix);
    if (event?.type === 'result') readResult(run, event);
  }
  return run;
}

function parseLine(line) {
  try {
    return line.trim() ? JSON.parse(line) : null;
  } catch {
    return null;
  }
}

function countTools(run, event, mcpPrefix) {
  for (const block of event.message?.content ?? []) {
    if (block.type !== 'tool_use') continue;
    run.calls += 1;
    run.tools[block.name] = (run.tools[block.name] ?? 0) + 1;
    if (block.name.startsWith(mcpPrefix)) run.mcpCalls += 1;
  }
}

function readResult(run, event) {
  run.turns = event.num_turns ?? 0;
  run.usage = event.usage ?? {};
  run.costUsd = event.total_cost_usd ?? 0;
  run.durationMs = event.duration_ms ?? 0;
  run.result = typeof event.result === 'string' ? event.result : '';
  run.error = Boolean(event.is_error);
}

/** All tokens the model read and wrote, cache reads and writes included. */
export function totalTokens(usage) {
  return TOKEN_FIELDS.reduce((sum, field) => sum + (usage[field] ?? 0), 0);
}

/** The JSON object on the last line of the reply that starts with `{`, or null. */
export function lastJson(reply) {
  const lines = reply.trim().split('\n').reverse();
  for (const line of lines) {
    const start = line.indexOf('{');
    if (start < 0) continue;
    try {
      return JSON.parse(line.slice(start));
    } catch {
      return null;
    }
  }
  return null;
}

/** Precision, recall and F1 of a list of paths against the model solution. */
export function scoreFiles(answer, expected) {
  const got = new Set((answer?.files ?? []).map(normalizePath));
  const want = new Set(expected.map(normalizePath));
  const hits = [...got].filter((path) => want.has(path)).length;
  const precision = got.size ? hits / got.size : 0;
  const recall = want.size ? hits / want.size : 0;
  const f1 = precision + recall ? (2 * precision * recall) / (precision + recall) : 0;
  return { precision, recall, f1 };
}

/** Scores one answer by the kind of its task: `files` compares paths, `method` also needs the method name. */
export function score(task, answer) {
  const files = scoreFiles(answer, task.expected);
  if (task.kind !== 'method') return files;
  const methodOk = answer?.method === task.expected_method;
  return { ...files, f1: methodOk ? files.f1 : 0 };
}

function normalizePath(path) {
  return String(path).trim().replace(/^\.\//, '').replaceAll('\\', '/');
}

export function median(values) {
  if (!values.length) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/** One row per task and arm: medians of the measures and the mean F1. */
export function summarize(rows) {
  const groups = new Map();
  for (const row of rows) {
    const key = `${row.task}\t${row.arm}`;
    groups.set(key, [...(groups.get(key) ?? []), row]);
  }
  return [...groups.entries()].map(([key, group]) => {
    const [task, arm] = key.split('\t');
    return {
      task,
      arm,
      runs: group.length,
      tokens: median(group.map((r) => r.tokens)),
      calls: median(group.map((r) => r.calls)),
      seconds: median(group.map((r) => r.seconds)),
      f1: group.reduce((sum, r) => sum + r.f1, 0) / group.length,
    };
  });
}
