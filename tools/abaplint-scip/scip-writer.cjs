"use strict";
// Writes the parts of a SCIP index (scip.proto) that CodeSkimr reads, with no dependencies.
// Protobuf wire format: a field is a varint tag (number << 3 | wire type) and its value.

const WIRE_VARINT = 0;
const WIRE_LEN = 2;

function varint(value) {
  const bytes = [];
  let rest = value;
  while (rest > 0x7f) {
    bytes.push((rest & 0x7f) | 0x80);
    rest = Math.floor(rest / 128);
  }
  bytes.push(rest);
  return Buffer.from(bytes);
}

function tag(field, wire) {
  return varint(field * 8 + wire);
}

function lengthDelimited(field, payload) {
  return Buffer.concat([tag(field, WIRE_LEN), varint(payload.length), payload]);
}

function text(field, value) {
  return lengthDelimited(field, Buffer.from(value, "utf8"));
}

function number(field, value) {
  return Buffer.concat([tag(field, WIRE_VARINT), varint(value)]);
}

function packed(field, values) {
  return lengthDelimited(field, Buffer.concat(values.map(varint)));
}

const ROLE_DEFINITION = 1;
const ENCODING_UTF16 = 2;
const PROTOCOL_VERSION = 0;

/** One occurrence: `range` is [line, start, end] (zero-based), `role` 0 or ROLE_DEFINITION. */
function occurrence(range, symbol, role) {
  const parts = [packed(1, range), text(2, symbol)];
  if (role !== 0) {
    parts.push(number(3, role));
  }
  return Buffer.concat(parts);
}

function document(path, occurrences) {
  return Buffer.concat([
    text(1, path),
    ...occurrences.map((o) => lengthDelimited(2, occurrence(o.range, o.symbol, o.role))),
    text(4, "abap"),
    number(6, ENCODING_UTF16),
  ]);
}

/** The whole index: `documents` is a list of { path, occurrences }. */
function index(projectRoot, toolName, toolVersion, documents) {
  const tool = Buffer.concat([text(1, toolName), text(2, toolVersion)]);
  const metadata = Buffer.concat([
    number(1, PROTOCOL_VERSION),
    lengthDelimited(2, tool),
    text(3, projectRoot),
  ]);
  return Buffer.concat([
    lengthDelimited(1, metadata),
    ...documents.map((d) => lengthDelimited(2, document(d.path, d.occurrences))),
  ]);
}

module.exports = { index, varint, ROLE_DEFINITION };
