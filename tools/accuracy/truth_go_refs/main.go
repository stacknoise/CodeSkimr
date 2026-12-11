// Command truth_go_refs answers where each given Go declaration is used, read with go/types (the
// compiler's own attribution) and not with Tree-sitter. It is the reference tool of
// `tools/accuracy/measure.py go` (issue #1620): level 1 references of the Go pack are compared with it.
//
// Usage: truth_go_refs WORKSPACE SOURCE
// WORKSPACE is the full checkout (the module with its go.mod, dependencies come from the module
// cache), SOURCE the filtered copy that CodeSkimr scanned. Targets arrive on stdin as JSON
// [{"file":"a/b.go","line":12,"name":"Name"}]; the result on stdout is one list of [file, line] per
// target, the uses that lie in a file of SOURCE (the declaration itself is not a use).
package main

import (
	"encoding/json"
	"fmt"
	"go/token"
	"go/types"
	"os"
	"path/filepath"

	"golang.org/x/tools/go/packages"
)

const loadMode = packages.NeedName | packages.NeedFiles | packages.NeedSyntax | packages.NeedTypes |
	packages.NeedTypesInfo | packages.NeedImports | packages.NeedDeps

type target struct {
	File string `json:"file"`
	Line int    `json:"line"`
	Name string `json:"name"`
}

type place struct {
	File string
	Line int
}

func main() {
	if len(os.Args) != 3 {
		fmt.Fprintln(os.Stderr, "usage: truth_go_refs WORKSPACE SOURCE")
		os.Exit(2)
	}
	workspace, source := os.Args[1], os.Args[2]
	var targets []target
	if err := json.NewDecoder(os.Stdin).Decode(&targets); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	out := make([][][2]any, len(targets))
	seen := make([]map[place]bool, len(targets))
	for i := range seen {
		seen[i] = map[place]bool{}
		out[i] = [][2]any{}
	}
	// A file that a build constraint leaves out is not seen by one system alone (`command_win.go`).
	for _, goos := range []string{"linux", "windows", "darwin"} {
		if err := analyze(workspace, source, goos, targets, func(i int, p place) {
			if !seen[i][p] {
				seen[i][p] = true
				out[i] = append(out[i], [2]any{p.File, p.Line})
			}
		}); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(out); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

// origin maps an instantiated generic object back to its declaration.
func origin(obj types.Object) types.Object {
	switch o := obj.(type) {
	case *types.Var:
		return o.Origin()
	case *types.Func:
		return o.Origin()
	}
	return obj
}

// analyze type-checks the project for one operating system and reports every use of each target.
func analyze(workspace, source, goos string, targets []target, found func(int, place)) error {
	fset := token.NewFileSet()
	cfg := &packages.Config{Mode: loadMode, Dir: workspace, Fset: fset, Tests: false, Env: append(os.Environ(), "GOOS="+goos, "CGO_ENABLED=0")}
	roots, err := packages.Load(cfg, "./...")
	if err != nil {
		return err
	}
	absWorkspace, _ := filepath.Abs(workspace)
	defs, uses := collect(roots, locator(fset, absWorkspace, source))
	for i, t := range targets {
		if obj := defs[place{t.File, t.Line}][t.Name]; obj != nil {
			for _, p := range uses[origin(obj)] {
				found(i, p)
			}
		}
	}
	return nil
}

// locator turns a position into a path relative to the workspace and a line, and tells whether the
// file is one of the scanned copy.
func locator(fset *token.FileSet, workspace, source string) func(token.Pos) (string, int, bool) {
	return func(pos token.Pos) (string, int, bool) {
		p := fset.Position(pos)
		r, err := filepath.Rel(workspace, p.Filename)
		if err != nil {
			return "", 0, false
		}
		r = filepath.ToSlash(r)
		_, err = os.Stat(filepath.Join(source, r))
		return r, p.Line, err == nil
	}
}

// collect lists the declarations (by place and name) and the uses (by object) of the packages.
func collect(roots []*packages.Package, rel func(token.Pos) (string, int, bool)) (map[place]map[string]types.Object, map[types.Object][]place) {
	defs := map[place]map[string]types.Object{}
	uses := map[types.Object][]place{}
	for _, pkg := range roots {
		for id, obj := range pkg.TypesInfo.Defs {
			f, l, ok := rel(id.Pos())
			if !ok || obj == nil {
				continue
			}
			key := place{f, l}
			if defs[key] == nil {
				defs[key] = map[string]types.Object{}
			}
			defs[key][id.Name] = obj
		}
		for id, obj := range pkg.TypesInfo.Uses {
			if f, l, ok := rel(id.Pos()); ok {
				uses[origin(obj)] = append(uses[origin(obj)], place{f, l})
			}
		}
	}
	return defs, uses
}
