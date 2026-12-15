import assert from 'node:assert/strict';
import test from 'node:test';
import { lastJson, median, readStream, score, scoreFiles, summarize, totalTokens } from './lib.mjs';

const PREFIX = 'mcp__codeskimr__';

test('readStream counts tool calls and takes the totals from the result line', () => {
  const lines = [
    { type: 'assistant', message: { content: [{ type: 'tool_use', name: 'Grep' }, { type: 'text', text: 'x' }] } },
    { type: 'assistant', message: { content: [{ type: 'tool_use', name: `${PREFIX}find_usages` }] } },
    { type: 'result', num_turns: 3, total_cost_usd: 0.5, duration_ms: 4000, result: 'done', usage: { input_tokens: 10, output_tokens: 5 } },
  ];
  const run = readStream(lines.map((l) => JSON.stringify(l)).join('\n') + '\nnot json', PREFIX);
  assert.equal(run.calls, 2);
  assert.equal(run.mcpCalls, 1);
  assert.equal(run.turns, 3);
  assert.equal(totalTokens(run.usage), 15);
  assert.equal(run.result, 'done');
});

test('lastJson takes the last line with an object and ignores broken ones', () => {
  assert.deepEqual(lastJson('text\n{"files": ["a"]}'), { files: ['a'] });
  assert.equal(lastJson('text\n{broken'), null);
  assert.equal(lastJson('no json at all'), null);
});

test('scoreFiles gives precision, recall and F1, and normalizes paths', () => {
  const s = scoreFiles({ files: ['./a', 'b', 'c'] }, ['a', 'b', 'd', 'e']);
  assert.ok(Math.abs(s.precision - 2 / 3) < 1e-9);
  assert.equal(s.recall, 0.5);
  assert.deepEqual(scoreFiles(null, ['a']), { precision: 0, recall: 0, f1: 0 });
});

test('a method task needs the method name too', () => {
  const task = { kind: 'method', expected: ['p'], expected_method: 'wrap' };
  assert.equal(score(task, { files: ['p'], method: 'wrap' }).f1, 1);
  assert.equal(score(task, { files: ['p'], method: 'other' }).f1, 0);
});

test('summarize takes medians per task and arm', () => {
  const rows = [
    { task: 't', arm: 'with', tokens: 10, calls: 1, seconds: 2, f1: 1 },
    { task: 't', arm: 'with', tokens: 30, calls: 3, seconds: 6, f1: 0.5 },
    { task: 't', arm: 'without', tokens: 100, calls: 9, seconds: 20, f1: 1 },
  ];
  const [with_, without] = summarize(rows);
  assert.equal(with_.tokens, 20);
  assert.equal(with_.f1, 0.75);
  assert.equal(without.runs, 1);
  assert.equal(median([]), 0);
});
