// Fixture for the plain mappings of ADR 0160. The expected values are in
// crates/adapters/parsing/tests/typescript_metrics.rs.

interface Row {
  id: number;
  name: string;
}

// Names, fields, a method call with names and a spread.
export function read(row: Source, owner: Owner): Row {
  return {
    id: row.get(0),
    name: owner.name,
    ...owner.extra,
  };
}

// Shorthand members only.
export function shorthand(id: number, name: string): Row {
  return { id, name };
}

// An arrow function that returns an object literal.
export const arrow = (row: Source): Row => ({ id: row.id, name: row.name });

// A method.
export class Mapper {
  convert(row: Source): Row {
    return { id: row.id, name: row.name };
  }
}

// A call with a working argument is not plain.
export function computes(row: Source): Row {
  return { id: row.get(compute(1)), name: row.name };
}

// A branch is not plain.
export function branches(row: Source, flag: boolean): Row {
  return { id: flag ? 1 : 2, name: row.name };
}

// A statement before the value is not plain.
export function lets(row: Source): Row {
  const id = row.id;
  return { id, name: row.name };
}

// Arithmetic is not plain.
export const arithmetic = (row: Source) => ({ id: row.id + 1 });

// No object literal at all.
export function sum(a: number, b: number): number {
  return a + b;
}

// A nested object is not plain.
export function nested(row: Source) {
  return { inner: { id: row.id } };
}

// A text as argument of a call is not plain (names only).
export function textArgument(row: Source) {
  return { id: row.get("id"), name: row.name };
}
