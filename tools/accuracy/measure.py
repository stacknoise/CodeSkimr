#!/usr/bin/env python3
"""Usage accuracy of `find_usages` per language against the tooling of the language (issue #134).

For one public corpus (`corpus/<language>/corpus.toml`) the script scans the pinned checkout with
`codeskimr scan`, picks symbols with a fixed seed, asks a reference tool of the language where
every symbol is used, and compares line by line with the references CodeSkimr stored.

    python3 tools/accuracy/measure.py python --samples 40 --seed 1 --codeskimr target/debug/codeskimr

Reference tools (`truth_<language>.*`): python = Jedi, typescript = the TypeScript language
service, rust = rust-analyzer over LSP `textDocument/references`, java = javac (`TruthJava.java`, the
compiler's own attribution through `com.sun.source`), go = `go/types` (`truth_go_refs`, the compiler's own attribution). None of them reads a SCIP index. The numbers per symbol: precision = our usages the tool confirms / our usages, recall =
tool usages we found / tool usages. A symbol counts as correct if both are 1 (exact).
"""
import argparse, fnmatch, hashlib, json, os, random, re, shutil, sqlite3, subprocess, sys, tempfile, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KINDS = {"class", "interface", "function", "method", "property", "constructor", "field", "struct", "enum", "enum_member"}


def checkout(lang, project):
    path = ROOT / "target/corpus" / project["language"] / project["commit"]
    if not (path / ".git").exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "clone", "-q", project["repository"], str(path)], check=True)
    subprocess.run(["git", "-C", str(path), "checkout", "-q", "-f", project["commit"]], check=True)
    return path


