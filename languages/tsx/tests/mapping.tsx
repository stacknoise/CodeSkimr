// Fixture for the plain mappings of ADR 0160 in TSX. The expected values are in
// crates/adapters/parsing/tests/typescript_metrics.rs.

interface Row {
  id: number;
  name: string;
}

// A component that returns an object instead of markup is a plain mapping too.
export function props(row: Source, owner: Owner): Row {
  return { id: row.id, name: owner.name, ...owner.extra };
}

// An arrow function with an object body.
export const arrow = (row: Source): Row => ({ id: row.id, name: row.name });

// A text as argument of a call is not plain (names only).
export function textArgument(row: Source) {
  return { id: row.get("id"), name: row.name };
}

// Markup is no mapping.
export function view(row: Source) {
  return <span>{row.name}</span>;
}

// A branch is not plain.
export function branches(row: Source, flag: boolean) {
  return { id: flag ? 1 : 2, name: row.name };
}
