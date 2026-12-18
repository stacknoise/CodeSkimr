# Die Werkzeuge, die Stufe 2 braucht (ADR 0033). Die Sprachpakete in languages/*/language.toml
# nennen diese Meldungen; sie erscheinen bei einem Werkzeug, das fehlt, zu alt ist oder dessen
# Version nicht lesbar ist.

tool-scip-dotnet-purpose = scip-dotnet liest die genauen Verwendungen von C#-Code aus dem Compiler (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-scip-dotnet-install = Installation mit "dotnet tool install --global scip-dotnet".
tool-dotnet-purpose = Das .NET SDK baut das C#-Projekt, was der Indexer braucht, in der Version, die das Projekt verlangt (global.json).
tool-dotnet-install = Das .NET SDK von dotnet.microsoft.com/download installieren, in der Version, die global.json nennt. Ein weiteres SDK daneben ist in Ordnung, passt aber keines zu global.json, bricht dotnet mit „A compatible .NET SDK was not found“ ab: Die genannte Version installieren oder rollForward in global.json lockern.

tool-scip-typescript-purpose = scip-typescript liest die genauen Verwendungen von TypeScript- und JavaScript-Code aus dem Compiler (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-scip-typescript-install = Installation mit "npm install -g @sourcegraph/scip-typescript".
tool-node-purpose = Node.js führt den Indexer und die eigenen Werkzeuge des Projekts aus, in der Version, die das Projekt verlangt (.nvmrc).
tool-node-install = Node.js installieren, unter Windows mit "winget install OpenJS.NodeJS.LTS" (sonst von nodejs.org oder mit einem Versionsmanager), in der Version, die .nvmrc nennt.

tool-abaplint-purpose = abaplint löst ABAP-Code genau auf: zu welcher Klasse, Methode oder FORM ein Name gehört (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-abaplint-install = Installation mit "npm install --global --ignore-scripts @abaplint/core@2.120.132" (braucht Node.js 22.13 oder neuer). Andere Versionen sind ungetestet; die gefundene Version steht in der Werkzeugliste.

tool-scip-python-purpose = scip-python liest die genauen Verwendungen von Python-Code aus dem Typprüfer (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-scip-python-install = Installation mit "npm install -g @sourcegraph/scip-python".

tool-rust-analyzer-purpose = rust-analyzer liest die genauen Verwendungen von Rust-Code (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-rust-analyzer-install = Installation mit "rustup component add rust-analyzer".
tool-cargo-purpose = Cargo und die Rust-Toolchain laden die Abhängigkeiten des Projekts, in der Version, die das Projekt verlangt (rust-toolchain.toml).
tool-cargo-install = Die Rust-Toolchain mit rustup installieren, unter Windows mit "winget install Rustlang.Rustup" (sonst von rustup.rs), in der Version, die rust-toolchain.toml nennt.

tool-scip-java-purpose = scip-java liest die genauen Verwendungen von Java- und Kotlin-Code aus dem Compiler (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-scip-java-install = Zuerst Coursier installieren (dafür gibt es kein winget-Paket; unter Windows cs-x86_64-pc-win32.zip von github.com/coursier/launchers laden, entpacken, die Datei in cs.exe umbenennen und "cs setup" ausführen; andere Systeme: get-coursier.io). Danach scip-java mit "cs bootstrap --standalone --bat=true -o scip-java org.scip-code:scip-java:0.14.2 --main org.scip_code.scip_java.ScipJava" installieren (braucht ein JDK ab Version 17). Der Ordner, den -o nennt, muss im Suchpfad liegen; "cs setup" trägt unter Windows %LOCALAPPDATA%\Coursier\data\bin ein.
tool-java-purpose = Ein JDK baut das Java- oder Kotlin-Projekt, was der Indexer braucht.
tool-java-install = Ein JDK ab Version 17 installieren, unter Windows mit "winget install EclipseAdoptium.Temurin.21.JDK" (sonst von adoptium.net), und dafür sorgen, dass "java" im Suchpfad liegt.

tool-scip-go-purpose = scip-go liest die genauen Verwendungen von Go-Code aus dem Compiler (Stufe 2). Ohne es werden Verwendungen als ungeprüft angezeigt.
tool-scip-go-install = Braucht ein installiertes Go (siehe „go“). Installation mit "go install github.com/scip-code/scip-go/cmd/scip-go@v0.2.10"; der Ordner go/bin muss im Suchpfad stehen. Zuerst im Projekt "go mod download" ausführen, denn der Indexer lädt keine Module.
tool-go-purpose = Die Go-Werkzeuge übersetzen die Pakete des Projekts, was der Indexer braucht, ab Version 1.24.
tool-go-install = Go installieren, unter Windows mit "winget install GoLang.Go" (sonst von go.dev/dl); "go" muss im Suchpfad stehen.

# Ein Werkzeug, das gefunden wird, aber beim Start abstürzt: was man statt einer Neuinstallation tut.
tool-not-runnable-install = Es stürzt beim Start ab, meist weil seine Version und die Laufzeit nicht zusammenpassen (scip-python und scip-typescript brauchen eine Node.js-Version, die sie unterstützen; bei rust-analyzer hilft rustup component add rust-analyzer). Eine andere Version der Laufzeit verwenden oder das Werkzeug aktualisieren; die gefundene Fehlzeile nennt die Ursache.

# scip-python 0.6.x stürzt unter Windows beim Start ab (Upstream-Fehler, sourcegraph/scip-python#210); alle Versionen bis 0.6.8 sind betroffen.
tool-scip-python-regex-install = scip-python stürzt unter Windows beim Start ab, weil es den Pfadtrenner ohne Maskierung als regulären Ausdruck nutzt (Upstream-Fehler #210, auch in 0.6.8). Eine neuere Version hilft derzeit nicht. Abhilfe in PowerShell (nach jedem npm install erneut nötig): $f = Join-Path (npm root -g) '@sourcegraph\scip-python\dist\scip-python.js'; $t = [IO.File]::ReadAllText($f); $t = $t.Replace('new RegExp(o.sep,"g")', 'new RegExp(o.sep.replace(/\\/g,"\\\\"),"g")'); [IO.File]::WriteAllText($f, $t, (New-Object Text.UTF8Encoding $false)); danach prüft "scip-python --version" das Ergebnis. Alternativ WSL verwenden.
