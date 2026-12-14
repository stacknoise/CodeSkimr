#!/usr/bin/env node
"use strict";
// Level 2 indexer for ABAP (ADR 0180): reads the files that CodeSkimr names, lets abaplint
// resolve them and writes a SCIP index. It runs no project code, starts no process and opens no
// connection. Usage: node abaplint-scip.cjs --project <dir> --files <list> --output <file>
// `<list>` holds one project-relative path per line. Not covered: function modules (their
// calls stay unresolved), events, `TYPES` outside classes and interfaces, local variables.

const fs = require("node:fs");
const path = require("node:path");

const TOOL_NAME = "abaplint-scip";
const TOOL_VERSION = "1";
const SCHEME = "scip-abap abapgit abapgit v1 ";
const MAX_FILE_BYTES = 8 * 1024 * 1024;
const MAX_TOTAL_BYTES = 512 * 1024 * 1024;
const MAX_FILES = 200000;
const CONFIG_FILE = "abaplint.json";
const MAX_CONFIG_BYTES = 1024 * 1024;
const PROJECT_ROOT_URI = "file:///project";
const OBJECT_TYPES = ["Class", "Interface", "Program", "FunctionGroup"];
const REFERENCE_TYPES = new Set(["Object", "Method", "Read From", "Write To", "Type", "Form"]);
const IMPLEMENTATION = "Method Implementation";
const MAIN_SUFFIXES = [".clas.abap", ".intf.abap", ".prog.abap"];

// ---- protobuf writer (SCIP) ----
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

// ---- reading files of the project ----
// Reads a file of the project only if it is a normal file that lies below the project folder
// after links are resolved, and only up to a size limit.


/** `name` must be relative, with `/` only and without `..` or `:`. */
function checkName(name) {
  if (path.isAbsolute(name) || name.split("/").includes("..") || /[\\:]/.test(name)) {
    throw new Error(`path outside the project: ${name}`);
  }
}

/** The resolved path of a normal file below `root` (`root` is already resolved), else an error. */
function resolveFile(root, name, limit) {
  checkName(name);
  let real;
  try {
    real = fs.realpathSync(path.join(root, name));
  } catch {
    throw new Error(`cannot read: ${name}`);
  }
  if (!real.startsWith(root + path.sep)) throw new Error(`path outside the project: ${name}`);
  const stat = fs.statSync(real);
  if (!stat.isFile()) throw new Error(`not a file: ${name}`);
  if (stat.size > limit) throw new Error(`file too large: ${name}`);
  return { real, size: stat.size };
}

function readProjectFile(root, name, limit) {
  const { real } = resolveFile(root, name, limit);
  return fs.readFileSync(real, "utf8");
}

// ---- the indexer ----
function usage(message) {
  process.stderr.write(`${message}\nusage: abaplint-scip --project <dir> --files <list> --output <file>\n`);
  process.exit(2);
}

function parseArguments(argv) {
  const given = {};
  for (let at = 0; at < argv.length; at += 2) {
    const name = argv[at];
    if (!["--project", "--files", "--output"].includes(name) || at + 1 >= argv.length) {
      usage(`unknown or incomplete argument ${name}`);
    }
    given[name.slice(2)] = argv[at + 1];
  }
  for (const key of ["project", "files", "output"]) {
    if (!given[key]) usage(`missing --${key}`);
  }
  return given;
}

/** The files to read: relative, with `/`, below the project, as the list names them. */
function listedFiles(root, listPath) {
  const names = fs.readFileSync(listPath, "utf8").split("\n").map((l) => l.trim()).filter(Boolean);
  if (names.length > MAX_FILES) throw new Error("too many files");
  const files = [];
  let total = 0;
  for (const name of names) {
    const { real, size } = resolveFile(root, name, MAX_FILE_BYTES);
    total += size;
    if (total > MAX_TOTAL_BYTES) throw new Error("input too large");
    files.push({ name, text: fs.readFileSync(real, "utf8") });
  }
  return files;
}

