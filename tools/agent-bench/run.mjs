#!/usr/bin/env node
// A/B test of an agent with and without the CodeSkimr MCP server (ADR 0239). Not part of the program and no CI job.
// It needs the `claude` CLI, signed in (or ANTHROPIC_API_KEY set), network access to the public corpus and a
// built `codeskimr` binary. Usage: see README.md.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, appendFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { lastJson, readStream, score, summarize, totalTokens } from './lib.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const MCP_NAME = 'codeskimr';
const MCP_PREFIX = `mcp__${MCP_NAME}__`;
const BUILT_IN_TOOLS = 'Read,Grep,Glob';
const ARMS = ['without', 'with'];
const MS_PER_SECOND = 1000;
const LIST_TIMEOUT_MS = 20000;
const DEFAULTS = { model: 'sonnet', runs: 3, maxTurns: 40, timeoutS: 900, out: join(HERE, 'out') };

function parseArgs(argv) {
  const options = { ...DEFAULTS, hint: false, tasks: null };
  for (let i = 0; i < argv.length; i += 1) {
    const key = argv[i];
    if (key === '--hint') options.hint = true;
    else if (key === '--binary') options.binary = resolve(argv[++i]);
    else if (key === '--corpus') options.corpus = resolve(argv[++i]);
    else if (key === '--model') options.model = argv[++i];
    else if (key === '--runs') options.runs = Number(argv[++i]);
    else if (key === '--max-turns') options.maxTurns = Number(argv[++i]);
    else if (key === '--tasks') options.tasks = argv[++i].split(',');
    else if (key === '--out') options.out = resolve(argv[++i]);
    else throw new Error(`unknown option ${key}`);
  }
  if (!options.binary) throw new Error('--binary <path of codeskimr> is required');
  return options;
}

function sh(command, args, options = {}) {
  const done = spawnSync(command, args, { encoding: 'utf8', maxBuffer: 1 << 28, ...options });
  if (done.status !== 0 && !options.allowFailure) {
    throw new Error(`${command} ${args.join(' ')} failed: ${done.stderr || done.error}`);
  }
  return done;
}

/** The public corpus at the commit of the task file, cut down to the folder the tasks look at. */
function prepareCorpus(spec, options) {
  const clone = options.corpus ?? join(options.out, 'corpus-clone');
  if (!existsSync(clone)) {
    mkdirSync(dirname(clone), { recursive: true });
    sh('git', ['clone', '--quiet', spec.repository, clone]);
  }
  sh('git', ['-C', clone, 'checkout', '--quiet', spec.commit]);
  return join(clone, spec.keep);
}

/** A fresh working folder per run, scanned once before the agent starts (the scan is setup, not measured). */
function prepareRun(task, spec, sourceDir, options) {
  const root = mkdtempSync(join(tmpdir(), 'agent-bench-'));
  const work = join(root, 'work');
  cpSync(sourceDir, join(work, spec.keep), { recursive: true });
  const env = { ...process.env, CODESKIMR_DATA_DIR: join(root, 'data') };
  sh(options.binary, ['scan', work], { env });
  if (task.patch) applyPatch(work, task.patch);
  return { root, work, env };
}

function applyPatch(work, patch) {
  const file = join(work, patch.path);
  const text = readFileSync(file, 'utf8');
  if (!text.includes(patch.from)) throw new Error(`patch does not apply to ${patch.path}`);
  writeFileSync(file, text.replace(patch.from, patch.to));
}

/** Size of the answer to `tools/list`: every client reads it once per session before it asks anything. */
function toolsListSize(run, options) {
  const requests = [
    { jsonrpc: '2.0', id: 1, method: 'initialize', params: { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'agent-bench', version: '1' } } },
    { jsonrpc: '2.0', method: 'notifications/initialized' },
    { jsonrpc: '2.0', id: 2, method: 'tools/list', params: {} },
  ];
  const input = `${requests.map((r) => JSON.stringify(r)).join('\n')}\n`;
  const done = sh(options.binary, ['mcp', '--project', run.work], { env: run.env, input, timeout: LIST_TIMEOUT_MS });
  const reply = done.stdout.split('\n').map((line) => line.trim()).find((line) => line.includes('"id":2'));
  const tools = JSON.parse(reply).result.tools;
  return { tools: tools.length, chars: reply.length };
}

