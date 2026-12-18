# The tools that level 2 needs (ADR 0033). The language packs in languages/*/language.toml name
# these messages; they are shown for a tool that is missing, too old or of unknown version.

tool-scip-dotnet-purpose = scip-dotnet reads the exact usages of C# code from the compiler (level 2). Without it, usages are shown as unchecked.
tool-scip-dotnet-install = Install it with "dotnet tool install --global scip-dotnet".
tool-dotnet-purpose = The .NET SDK builds the C# project, which the indexer needs, in the version the project asks for (global.json).
tool-dotnet-install = Install the .NET SDK from dotnet.microsoft.com/download, in the version global.json names. Another SDK next to it is fine, but if none fits global.json, dotnet stops with "A compatible .NET SDK was not found": install the named version or loosen rollForward in global.json.

tool-scip-typescript-purpose = scip-typescript reads the exact usages of TypeScript and JavaScript code from the compiler (level 2). Without it, usages are shown as unchecked.
tool-scip-typescript-install = Install it with "npm install -g @sourcegraph/scip-typescript".
tool-node-purpose = Node.js runs the indexer and the project's own tooling, in the version the project asks for (.nvmrc).
tool-node-install = Install Node.js, on Windows with "winget install OpenJS.NodeJS.LTS" (otherwise from nodejs.org or with a version manager), in the version .nvmrc names.

tool-abaplint-purpose = abaplint resolves ABAP code exactly: which class, method or form a name belongs to (level 2). Without it, usages are shown as unchecked.
tool-abaplint-install = Install it with "npm install --global --ignore-scripts @abaplint/core@2.120.132" (needs Node.js 22.13 or newer). Other versions are untested; the version found is shown in the tool list.

tool-scip-python-purpose = scip-python reads the exact usages of Python code from the type checker (level 2). Without it, usages are shown as unchecked.
tool-scip-python-install = Install it with "npm install -g @sourcegraph/scip-python".

tool-rust-analyzer-purpose = rust-analyzer reads the exact usages of Rust code (level 2). Without it, usages are shown as unchecked.
tool-rust-analyzer-install = Install it with "rustup component add rust-analyzer".
tool-cargo-purpose = Cargo and the Rust toolchain load the dependencies of the project, in the version the project asks for (rust-toolchain.toml).
tool-cargo-install = Install the Rust toolchain with rustup, on Windows with "winget install Rustlang.Rustup" (otherwise from rustup.rs), in the version rust-toolchain.toml names.

tool-scip-java-purpose = scip-java reads the exact usages of Java and Kotlin code from the compiler (level 2). Without it, usages are shown as unchecked.
tool-scip-java-install = Install Coursier first (there is no winget package for it; on Windows download cs-x86_64-pc-win32.zip from github.com/coursier/launchers, unpack it, rename the file to cs.exe and run "cs setup"; other systems: get-coursier.io). Then install scip-java with "cs bootstrap --standalone --bat=true -o scip-java org.scip-code:scip-java:0.14.2 --main org.scip_code.scip_java.ScipJava" (needs JDK 17 or newer). The folder you give with -o must be on the search path; "cs setup" adds %LOCALAPPDATA%\Coursier\data\bin on Windows.
tool-java-purpose = A JDK builds the Java or Kotlin project, which the indexer needs.
tool-java-install = Install a JDK 17 or newer, on Windows with "winget install EclipseAdoptium.Temurin.21.JDK" (otherwise from adoptium.net), and make sure "java" is on the search path.

tool-scip-go-purpose = scip-go reads the exact usages of Go code from the compiler (level 2). Without it, usages are shown as unchecked.
tool-scip-go-install = Needs an installed Go (see "go"). Install it with "go install github.com/scip-code/scip-go/cmd/scip-go@v0.2.10" and make sure the Go bin folder is on the search path. Run "go mod download" in the project first, because the indexer does not fetch modules.
tool-go-purpose = The Go toolchain compiles the packages of the project, which the indexer needs, in version 1.24 or newer.
tool-go-install = Install Go, on Windows with "winget install GoLang.Go" (otherwise from go.dev/dl), and make sure "go" is on the search path.

# A tool that is found but crashes on start: what to do instead of installing it again.
tool-not-runnable-install = It crashes on start, usually because its version and the runtime do not fit (scip-python and scip-typescript need a Node.js version they support; for rust-analyzer run rustup component add rust-analyzer). Use another version of the runtime or update the tool; the error line that was found names the cause.

# scip-python 0.6.x crashes on start on Windows (upstream bug, sourcegraph/scip-python#210); all versions up to 0.6.8 are affected.
tool-scip-python-regex-install = scip-python crashes on start on Windows because it uses the path separator unescaped in a regular expression (upstream bug #210, also in 0.6.8). A newer version does not help yet. Repair in PowerShell (needed again after every npm install): $f = Join-Path (npm root -g) '@sourcegraph\scip-python\dist\scip-python.js'; $t = [IO.File]::ReadAllText($f); $t = $t.Replace('new RegExp(o.sep,"g")', 'new RegExp(o.sep.replace(/\\/g,"\\\\"),"g")'); [IO.File]::WriteAllText($f, $t, (New-Object Text.UTF8Encoding $false)); then "scip-python --version" checks the result. Or use WSL.