/** Only the SAP release of `abaplint.json` is read, nothing else of it. */
function configOf(core, root) {
  let version = core.defaultVersion;
  try {
    const wanted = JSON.parse(readProjectFile(root, CONFIG_FILE, MAX_CONFIG_BYTES))?.syntax?.version;
    if (typeof wanted === "string" && Object.values(core.Version).includes(wanted)) {
      version = wanted;
    }
  } catch {
    // no file or not readable: the default release
  }
  return core.Config.getDefault(version);
}

const keyOf = (identifier) =>
  `${identifier.getFilename()}:${identifier.getStart().getRow()}:${identifier.getStart().getCol()}`;

/** `not_cloud/zcl_x.clas.abap` is the main file of the global object `zcl_x`. */
function descriptorsOf(file) {
  const folders = path.posix.dirname(file) === "." ? [] : path.posix.dirname(file).split("/");
  const base = path.posix.basename(file);
  const isMain = MAIN_SUFFIXES.some((suffix) => base.endsWith(suffix));
  const object = base.split(".")[0];
  return { folders, extra: isMain ? [] : [object] };
}

function symbolText(file, owner, name, suffix) {
  const { folders, extra } = descriptorsOf(file);
  const parts = [...folders, ...extra].map((p) => `${p}/`).join("");
  const head = owner ? `${owner}#` : "";
  return `${SCHEME}${parts}${head}${name}${suffix}`;
}

/** The text of an identifier as written in its file, which is the name level 1 gives it. */
function writtenName(lines, identifier) {
  const line = lines.get(identifier.getFilename())?.[identifier.getStart().getRow() - 1] ?? "";
  return line.slice(identifier.getStart().getCol() - 1, identifier.getEnd().getCol() - 1);
}

function register(index, identifier, owner, kind, declared = true) {
  const { defs, lines } = index;
  if (!identifier?.getStart || !lines.has(identifier.getFilename())) return;
  const name = writtenName(lines, identifier);
  if (!name || name.includes("~")) return;
  const file = identifier.getFilename();
  const suffix = { class: "#", method: "().", attribute: ".", form: "().", type: "#" }[kind];
  const ownerName = owner ? writtenName(lines, owner) : "";
  defs.set(keyOf(identifier), { identifier, kind, declared, symbol: symbolText(file, ownerName, name, suffix) });
}

/**
 * What level 1 has a symbol for, at the place where it has it: a class or interface at its
 * definition, a method of an interface at its declaration but a method of a class at its
 * implementation (`declared` is false: the definition is written where the implementation is
 * found), a constant at its declaration. Instance and static attributes are no symbols of level 1,
 * so the index does not define them and a use of one is dropped as a use of something unknown.
 */
function registerClass(defs, lines, definition) {
  const index = { defs, lines };
  const owner = definition.getIdentifier?.() ?? definition;
  register(index, owner, null, "class");
  const ofInterface = definition.constructor.name.includes("Interface");
  for (const method of definition.getMethodDefinitions?.()?.getAll?.() ?? []) {
    register(index, method, owner, "method", ofInterface);
  }
  const attributes = definition.getAttributes?.();
  for (const constant of attributes?.getConstants?.() ?? []) {
    register(index, constant, owner, "attribute");
  }
  // Instance and static attributes are fields at level 1 (ADR 0204), `TYPES` are type aliases.
  for (const field of [...(attributes?.getInstance?.() ?? []), ...(attributes?.getStatic?.() ?? [])]) {
    register(index, field.getIdentifier?.() ?? field, owner, "attribute");
  }
  for (const type of (attributes?.getTypes?.()?.getAll?.() ?? []).map((t) => t.type ?? t.getIdentifier?.() ?? t)) {
    register(index, type, owner, "type");
  }
}

