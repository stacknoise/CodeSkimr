// Command truth_go lists the declarations of a Go project as JSON lines, read with the Go
// standard library (go/parser, go/ast) and not with Tree-sitter. It is the independent count of
// `corpus/go` (ADR 0207): the counts of the Go pack are compared with it by kind, file and name.
//
// Usage: truth_go [-skip NAME]... [-skip-suffix SUFFIX]... ROOT
// One line per declaration: {"kind":"field","file":"a/b.go","line":12,"name":"Name"}. The kinds are
// those of the pack: namespace (the package clause of a file), struct, interface, type_alias
// (also defined types such as `type Code int`), function, method (also the methods of an
// interface), field (also embedded ones, named after their type) and constant. Package-level
// `var` is no symbol, and the blank name `_` is none either.
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

type list []string

func (l *list) String() string     { return strings.Join(*l, ",") }
func (l *list) Set(v string) error { *l = append(*l, v); return nil }

type entry struct {
	Kind string `json:"kind"`
	File string `json:"file"`
	Line int    `json:"line"`
	Name string `json:"name"`
}

func main() {
	var skip, suffixes list
	flag.Var(&skip, "skip", "folder name to skip (repeatable)")
	flag.Var(&suffixes, "skip-suffix", "file name suffix to skip (repeatable)")
	flag.Parse()
	if flag.NArg() != 1 {
		fmt.Fprintln(os.Stderr, "usage: truth_go [-skip NAME]... [-skip-suffix SUFFIX]... ROOT")
		os.Exit(2)
	}
	root := flag.Arg(0)
	files, err := sources(root, skip, suffixes)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	out := json.NewEncoder(os.Stdout)
	for _, path := range files {
		fset := token.NewFileSet()
		tree, err := parser.ParseFile(fset, path, nil, parser.ParseComments)
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			continue
		}
		rel, _ := filepath.Rel(root, path)
		for _, e := range declarations(fset, tree, filepath.ToSlash(rel)) {
			_ = out.Encode(e)
		}
	}
}

func sources(root string, skip, suffixes list) ([]string, error) {
	var found []string
	err := filepath.WalkDir(root, func(path string, d os.DirEntry, err error) error {
		if err != nil {
			return err
		}
		name := d.Name()
		if d.IsDir() {
			if name == ".git" || contains(skip, name) {
				return filepath.SkipDir
			}
			return nil
		}
		if strings.HasSuffix(name, ".go") && !hasSuffix(suffixes, name) {
			found = append(found, path)
		}
		return nil
	})
	sort.Strings(found)
	return found, err
}

func contains(l list, s string) bool {
	for _, v := range l {
		if v == s {
			return true
		}
	}
	return false
}

func hasSuffix(l list, s string) bool {
	for _, v := range l {
		if strings.HasSuffix(s, v) {
			return true
		}
	}
	return false
}

// adder records one declaration of a file.
type adder func(kind string, pos token.Pos, name string)

// declarations lists what one file declares.
func declarations(fset *token.FileSet, file *ast.File, rel string) []entry {
	var found []entry
	add := func(kind string, pos token.Pos, name string) {
		if name != "_" {
			found = append(found, entry{kind, rel, fset.Position(pos).Line, name})
		}
	}
	add("namespace", file.Name.Pos(), file.Name.Name)
	ast.Inspect(file, func(n ast.Node) bool {
		visit(n, add)
		return true
	})
	return found
}

// visit records what one syntax node declares.
func visit(n ast.Node, add adder) {
	switch n := n.(type) {
	case *ast.FuncDecl:
		addFunc(n, add)
	case *ast.TypeSpec:
		add(typeKind(n), n.Name.Pos(), n.Name.Name)
	case *ast.GenDecl:
		addConstants(n, add)
	case *ast.StructType:
		addFields(n, add)
	case *ast.InterfaceType:
		for _, method := range n.Methods.List {
			for _, name := range method.Names {
				add("method", name.Pos(), name.Name)
			}
		}
	}
}

func addFunc(n *ast.FuncDecl, add adder) {
	kind := "method"
	if n.Recv == nil {
		kind = "function"
	}
	add(kind, n.Name.Pos(), n.Name.Name)
}

func addConstants(n *ast.GenDecl, add adder) {
	if n.Tok != token.CONST {
		return
	}
	for _, spec := range n.Specs {
		for _, name := range spec.(*ast.ValueSpec).Names {
			add("constant", name.Pos(), name.Name)
		}
	}
}

func addFields(n *ast.StructType, add adder) {
	for _, field := range n.Fields.List {
		if len(field.Names) == 0 {
			add("field", field.Type.Pos(), embeddedName(field.Type))
		}
		for _, name := range field.Names {
			add("field", name.Pos(), name.Name)
		}
	}
}

func typeKind(spec *ast.TypeSpec) string {
	if spec.Assign.IsValid() {
		return "type_alias"
	}
	switch spec.Type.(type) {
	case *ast.StructType:
		return "struct"
	case *ast.InterfaceType:
		return "interface"
	}
	return "type_alias"
}

// embeddedName is the name of an embedded field: the type without pointer, package and
// type arguments.
func embeddedName(expr ast.Expr) string {
	switch t := expr.(type) {
	case *ast.StarExpr:
		return embeddedName(t.X)
	case *ast.SelectorExpr:
		return t.Sel.Name
	case *ast.IndexExpr:
		return embeddedName(t.X)
	case *ast.IndexListExpr:
		return embeddedName(t.X)
	case *ast.Ident:
		return t.Name
	}
	return ""
}