def filtered_copy(src, project, dst):
    skip = set(project.get("skip_folders", [])) | {".git"}
    exts = {"." + e for e in project["extensions"]}
    suffixes = tuple(project.get("skip_suffixes", []))
    # Manifests the resolver reads (`Cargo.toml` names the packages of a Rust workspace, issue #2164): without them
    # a crate of the project looks like a library and the measurement is lower than the product's.
    manifests = project.get("include_files", [])
    for file in src.rglob("*"):
        rel = file.relative_to(src)
        wanted = file.suffix in exts or any(fnmatch.fnmatch(file.name, pattern) for pattern in manifests)
        if file.is_file() and wanted and not set(rel.parts[:-1]) & skip and not file.name.endswith(suffixes):
            (dst / rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(file, dst / rel)


def scan(codeskimr, languages, source, data):
    done = subprocess.run([codeskimr, "--data-dir", str(data), "--languages", str(languages), "scan", str(source), "--json"],
                          capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"the scan failed (exit {done.returncode}): {codeskimr}\n{done.stderr[-3000:]}{done.stdout[-1000:]}")
    dbs = list(data.rglob("*.db")) + list(data.rglob("*.sqlite*"))
    if not dbs:
        sys.exit("no database found under " + str(data))
    return sqlite3.connect(max(dbs, key=lambda p: p.stat().st_size))


def ours(db, verified_only=False, certain_only=False, skipped=("import",)):
    snapshot = db.execute("select max(id) from snapshots").fetchone()[0]
    files = dict(db.execute("select id, path from files where snapshot_id=?", (snapshot,)))
    try:
        rows = db.execute("select id, file_id, kind, name, qualified_name, start_line, start_column, end_line, origin from symbols where snapshot_id=?", (snapshot,))
    except sqlite3.OperationalError:  # a database of a version before ADR 0055: every symbol is of level 1
        rows = db.execute("select id, file_id, kind, name, qualified_name, start_line, start_column, end_line, 'syntax' from symbols where snapshot_id=?", (snapshot,))
    symbols = {r[0]: r for r in rows}
    used, kinds = {}, {}
    for to, file, line, kind, verified, confidence in db.execute(
            "select to_symbol, file_id, start_line, kind, verified, confidence from snapshot_references where snapshot_id=?", (snapshot,)):
        if kind in skipped or (verified_only and not verified) or (certain_only and confidence != "certain"):
            continue
        key = (files[file].replace("\\", "/"), line + 1)
        used.setdefault(to, set()).add(key)
        kinds.setdefault((to, key), set()).add(kind)
    return files, symbols, used, kinds


# Language -> (section of reference_tools.toml, program of the indexer, key of the pinned version).
SCIP_INDEXERS = {"rust": ("rust_scip", "rust-analyzer", "rust_analyzer"),
                 "typescript": ("typescript_scip", "scip-typescript", "scip_typescript"),
                 "python": ("python_scip", "scip-python", "scip_python"),
                 "java": ("java_scip", "scip-java", "scip_java"),
                 "csharp": ("csharp_scip", "scip-dotnet", "scip_dotnet")}


def _varint(data, i):
    value = shift = 0
    while True:
        byte = data[i]; i += 1
        value |= (byte & 127) << shift; shift += 7
        if byte < 128:
            return value, i


def _fields(data):
    i = 0
    while i < len(data):
        key, i = _varint(data, i)
        if key & 7 == 0:
            _, i = _varint(data, i)
        elif key & 7 == 2:
            size, i = _varint(data, i)
            yield key >> 3, data[i:i + size]; i += size
        elif key & 7 in (1, 5):
            i += 8 if key & 7 == 1 else 4
        else:
            raise ValueError("not a SCIP index")


def uncovered_paths(source, index):
    """Scanned files that no document of the SCIP index names (Index.documents = field 2, Document.relative_path = field 1)."""
    documents = set()
    for field, body in _fields(Path(index).read_bytes()):
        if field == 2:
            documents.update(p.decode() for f, p in _fields(body) if f == 1)
    return {str(f.relative_to(source)).replace("\\", "/") for f in source.rglob("*") if f.is_file()} - documents


def check_reference_pins(lang):
    """Warns if the reference tool is not the one of the numbers in docs/accuracy.md (reference_tools.toml)."""
    pins = tomllib.loads((Path(__file__).parent / "reference_tools.toml").read_text()).get(SCIP_INDEXERS[lang][0], {})
    if lang == "python":
        found = subprocess.run([sys.executable, "-c", "import jedi;print(jedi.__version__)"], capture_output=True, text=True).stdout.strip()
        checks = [("jedi", found)]
    elif lang == "typescript":
        code = "console.log(require(process.env.TYPESCRIPT_MODULE||'typescript').version+' node '+process.version)"
        found = subprocess.run(["node", "-e", code], capture_output=True, text=True).stdout.split()
        checks = [("typescript", found[0] if found else ""), ("node", found[2].lstrip("v").split(".")[0] if len(found) > 2 else "")]
    else:
        return
    for key, value in checks:
        if key in pins and value != pins[key]:
            print(f"warning: {key} is '{value}', the numbers in docs/accuracy.md are for '{pins[key]}'", file=sys.stderr)


def import_level2(opt, db, source):
    """Maps the hand-made SCIP index onto the scanned database (tools/accuracy/import_scip) and reopens it; also returns the
    counters of the import."""
    section, program, key = SCIP_INDEXERS[opt.language]
    pin = tomllib.loads((Path(__file__).parent / "reference_tools.toml").read_text())[section][key]
    found = subprocess.run([opt.indexer or program, "--version"], capture_output=True, text=True).stdout.strip()
    if found != pin:
        print(f"warning: {program} is '{found}', the numbers in docs/accuracy.md are for '{pin}'", file=sys.stderr)
    config = tomllib.loads((ROOT / "config/default.toml").read_text())
    level2, max_file = config["level2"], config["scan"]["max_source_mb"] * 1024 * 1024
    dbfile = db.execute("pragma database_list").fetchone()[2]
    project_id = db.execute("select id from projects").fetchone()[0]
    scanned = db.execute("select count(*) from files where snapshot_id=(select max(id) from snapshots)").fetchone()[0]
    db.close()
    pack = tomllib.loads((ROOT / "languages" / opt.language / "language.toml").read_text())
    kinds = [f"{scip}={kind}" for scip, kind in pack["indexer"].get("symbol_kinds", {}).items()] if not opt.no_created else []
    done = subprocess.run([opt.import_scip, dbfile, str(project_id), opt.scip, str(level2["min_mapped"]), str(source),
                           str(level2["max_index_bytes"]), str(max_file), str(level2["max_created_symbols"]), pack["separator"], pack["indexer"].get("library_root", ""), *kinds],
                          capture_output=True, text=True)
    if done.returncode:
        sys.exit("import failed: " + done.stderr)
    stats = json.loads(done.stdout)
    print("import:", done.stdout.strip(), file=sys.stderr)
    cause = stats["by_cause"]
    if cause["skipped_namespace"] + cause["skipped_item"] != stats["outside_scan"]:
        print(f"warning: the split of outside_scan by cause ({cause['skipped_namespace']} + {cause['skipped_item']}) differs from the counter of the import ({stats['outside_scan']})", file=sys.stderr)
    uncovered = scanned - stats["files_replaced"]
    if uncovered < 0 or uncovered > opt.allow_uncovered:
        sys.exit(f"the index covers {stats['files_replaced']} of {scanned} scanned files (allowed to miss: {opt.allow_uncovered}): it does not belong to this corpus commit")
    if uncovered:
        names = sorted(uncovered_paths(source, opt.scip))
        print(f"warning: {uncovered} scanned files are not in the index (allowed by --allow-uncovered), their references are not counted: {', '.join(names)}", file=sys.stderr)
    check_reference_pins(opt.language)
    return sqlite3.connect(dbfile), stats


def by_origin(rows):
    """Precision and recall per origin of the symbol (ADR 0055): `syntax` is level 1, `index` is created by level 2."""
    found = {}
    for r in rows:
        o = found.setdefault(r["origin"], {"symbols": 0, "exact": 0, "tool": 0, "found": 0, "ours": 0})
        o["symbols"] += 1; o["exact"] += r["exact"]; o["tool"] += r["tool"]; o["found"] += r["both"]; o["ours"] += r["ours"]
    for o in found.values():
        o["precision"] = round(o["found"] / o["ours"], 3) if o["ours"] else None
        o["recall"] = round(o["found"] / o["tool"], 3) if o["tool"] else None
    return found


def without_symbol(stats):
    """The blind spot of the sample: uses of symbols that the index defines in the project but level 1 has no symbol for
    (types and variants that a macro generates, module paths). The sample is drawn from the symbols of level 1, so it cannot
    see them. `uses` is the in-scope part (the symbol lies in a file of the scan), `outside_scan` the uses of symbols that
    the index defines only in folders the scan skips (ADR 0061); `project_uses` is `mapped + unmapped` (the denominator of
    `level2.min_mapped`), `share_with_outside_scan` counts both against all of them. `by_cause` splits the uses that
    needed the file-root rule (`crate_root`, `module_file`), the uses outside the scan (`skipped_namespace`,
    `skipped_item`) and what stays unmapped (`other`); before ADR 0061 the first four were all unmapped (659 of 8805 on
    the Rust corpus). `None` without an index."""
    if stats is None:
        return None
    project = stats["mapped"] + stats["unmapped"]
    outside = stats["outside_scan"]
    total = project + outside
    return {"uses": stats["unmapped"], "outside_scan": outside, "project_uses": project,
            "share": round(stats["unmapped"] / project, 3) if project else None,
            "share_with_outside_scan": round((stats["unmapped"] + outside) / total, 3) if total else None,
            "by_cause": stats["by_cause"]}


# Kind of a symbol -> category of a declaration for TruthJava and TruthCSharp.
JAVA_CATEGORIES = {"class": "type", "interface": "type", "enum": "type", "struct": "type", "method": "method", "function": "method",
                   "constructor": "constructor", "field": "field", "enum_member": "field", "property": "field"}
JAVA_CATEGORIES_CSHARP = {**JAVA_CATEGORIES, "field": "member", "enum_member": "member", "property": "member"}


def java_inputs(src, tmp):
    """Classpath (pinned, checked downloads) and generated sources for the Java reference compiler."""
    config = tomllib.loads((Path(__file__).parent / "reference_tools.toml").read_text())["java"]
    cache = ROOT / "target/accuracy-cache"
    cache.mkdir(parents=True, exist_ok=True)
    jars = []
    for dep in config["dependencies"]:
        jar = cache / dep["sha256"][:16] / Path(dep["url"]).name
        if not jar.exists():
            jar.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run(["curl", "-fsSL", "-o", str(jar), dep["url"]], check=True)
        if hashlib.sha256(jar.read_bytes()).hexdigest() != dep["sha256"]:
            jar.unlink()
            sys.exit(f"checksum mismatch for {dep['url']}")
        jars.append(str(jar))
    generated = tmp / "generated"
    for file in (src / config["template_dir"]).rglob("*.java"):
        text = file.read_text(encoding="utf-8")
        for key, value in config["template_values"].items():
            text = text.replace(key, value)
        target = generated / file.relative_to(src / config["template_dir"])
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    return os.pathsep.join(jars), generated


def truth(lang, source, workspace, targets):
    """Reference tool: `targets` is a list of {file, line, column, name}; returns a list of sets of (file, line).
    `source` is the filtered copy that was scanned, `workspace` the full checkout (Rust needs its Cargo files)."""
    here = Path(__file__).parent
    cwd = None
    env = None
    stdin = json.dumps(targets)
    if lang == "python":
        cmd = [sys.executable, str(here / "truth_python.py"), str(source)]
    elif lang in ("typescript", "javascript"):
        cmd = ["node", str(here / "truth_typescript.js"), str(source)]
    elif lang == "rust":
        cmd = [sys.executable, str(here / "truth_rust.py"), str(workspace), str(source)]
    elif lang == "java":
        classpath, generated = java_inputs(workspace, source.parent)
        cmd = ["java", str(here / "TruthJava.java"), str(source), classpath, str(generated)]
        stdin = "".join(f"{t['file']}\t{t['line']}\t{t['name']}\t{JAVA_CATEGORIES[t['kind']]}\n" for t in targets)
    elif lang == "go":
        # `go run .` inside the tool's module; the project is type-checked from its own go.mod (dependencies from the module cache).
        cmd = ["go", "run", ".", str(Path(workspace).resolve()), str(source)]
        cwd = here / "truth_go_refs"
        env = {**os.environ, "GOTOOLCHAIN": "local", "GOFLAGS": "-mod=readonly"}  # the tool's own module is pinned by go.sum
    elif lang == "csharp":
        project = str(here / "truth_csharp")
        # Run in the throw-away folder of the measurement, never in the foreign checkout: the dotnet host reads a
        # `global.json` of the working folder (as crates/adapters/indexer/src/tools.rs avoids), and packages are restored
        # in locked mode (packages.lock.json).
        cmd = ["dotnet", "run", "--project", project, "-c", "Release", "--no-launch-profile", "-p:RestoreLockedMode=true",
               "--", str(Path(workspace).resolve()), str(source)]
        cwd = source.parent
        stdin = json.dumps([{**t, "category": JAVA_CATEGORIES_CSHARP[t["kind"]]} for t in targets])
    else:
        sys.exit(f"no reference tool for {lang} yet")
    done = subprocess.run(cmd, input=stdin, stdout=subprocess.PIPE, text=True, check=True, cwd=cwd, env=env)
    return [None if result is None else {(f, l) for f, l in result} for result in json.loads(done.stdout)]


def options():
    """The command line, checked for options that exclude each other."""
    args = argparse.ArgumentParser()
    args.add_argument("language")
    args.add_argument("--samples", type=int, default=150)
    args.add_argument("--seed", type=int, default=1)
    args.add_argument("--with-imports", action="store_true", help="count the import references too: a module is named by `use` paths and `mod` lines, which are all the references it has (use with --kinds module,namespace)")
    args.add_argument("--no-use-lines", action="store_true", help="leave the lines of Rust `use` declarations out of both sides: a product shows an import as an import, rust-analyzer lists it as a reference")
    args.add_argument("--kinds", metavar="KIND,KIND", help="draw symbols of these kinds instead of the usual ones (for example `module,namespace`: the file modules and `mod` items of Rust, ADR 0061); with --samples at least their number the draw is all of them")
    args.add_argument("--codeskimr", default=str(ROOT / "target/debug/codeskimr"))
    args.add_argument("--languages", default=str(ROOT / "languages"), help="language packs that belong to the binary")
    args.add_argument("--json", action="store_true")
    args.add_argument("--scip", help="SCIP index made by hand (`rust-analyzer scip`); mapped onto the scan with tools/accuracy/import_scip, without the consent flow of level 2")
    args.add_argument("--allow-uncovered", type=lambda v: int(v) if int(v) >= 0 else sys.exit("--allow-uncovered must not be negative"), default=0, help="scanned files that the index may leave out (the indexer reads only what the tsconfig includes)")
    args.add_argument("--workspace", help="checkout prepared by hand for the reference tool instead of the corpus checkout (C#: restored, in the target framework of the container)")
    args.add_argument("--indexer", help="program that made the --scip index, for the version check (default: the usual name)")
    args.add_argument("--import-scip", default=str(ROOT / "target/debug/codeskimr_import_scip"), help="the measuring tool of --scip")
    args.add_argument("--no-created", action="store_true", help="--scip without the symbols that level 2 creates (ADR 0055): the state before it")
    args.add_argument("--symbols", metavar="FILE", help="draw exactly the symbols that the `--json` output FILE names (qualified names of its rows) instead of a random sample, so that two versions of the scanner are measured on the same list; symbols the scanner does not have are skipped")
    args.add_argument("--no-overrides", action="store_true", help="leave out the links of a method to the method it overrides (no compiler counts them as uses)")
    args.add_argument("--certain-only", action="store_true", help="count only references with confidence certain (blueprint 17.2: precision of certain)")
    args.add_argument("--receiver-forms", action="store_true", help="count our wrong uses (not in the answer of the reference tool) by the form of the receiver in front of the name on that line (issue #145)")
    args.add_argument("--verified-only", action="store_true", help="count only references that level 2 produced (verified)")
    args.add_argument("--level2-run", action="store_true", help="level 2 through the real way: `level2 confirm` and `scan` with the indexer started by the runner (tools/accuracy/level2_run.py); needs the indexer of the language and its toolchain on the PATH or in --tools-bin")
    args.add_argument("--tools-bin", default=str(ROOT / "target/accuracy-tools/bin"), help="folder put in front of the PATH of the run (indexers)")
    args.add_argument("--set", action="append", default=[], metavar="KEY=VALUE", help="--set of codeskimr for the level 2 scan (--level2-run), for example level2.max_memory_mb=8192")
    opt = args.parse_args()
    if opt.level2_run:
        opt.verified_only = True
        if opt.scip:
            sys.exit("--level2-run and --scip exclude each other")
    if opt.scip and not opt.verified_only:
        sys.exit("--scip needs --verified-only: without it level 1 and level 2 references are counted together")
    if opt.scip and opt.language not in SCIP_INDEXERS:
        sys.exit("--scip is only prepared for rust, typescript, python, java and csharp")
    return opt


def measure(opt):
    """Scans the corpus, draws the symbols and asks the reference tool.
    Returns (picked, targets, sets, symbols, used, kinds, import_stats, run_report)."""
    project = tomllib.loads((ROOT / "corpus" / opt.language / "corpus.toml").read_text())["project"]
    src = checkout(opt.language, project)
    # The database is closed before the folder goes (Windows cannot delete an open file); a file that a process of the scan
    # still holds is not worth failing the measurement for.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        tmp = Path(tmp)
        (tmp / "src").mkdir()
        filtered_copy(src, project, tmp / "src")
        run_report = None
        if opt.level2_run:
            import level2_run
            copy, data, run_report = level2_run.run(opt.language, project, src, tmp, opt)
            dbs = list(data.rglob("*.db"))
            db = sqlite3.connect(max(dbs, key=lambda p: p.stat().st_size))
            opt.workspace = opt.workspace or (str(copy) if opt.language == "csharp" else None)
        else:
            db = scan(opt.codeskimr, opt.languages, tmp / "src", tmp / "data")
        import_stats = None
        if opt.scip:
            db, import_stats = import_level2(opt, db, tmp / "src")
        skipped = (() if opt.with_imports else ("import",)) + (("override",) if opt.no_overrides else ())
        files, symbols, used, kinds = ours(db, opt.verified_only, opt.certain_only, skipped)
        # Drawn by qualified name so that two versions of the scanner see the same symbols.
        kinds_drawn = set(opt.kinds.split(",")) if opt.kinds else KINDS
        pool = sorted((s[4], i) for i, s in symbols.items() if s[2] in kinds_drawn and not s[3].startswith("_"))
        if opt.symbols:
            wanted = {row["symbol"] for row in json.loads(Path(opt.symbols).read_text())["rows"]}
            picked = [i for name, i in pool if name in wanted]
        else:
            rng = random.Random(opt.seed)
            picked = [i for _, i in rng.sample(pool, min(opt.samples, len(pool)))]
        targets = [{"file": files[symbols[i][1]].replace("\\", "/"), "line": symbols[i][5] + 1, "column": symbols[i][6], "end_line": symbols[i][7] + 1, "origin": symbols[i][8], "name": symbols[i][3], "kind": symbols[i][2]} for i in picked]
        db.close()
        sets = truth(opt.language, tmp / "src", Path(opt.workspace) if opt.workspace else src, targets)
        # A target for which the reference tool cannot say where the symbol is declared (a crate root has no `mod` line)
        # answers `null`: it is left out of the measurement, not counted as a miss.
        sets, used = apply_no_use_lines(opt, tmp / "src", sets, used)
        kept = [n for n, answer in enumerate(sets) if answer is not None]
        picked, targets, sets = [picked[n] for n in kept], [targets[n] for n in kept], [sets[n] for n in kept]
        forms = receiver_forms(tmp / "src", picked, targets, sets, used) if opt.receiver_forms else None
    return picked, targets, sets, symbols, used, kinds, import_stats, run_report, forms


def receiver_form(text, name):
    """What stands in front of `name` on the line `text`: the form of its receiver (a coarse reading of the text, no parser)."""
    forms = set()
    for m in re.finditer(r"(?<![\w$])" + re.escape(name) + r"(?![\w$])", text):
        before = text[:m.start()].rstrip()
        if before.endswith("?."):
            before = before[:-2]
        elif before.endswith("."):
            before = before[:-1]
        else:
            forms.add("bare name (no receiver)")
            continue
        if before.endswith(")"):
            forms.add("call result `f(..).x`")
        elif before.endswith("]"):
            forms.add("index or array `a[i].x`")
        else:
            chain = re.search(r"[\w$.?!]+$", before)
            word = chain.group(0) if chain else ""
            head = re.split(r"[.?!]+", word)[0] if word else ""
            if word in ("this", "self", "cls"):
                forms.add("own `this.x`")
            elif head in ("this", "self", "cls"):
                forms.add("field of this `this.f.x`")
            elif "." in word.replace("?", ""):
                forms.add("member chain `a.b.x`")
            elif word[:1].isupper():
                forms.add("type or namespace `T.x`")
            elif word:
                forms.add("variable or parameter `v.x`")
            else:
                forms.add("other")
    return sorted(forms) or ["name not on the line"]


def receiver_forms(source, picked, targets, sets, used):
    """Our wrong uses by the form of the receiver (issue #145): {form: number of wrong uses}. A line with the name in two forms counts for both."""
    counts, cache = {}, {}
    for i, t, real in zip(picked, targets, sets):
        real = {x for x in real if x != (t["file"], t["line"])}
        for file, line in used.get(i, set()) - real:
            if file not in cache:
                cache[file] = (Path(source) / file).read_text(encoding="utf-8", errors="replace").splitlines()
            lines = cache[file]
            text = lines[line - 1] if 0 < line <= len(lines) else ""
            for form in receiver_form(text, t["name"]):
                counts[form] = counts.get(form, 0) + 1
    return dict(sorted(counts.items(), key=lambda x: -x[1]))


def use_lines(source, file, cache={}):
    """The line numbers of the `use` declarations of a Rust file (a declaration may span several lines)."""
    key = (str(source), file)
    if key not in cache:
        found, inside = set(), False
        for number, text in enumerate((Path(source) / file).read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            line = text.split("//")[0].strip()
            if not inside and (line.startswith("use ") or (line.startswith("pub") and " use " in line.split("{")[0] + " ")):
                inside = True
            if inside:
                found.add(number)
                inside = not line.endswith(";")
        cache[key] = found
    return cache[key]


def without_use_lines(source, places):
    """`places` (file, line) without the lines of `use` declarations: CodeSkimr shows an import as an import, not as a use."""
    return {(file, line) for file, line in places if not (file.endswith(".rs") and line in use_lines(source, file))}


def apply_no_use_lines(opt, source, sets, used):
    """`sets` (the answers of the reference tool) and `used` (ours) without the lines of `use` declarations if the option asks."""
    if not opt.no_use_lines:
        return sets, used
    sets = [None if answer is None else without_use_lines(source, answer) for answer in sets]
    return sets, {to: without_use_lines(source, places) for to, places in used.items()}


def compare(picked, targets, sets, symbols, used, kinds):
    """Our uses against the uses of the reference tool, per symbol: (rows, exact, tp, fp, fn, wrong_kinds)."""
    rows, exact, tp, fp, fn = [], 0, 0, 0, 0
    wrong_kinds = {}
    for i, t, real in zip(picked, targets, sets):
        mine = used.get(i, set())
        real = {x for x in real if x != (t["file"], t["line"])}
        hit = mine & real
        ok = mine == real
        exact += ok
        tp += len(hit); fp += len(mine - real); fn += len(real - mine)
        for key in mine - real:
            for kind in kinds.get((i, key), ()):
                wrong_kinds[kind] = wrong_kinds.get(kind, 0) + 1
        rows.append({"symbol": symbols[i][4], "kind": symbols[i][2], "origin": symbols[i][8], "ours": len(mine), "tool": len(real), "both": len(hit), "exact": ok,
                     "wrong": sorted(mine - real)[:5], "missed": sorted(real - mine)[:5]})
    return rows, exact, tp, fp, fn, wrong_kinds


def summarize(opt, rows, counts, import_stats, run_report):
    """The summary of a measurement: rates, tool silence and the numbers per kind."""
    exact, tp, fp, fn, wrong_kinds = counts
    by_kind = {}
    for r in rows:
        k = by_kind.setdefault(r["kind"], {"symbols": 0, "exact": 0, "tool": 0, "found": 0, "ours": 0})
        k["symbols"] += 1; k["exact"] += r["exact"]; k["tool"] += r["tool"]; k["found"] += r["both"]; k["ours"] += r["ours"]
    n = len(rows)
    # Symbols for which the reference tool finds no use at all but we do: the tool may be blind to them (Jedi does not
    # follow `self.x` to a field declared in the class body), so their lines say nothing about our precision.
    blind = [r for r in rows if r["tool"] == 0 and r["ours"] > 0]
    judged = [r for r in rows if r not in blind]
    judged_ours = sum(r["ours"] for r in judged)
    summary = {"language": opt.language, "samples": n, "exact": exact, "exact_rate": round(exact / n, 3) if n else None,
               "precision": round(tp / (tp + fp), 3) if tp + fp else None, "recall": round(tp / (tp + fn), 3) if tp + fn else None,
               "usages_ours": tp + fp, "usages_tool": tp + fn, "wrong_by_our_kind": dict(sorted(wrong_kinds.items(), key=lambda x: -x[1])),
               "precision_where_tool_answers": round(sum(r["both"] for r in judged) / judged_ours, 3) if judged_ours else None,
               "tool_silent": {"symbols": len(blind), "usages_ours": sum(r["ours"] for r in blind)},
               "without_level1_symbol": without_symbol(import_stats),
               "by_origin": by_origin(rows),
               "level2_run": run_report, "verified_only": opt.verified_only, "certain_only": opt.certain_only, "no_overrides": opt.no_overrides, "by_kind": by_kind}
    return summary


def main():
    opt = options()
    picked, targets, sets, symbols, used, kinds, import_stats, run_report, forms = measure(opt)
    rows, *counts = compare(picked, targets, sets, symbols, used, kinds)
    summary = summarize(opt, rows, counts, import_stats, run_report)
    if forms is not None:
        summary["wrong_by_receiver_form"] = forms
    if opt.json:
        print(json.dumps({"summary": summary, "rows": rows}, indent=1))
    else:
        for r in rows:
            print(f"{'ok ' if r['exact'] else 'BAD'} ours={r['ours']:3} tool={r['tool']:3} both={r['both']:3}  {r['symbol']}")
        print(summary)


if __name__ == "__main__":
    main()
