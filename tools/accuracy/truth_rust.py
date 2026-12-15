#!/usr/bin/env python3
"""Reference answers for Rust from rust-analyzer over LSP `textDocument/references`.

    truth_rust.py <workspace> <source-root>   (targets as JSON on stdin)

`workspace` is the full checkout (rust-analyzer needs `Cargo.toml` and the dependencies), `source-root`
is the filtered copy that CodeSkimr scanned. Targets carry paths relative to both. Prints per target the
list of [file, line] of the uses that lie inside the filtered copy. This does not read the SCIP index
that CodeSkimr uses for level 2: the answers come from the language server alone (ADR 0033, decision 14).
"""
import json, os, re, subprocess, sys, time
from pathlib import Path
from urllib.parse import unquote, urlparse
from urllib.request import url2pathname

START_TIMEOUT_SECONDS = 1800
REQUEST_TIMEOUT_SECONDS = 120
LOOKAHEAD_LINES = 8


class Lsp:
    def __init__(self, root):
        self.proc = subprocess.Popen(["rust-analyzer"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.DEVNULL, cwd=root)
        self.next_id, self.pending = 1, []
        self.quiescent = False

    def send(self, message):
        body = json.dumps({"jsonrpc": "2.0", **message}).encode()
        self.proc.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
        self.proc.stdin.flush()

    def read(self):
        length = 0
        while True:
            line = self.proc.stdout.readline()
            if not line:
                raise EOFError("rust-analyzer closed the connection")
            if line in (b"\r\n", b"\n"):
                break
            if line.lower().startswith(b"content-length:"):
                length = int(line.split(b":")[1])
        return json.loads(self.proc.stdout.read(length))

    def handle(self, message):
        """Answer requests of the server and note its status; returns the message if it is a response."""
        if "method" in message and "id" in message:
            result = [{}] if message["method"] == "workspace/configuration" else None
            self.send({"id": message["id"], "result": result})
        elif message.get("method") == "experimental/serverStatus":
            self.quiescent = bool(message["params"].get("quiescent")) and message["params"].get("health") != "error"
        return message if "method" not in message else None

    def request(self, method, params):
        request_id = self.next_id
        self.next_id += 1
        self.send({"id": request_id, "method": method, "params": params})
        while True:
            reply = self.handle(self.read())
            if reply is not None and reply.get("id") == request_id:
                return reply.get("result")

    def wait_quiescent(self):
        deadline = time.time() + START_TIMEOUT_SECONDS
        while not self.quiescent:
            if time.time() > deadline:
                raise TimeoutError("rust-analyzer did not finish loading")
            self.handle(self.read())


def name_position(lines, target):
    """Line and column of the declared name: the declaration may start above it (attributes, `pub`)."""
    pattern = re.compile(r"(?<![A-Za-z0-9_])" + re.escape(target["name"]) + r"(?![A-Za-z0-9_])")
    for index in range(target["line"] - 1, min(len(lines), target["line"] - 1 + LOOKAHEAD_LINES)):
        found = pattern.search(lines[index], target["column"] if index == target["line"] - 1 else 0)
        if found:
            return index, found.start()
    return None


MODULE_KINDS = ("module", "namespace")


def mod_declaration(lines, name, first_line=0):
    """Line and column of `name` in the first `mod name;` or `mod name {` at or below `first_line`, else None."""
    pattern = re.compile(r"(?<![A-Za-z0-9_])mod\s+(" + re.escape(name) + r")(?![A-Za-z0-9_])")
    for index in range(first_line, len(lines)):
        found = pattern.search(lines[index])
        if found:
            return index, found.start(1)
    return None


def declaring_files(file):
    """The files that may hold `mod name;` for the module that the file `file` is: the module file of its folder
    (`mod.rs`, `lib.rs`, `main.rs`) or the file of the same name beside the folder (`a.rs` for `a/b.rs`)."""
    folder = file.parent.parent if file.name == "mod.rs" else file.parent
    return [folder / "mod.rs", folder.with_suffix(".rs"), folder / "lib.rs", folder / "main.rs"]


def module_position(workspace, target):
    """Where rust-analyzer is asked for the references of a module: the name in its `mod` item (an inline module is
    declared at its own line), or for a file module the name in the `mod name;` line of the file that declares it.
    Returns (path, line, column) or None for a symbol without such a line (a crate root, `lib.rs`, `main.rs`)."""
    path = workspace / target["file"]
    lines = path.read_text(encoding="utf-8").splitlines()
    inline = mod_declaration(lines, target["name"], target["line"] - 1)
    if target["kind"] == "namespace":
        # The `mod x;` item of a file module has the uses of that module's own symbol (ADR 0061, level 2 maps them
        # there); only a module with a body (`mod x { ... }`) is a symbol of its own.
        if inline and inline[0] <= target["end_line"] - 1 and not re.match(r"\s*;", lines[inline[0]][inline[1] + len(target["name"]):]):
            return path, *inline
        return None
    if path.name in ("lib.rs", "main.rs"):
        return None
    name = path.parent.name if path.name == "mod.rs" else path.stem
    for parent in declaring_files(path):
        if parent.is_file() and parent != path:
            found = mod_declaration(parent.read_text(encoding="utf-8").splitlines(), name)
            if found:
                return parent, *found
    return None


def uri_path(uri):
    """Local path of a `file:` URI: percent escapes decoded, a Windows drive (`file:///c%3A/x`) handled."""
    parsed = urlparse(uri)
    path = unquote(parsed.path)
    if re.match(r"^/[A-Za-z]:", path):
        path = url2pathname(parsed.path)
    return Path(path).resolve()


def utf16(text, column):
    return len(text[:column].encode("utf-16-le")) // 2


def start(workspace):
    """Starts rust-analyzer on the workspace and waits until it is quiet."""
    lsp = Lsp(workspace)
    lsp.send({"id": 0, "method": "initialize", "params": {
        "processId": os.getpid(), "rootUri": workspace.as_uri(),
        "capabilities": {"experimental": {"serverStatusNotification": True},
                         "window": {"workDoneProgress": True}},
        "initializationOptions": {"cargo": {"buildScripts": {"enable": False}}, "procMacro": {"enable": False},
                                  "checkOnSave": False, "files": {"watcher": "server"}}}})
    while lsp.read().get("id") != 0:
        pass
    lsp.send({"method": "initialized", "params": {}})
    lsp.wait_quiescent()
    return lsp


def uses_of(lsp, workspace, source, target, opened):
    """The (file, line) pairs that refer to the target, as rust-analyzer finds them."""
    path = workspace / target["file"]
    if target["kind"] in MODULE_KINDS:
        located = module_position(workspace, target)
        if located is None:
            print(f"ra: {target['name']}: no `mod` line", file=sys.stderr)
            return None
        path, *position = located
        position = tuple(position)
    else:
        position = name_position(path.read_text(encoding="utf-8").splitlines(), target)
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    if position is None:
        print(f"ra: {target['name']}: name not found", file=sys.stderr)
        return set()
    if path not in opened:
        lsp.send({"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": path.as_uri(), "languageId": "rust", "version": 1, "text": text}}})
        opened.add(path)
    line, column = position
    result = lsp.request("textDocument/references", {
        "textDocument": {"uri": path.as_uri()},
        "position": {"line": line, "character": utf16(lines[line], column)},
        # The `mod x;` line names the module in the file that declares it and is one of the places the module is
        # shown at (it is a use of the file symbol); for the other symbols the declaration is no use.
        "context": {"includeDeclaration": target["kind"] in MODULE_KINDS}}) or []
    uses = set()
    at_name = {"line": line, "character": utf16(lines[line], column)}
    for ref in result:
        # A macro call that generates the symbol reports its own name token as a use (the generated
        # code refers to the token that spells the name): that is the declaration, not a use (ADR 0055).
        if target.get("origin") == "index" and ref["range"]["start"] == at_name and uri_path(ref["uri"]) == path.resolve():
            continue
        file = uri_path(ref["uri"])
        if file.is_relative_to(workspace) and (source / file.relative_to(workspace)).exists():
            uses.add((str(file.relative_to(workspace)).replace("\\", "/"), ref["range"]["start"]["line"] + 1))
    return uses


def main():
    workspace, source = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    targets = json.load(sys.stdin)
    lsp = start(workspace)
    opened = set()
    found = [uses_of(lsp, workspace, source, target, opened) for target in targets]
    out = [None if uses is None else sorted(uses) for uses in found]
    print(json.dumps(out))
    lsp.proc.kill()


main()
