// Wording rule of the manual (decision of Anton 2026-12-05): the manual describes the product for its users.
// It holds no test, hand test, acceptance or release-candidate remarks and no requests to the reader to try or report something.
// Such notes belong in docs/acceptance/ or in issues.
export const FORBIDDEN = [
  { name: "release candidate", pattern: /\brc\.?\s?\d+\b|release candidates?|\bRCs?\b/i },
  { name: "hand test", pattern: /hand\s?tests?|handtest|manual test|Abnahme|abgenommen|acceptance|formally accepted/i },
  { name: "test request", pattern: /bitte (testen|prüfen) sie|please (test|try)|noch nicht (geprüft|getestet|bestätigt)|not yet (checked|tested|confirmed|verified)/i },
  { name: "call for feedback", pattern: /sagen sie uns bescheid|tell us if|let us know if/i },
  { name: "open item", pattern: /\b(TODO|FIXME|TBD)\b/ },
];

/** The findings of one chapter text: `{ line, rule, text }` for each forbidden term. */
export function findForbidden(text) {
  const findings = [];
  text.split("\n").forEach((text, index) => {
    for (const rule of FORBIDDEN) {
      if (rule.pattern.test(text)) findings.push({ line: index + 1, rule: rule.name, text: text.slice(0, 80) });
    }
  });
  return findings;
}
