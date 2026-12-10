// Wording rule of the manual (decision of Anton 2026-12-05): the manual describes the product for its users.
// It holds no test, hand test, acceptance or release-candidate remarks and no requests to the reader to try or report something, and no references to decision records (ADR).
// Such notes belong in docs/acceptance/ or in issues. A line that must keep a flagged term ends with `<!-- wording-ok -->`.
export const EXEMPT = "<!-- wording-ok -->";

export const FORBIDDEN = [
  { name: "release candidate", pattern: /\brc[.\s-]?\d+\b|release candidates?\s+v?\d|\brelease candidate\b.*\b(test|hand)/i },
  { name: "hand test", pattern: /\bhand[\s-]?tests?\b|\bhandtests?\b|\bAbnahme (durch|von Antons)\b|\babgenommen\b|\bformally accepted\b|\bacceptance (test|report|list)\b/i },
  { name: "test request", pattern: /bitte (testen|prüfen) sie|please (test|try out)\b|noch nicht (geprüft|getestet) (in|mit)|not yet (checked|tested) (in|with)/i },
  { name: "call for feedback", pattern: /sagen sie uns bescheid|tell us if|let us know if/i },
  { name: "decision record", pattern: /\bADR[\s-]?\d+\b/ },
  { name: "open item", pattern: /\b(TODO|FIXME|TBD)\b/ },
];

/** The findings of one chapter text: `{ line, rule, text }` per forbidden term; fenced code and exempt lines are skipped. */
export function findForbidden(text) {
  const findings = [];
  let fenced = false;
  text.split("\n").forEach((line, index) => {
    if (line.trimStart().startsWith("```")) fenced = !fenced;
    if (fenced || line.includes(EXEMPT)) return;
    for (const rule of FORBIDDEN) {
      if (rule.pattern.test(line)) findings.push({ line: index + 1, rule: rule.name, text: line.slice(0, 80) });
    }
  });
  return findings;
}
