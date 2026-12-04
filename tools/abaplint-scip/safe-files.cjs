"use strict";
// Reads a file of the project only if it is a normal file that lies below the project folder
// after links are resolved, and only up to a size limit.

const fs = require("node:fs");
const path = require("node:path");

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

module.exports = { checkName, resolveFile, readProjectFile };