function collectScope(defs, lines, node) {
  const data = node.getData();
  for (const definition of [...Object.values(data.cdefs), ...Object.values(data.idefs)]) {
    registerClass(defs, lines, definition);
  }
  for (const form of Object.values(data.forms)) register({ defs, lines }, form, null, "form");
  for (const child of node.getChildren()) collectScope(defs, lines, child);
}

function occurrencesOf(node, defs, byFile) {
  for (const reference of node.getData().references) {
    const implementation = reference.referenceType === IMPLEMENTATION;
    if (!(implementation || REFERENCE_TYPES.has(reference.referenceType)) || !reference.resolved) continue;
    const target = defs.get(keyOf(reference.resolved));
    const at = reference.position;
    if (!target || at.getStart().getRow() !== at.getEnd().getRow()) continue;
    // The implementation of a method of a class is its definition; one of an interface is not.
    if (implementation && target.kind === "method" && !target.declared) {
      add(byFile, at.getFilename(), at, target.symbol, ROLE_DEFINITION);
    } else {
      // An implementation of an interface method (`zif_x~m`) is a use of the interface method:
      // level 1 stores it as an override at the same place.
      add(byFile, at.getFilename(), at, target.symbol, 0);
    }
  }
  for (const child of node.getChildren()) occurrencesOf(child, defs, byFile);
}

function add(byFile, file, identifier, symbol, role) {
  const row = identifier.getStart().getRow() - 1;
  const range = [row, identifier.getStart().getCol() - 1, identifier.getEnd().getCol() - 1];
  const list = byFile.get(file) ?? new Map();
  const key = `${range.join(",")}|${symbol}`;
  list.set(key, { range, symbol, role: Math.max(role, list.get(key)?.role ?? 0) });
  byFile.set(file, list);
}

function analyse(core, files, root) {
  const registry = new core.Registry(configOf(core, root));
  const lines = new Map();
  for (const file of files) {
    registry.addFile(new core.MemoryFile(file.name, file.text));
    lines.set(file.name, file.text.split("\n"));
  }
  registry.parse();
  const defs = new Map();
  const runs = [];
  for (const object of registry.getObjects()) {
    if (!OBJECT_TYPES.includes(object.constructor.name)) continue;
    try {
      const run = new core.SyntaxLogic(registry, object).run();
      collectScope(defs, lines, run.spaghetti.getTop());
      runs.push(run);
    } catch (error) {
      process.stderr.write(`skipped ${object.getName()}: ${error.message}\n`);
    }
  }
  const byFile = new Map();
  for (const definition of defs.values()) {
    if (definition.kind === "method" && !definition.declared) continue;
    add(byFile, definition.identifier.getFilename(), definition.identifier, definition.symbol, ROLE_DEFINITION);
  }
  for (const run of runs) occurrencesOf(run.spaghetti.getTop(), defs, byFile);
  return byFile;
}

function main() {
  const { project, files: listPath, output } = parseArguments(process.argv.slice(2));
  const root = fs.realpathSync(project);
  // `@abaplint/core` is found through NODE_PATH, which CodeSkimr sets from the tool check.
  const core = require("@abaplint/core");
  const byFile = analyse(core, listedFiles(root, listPath), root);
  const documents = [...byFile.keys()].sort().map((name) => ({
    path: name,
    occurrences: [...byFile.get(name).values()].sort(
      (a, b) => a.range[0] - b.range[0] || a.range[1] - b.range[1] || a.role - b.role,
    ),
  }));
  // `wx`: the index is a new file; an existing file or link at that place is an error.
  fs.writeFileSync(output, index(PROJECT_ROOT_URI, TOOL_NAME, `${TOOL_VERSION}+abaplint-${core.Registry.abaplintVersion()}`, documents), { flag: "wx" });
}

module.exports = { index, varint, ROLE_DEFINITION, readProjectFile };

if (require.main === module) {
  try {
    main();
  } catch (error) {
    process.stderr.write(`${error.message}\n`);
    process.exit(1);
  }
}