function claudeArgs(arm, prompt, run, options) {
  const args = ['-p', prompt, '--output-format', 'stream-json', '--verbose', '--model', options.model];
  args.push('--max-turns', String(options.maxTurns), '--no-session-persistence');
  const tools = arm === 'with' ? `${BUILT_IN_TOOLS},${MCP_PREFIX}*` : BUILT_IN_TOOLS;
  args.push('--allowedTools', tools, '--permission-mode', 'dontAsk', '--strict-mcp-config');
  if (arm === 'with') {
    const config = {
      mcpServers: { [MCP_NAME]: { command: options.binary, args: ['mcp', '--project', run.work], env: { CODESKIMR_DATA_DIR: run.env.CODESKIMR_DATA_DIR } } },
    };
    const file = join(run.root, 'mcp.json');
    writeFileSync(file, JSON.stringify(config));
    args.push('--mcp-config', file);
  }
  if (options.hint && arm === 'with') {
    args.push('--append-system-prompt', 'The MCP server codeskimr knows the symbols and usages of this code. Prefer it to reading files.');
  }
  return args;
}

function runOnce(task, spec, arm, sourceDir, options) {
  const run = prepareRun(task, spec, sourceDir, options);
  const prompt = `${task.prompt}\n\n${spec.answer_rule}`;
  const started = Date.now();
  const done = sh('claude', claudeArgs(arm, prompt, run, options), {
    cwd: run.work,
    allowFailure: true,
    timeout: options.timeoutS * MS_PER_SECOND,
  });
  const seconds = (Date.now() - started) / MS_PER_SECOND;
  rmSync(run.root, { recursive: true, force: true });
  const stream = readStream(done.stdout ?? '', MCP_PREFIX);
  const scored = score(task, lastJson(stream.result));
  return {
    task: task.id,
    arm,
    seconds,
    tokens: totalTokens(stream.usage),
    outputTokens: stream.usage.output_tokens ?? 0,
    calls: stream.calls,
    mcpCalls: stream.mcpCalls,
    turns: stream.turns,
    costUsd: stream.costUsd,
    error: stream.error || done.status !== 0,
    tools: stream.tools,
    ...scored,
  };
}

function table(rows) {
  const head = '| Task | Arm | Runs | Tokens (median) | Calls (median) | Seconds (median) | F1 (mean) |\n|---|---|---|---|---|---|---|';
  const body = summarize(rows).map((r) => `| ${r.task} | ${r.arm} | ${r.runs} | ${Math.round(r.tokens)} | ${r.calls} | ${r.seconds.toFixed(1)} | ${r.f1.toFixed(2)} |`);
  return [head, ...body].join('\n');
}

function main() {
  const options = parseArgs(process.argv.slice(2));
  const { corpus, tasks, answer_rule: answerRule } = JSON.parse(readFileSync(join(HERE, 'tasks.json'), 'utf8'));
  const spec = { ...corpus, answer_rule: answerRule };
  const sourceDir = prepareCorpus(corpus, options);
  mkdirSync(options.out, { recursive: true });
  const log = join(options.out, 'results.jsonl');
  const rows = [];
  const probe = prepareRun(tasks[0], spec, sourceDir, options);
  const listSize = toolsListSize(probe, options);
  rmSync(probe.root, { recursive: true, force: true });
  writeFileSync(join(options.out, 'tools-list.json'), JSON.stringify(listSize));
  console.error(`tools/list: ${listSize.tools} tools, ${listSize.chars} characters`);
  for (let n = 0; n < options.runs; n += 1) {
    for (const task of tasks.filter((t) => !options.tasks || options.tasks.includes(t.id))) {
      // Alternate which arm goes first, so that a warm cache or a slow minute does not favour one side.
      for (const arm of n % 2 ? [...ARMS].reverse() : ARMS) {
        const row = runOnce(task, spec, arm, sourceDir, options);
        rows.push(row);
        appendFileSync(log, `${JSON.stringify(row)}\n`);
        console.error(`${task.id} ${arm} run ${n + 1}: ${row.tokens} tokens, ${row.calls} calls, F1 ${row.f1.toFixed(2)}`);
      }
    }
  }
  const report = table(rows);
  writeFileSync(join(options.out, 'summary.md'), `${report}\n`);
  console.log(report);
}

main();
