# CodeSkimr: Übersicht

CodeSkimr liest ein Code-Repository einmal ein und baut daraus eine Datenbank: welche Namensräume, Typen und Member es gibt, wer sie verwendet, wie groß und komplex sie sind und wie die Teile des Programms voneinander abhängen. Diese Datenbank durchsuchen Sie im Browser, fragen sie auf der Kommandozeile ab oder lassen sie einen Code-Agenten über MCP fragen.

Alles läuft auf Ihrem Rechner. Der Server hört nur auf `127.0.0.1`; Ihr Code wird nirgendwohin hochgeladen.

## In fünf Minuten loslegen

1. **Projekt eintragen.** Drücken Sie `N`, fügen Sie Ihren Ordner ein (zum Beispiel `D:\Projekte\shop`) und wählen „Hinzufügen & scannen“. Der Scan läuft im Hintergrund; ein Balken zeigt den Fortschritt.
2. **Durchsehen.** Öffnen Sie den Explorer. Tippen Sie in die Schnellsuche `Submit` und drücken `Enter`: Sie sehen die Signatur, den Quelltext und die Schicht des Symbols.
3. **Wirkung prüfen.** Drücken Sie `U`. Der Bildschirm zeigt, wer `Submit` aufruft und was eine Änderung erreicht.
4. **Architektur ansehen.** Die Abhängigkeitskarte zeigt, ob sich das Projekt an seine Schichten hält.
5. **Einen Agenten fragen lassen.** Richten Sie [MCP](mcp.md) ein, danach fragt Ihr Agent CodeSkimr, bevor er neuen Code schreibt.

## Welche Frage, welches Kapitel

| Ich möchte wissen …                              | Gehen Sie zu                                                                    |
| ------------------------------------------------ | ------------------------------------------------------------------------------- |
| wo etwas definiert ist und wie es aufgebaut ist  | [Explorer](explorer.md)                                                         |
| wer etwas nutzt und was eine Änderung trifft     | [Verwendungen](verwendungen.md)                                                 |
| ob das Programm seine Architektur einhält        | [Abhängigkeitskarte](abhaengigkeitskarte.md), [Regeln](regeln.md)               |
| welcher Code groß, komplex oder oft geändert ist | [Statistik](statistik.md)                                                       |
| was ein Commit oder ein neuer Scan verändert hat | [Änderung](aenderung.md)                                                        |
| wie eine einzelne Funktion abläuft               | [Explorer: Erklärung und Sequenzdiagramm](explorer.md#erklärung-einer-funktion) |
| wie ich einem Code-Agenten dasselbe Wissen gebe  | [MCP einrichten](mcp.md)                                                        |
| was ein Code-Agent über mein Projekt wissen soll | [Anweisungen](anweisungen.md)                                                   |
| was eine Meldung wie `SRC-401` bedeutet          | [Fehlercodes](fehler.md)                                                        |

## Die Bausteine

| Baustein                                  | Wofür                                                                                                                                                           | Kapitel                                                        |
| ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| Projekte und Scan                         | einen Ordner oder ein Git-Repository eintragen und einlesen                                                                                                     | [Projekte und Scan](projekte-und-scan.md)                      |
| Explorer und Suche                        | Schichten, Namensräume, Typen und Member durchsehen; Symbole schnell finden                                                                                     | [Explorer](explorer.md)                                        |
| Abhängigkeitskarte                        | die Schichten des Programms sehen und welche welche nutzt                                                                                                       | [Abhängigkeitskarte](abhaengigkeitskarte.md)                   |
| Verwendungen                              | wer ein Member nutzt und was bricht, wenn man es ändert                                                                                                         | [Verwendungen](verwendungen.md)                                |
| Statistik                                 | Ranglisten: die meistverwendeten Symbole, die ohne Verwendung, die komplexesten                                                                                 | [Statistik](statistik.md)                                      |
| Hintergrundprozesse                       | was gerade läuft, aus Browser, Konsole oder von einem Agenten; abbrechen und erneut starten                                                                     | [Hintergrundprozesse](hintergrundprozesse.md)                  |
| Regeln                                    | Architekturregeln in der Projektdatei (Schichten, Verbote, Zyklen, öffentliche Schnittstelle), ihre Verstöße, das Anlegen im UI und die Prüfung der Code-Regeln | [Regeln](regeln.md)                                            |
| Architektur-Drift                         | wie sich Schichtverstöße, Zyklen und Kopplung von Scan zu Scan entwickeln                                                                                       | [Architektur-Drift](drift.md)                                  |
| Änderung                                  | zwei Snapshots vergleichen und sehen, welche Verwendungen ein Unterschied trifft, mit einer Prüfliste der nicht angefassten Stellen                             | [Änderung](aenderung.md)                                       |
| Laufende Arbeit                           | die Branches, an denen Agenten arbeiten: Änderungen, Prüfen, Beanstanden, Plan freigeben                                                                        | [Laufende Arbeit](laufende-arbeit.md)                          |
| Notizen, Aufgaben, kritische Markierungen | Symbole als kritisch markieren, Notizen schreiben, Aufgaben verfolgen, Meldungen erhalten, wenn sich ein kritisches Symbol ändert                               | [Notizen, Aufgaben und kritische Markierungen](anmerkungen.md) |
| Anweisungen                               | festhalten, was Agenten über Ihr Projekt wissen müssen, und Vorschläge von Agenten prüfen                                                                       |
| Entwurfsmuster                            | die gängigen Muster Schritt für Schritt lernen, mit Diagramm, Code und Ausprobieren                                                                             | [Entwurfsmuster](entwurfsmuster.md)                            |
| Sprach-Indexer (Ebene 2)                  | Verwendungen exakt machen, indem das Werkzeug der Sprache sie prüft; standardmäßig aus                                                                          | [Sprach-Indexer](indexer.md)                                   |
| MCP-Server                                | Code-Agenten dasselbe Wissen geben                                                                                                                              | [MCP einrichten](mcp.md)                                       |
| Editoren                                  | VS Code und Visual Studio per Kurzcode mit CodeSkimr verbinden und die Schlüssel verwalten                                                                      | [Editoren verbinden](editoren.md)                              |
| PR-Kommentar                              | die Auswirkung einer Änderung in jedem Pull Request                                                                                                             | [PR-Kommentar](pr-comment.md)                                  |
| Quellen und Zugangsdaten                  | private Git-Repositories scannen, ohne Geheimnisse irgendwo abzulegen                                                                                           | [Quellen und Zugangsdaten](quellen-und-zugangsdaten.md)        |
| GitHub anbinden                           | ein privates GitHub-Repository mit einer OAuth-App anbinden, ohne Passwort                                                                                      | [GitHub anbinden](github-anbindung.md)                         |
| HTML-Export                               | eine eigenständige Datei eines Projekts für Menschen ohne CodeSkimr                                                                                             | [HTML-Export](export.md)                                       |
| Drittanbieter-Software                    | die Bibliotheken im Programm mit Versionen und Lizenztexten                                                                                                     | [Drittanbieter-Software](drittanbieter.md)                     |
| Fehlercodes                               | was ein Code wie `SRC-401` bedeutet und was zu tun ist                                                                                                          | [Fehlercodes](fehler.md)                                       |

## Unterstützte Sprachen

Es gibt zwei Stufen.

- **Volle Stufe:** C#, Java, Kotlin, Python, Rust, TypeScript, TSX, JavaScript, C, C++, PHP und Go (bei C und C++ zählt Code in nicht aktiven `#if`-Zweigen mit und Makros, die Deklarationen erzeugen, werden nicht gesehen; bei PHP werden Aufrufe auf einer Variable wie `$order->total()` über den Namen zugeordnet und als wahrscheinlich angezeigt, dynamische Konstrukte wie `new $class` werden nicht verfolgt; bei Go ist ein Name mit großem Anfangsbuchstaben öffentlich und jeder andere nur innerhalb seines Pakets sichtbar, und Aufrufe auf einer Variable wie `cmd.Run()` werden über den Namen zugeordnet und als wahrscheinlich angezeigt). Typen, Member, Signaturen, Dokumentationskommentare, Sichtbarkeit, Metriken und Verweise.
- **Basis-Stufe:** ABAP (aus abapGit-Ordnern), Dart, R, Ruby und Swift. XAML-Dateien haben keine Symbole: Die Handler, Bindungen, gesetzten Eigenschaften, `x:Static`-Konstanten und eigenen Markup-Erweiterungen, die sie nennen, zählen als Verwendungen des C#-Codes (als wahrscheinlich angezeigt) und werden in jedem Projekt gelesen. Typen, Namensräume und Funktionen mit Position und Größe, Codezeilen, Komplexität über Entscheidungspunkte und Aufrufe per Name. Keine Dokumentationskommentare und keine Sichtbarkeit.

Der Reiter „Scan“ eines Projekts zeigt die Stufe jeder Sprache, die in einem Projekt gefunden wurde.

## Zurückgehen

Viele Bildschirme halten ihren Zustand in der Adresse, sodass der Zurück-Knopf des Browsers eine Seite so wiederbringt, wie Sie sie verlassen haben: Reiter, Filter, Suche und Sortierung von Statistik, Konventionen und Änderung, der Reiter der Brücken und die Seiten eines Vergleichs. Ein Klick in der Seitenleiste startet eine Seite mit ihren Standardwerten. Nach einem neuen Scan gilt ein alter Zustand nicht mehr.

**Tabellen.** Eine Tabelle beginnt mit jeder Spalte so breit wie ihr längster Inhalt (sehr lange Zellen werden gekappt); Spalten nur mit Symbolen sind nur so breit wie ihr Knopf. Der Griff am Spaltenkopf zieht die Breite; ein Doppelklick passt die Spalte wieder an ihren Inhalt an. Spalten mit Knöpfen tragen in jeder Tabelle den Kopf „Aktionen“.

**Spalten ein- und ausblenden, Reihenfolge.** Das Zahnrad steht rechtsbündig im Kopf der letzten sichtbaren Spalte (wandert eine Spalte oder wird sie ausgeblendet, zieht das Zahnrad in die neue letzte Spalte mit) und öffnet ein Menü mit einem Schalter je Spalte. Was Sie ausschalten, verschwindet aus Kopf und Zeilen; ein Band über der Tabelle sagt, wie viele Spalten fehlen, und zeigt sie mit „Alle zeigen“ wieder. Am Griff vor einer Spalte ziehen Sie sie an eine andere Stelle (oder drücken die Pfeiltasten hoch und runter, wenn der Griff den Fokus hat). Die erste Spalte, meist der Name, bleibt immer vorn und sichtbar; die Spalte „Aktionen“ lässt sich wie jede andere verschieben und ausblenden. Sichtbarkeit und Reihenfolge merkt sich der Browser für jede Tabelle einzeln.

## Sprache des Programms

Oberfläche und Meldungen gibt es auf Deutsch und Englisch. Die Browser-Oberfläche hat in der Fußzeile einen Umschalter `EN | DE` und in den Einstellungen ein Sprachfeld. Die Kommandozeile folgt `CODESKIMR_LANG`, dann `LC_ALL`, `LC_MESSAGES` und `LANG`: Ein Wert, der mit `de` beginnt, ergibt Deutsch, alles andere Englisch. Unter Windows, wo `LANG` meist fehlt, setzen Sie `CODESKIMR_LANG=de`.

## Aussehen der Oberfläche

Die Einstellungen haben sechs Reiter: Darstellung, Analyse, Zugänge, Parameter, Info und Diagnose.

**Reiter „Parameter“.** Das Suchfeld in einer eigenen Zeile unter den Reitern sucht in den Parametern.

- Es durchsucht den Schlüssel, den Wert, die Überschrift der Gruppe und die Erklärung unter jedem Schlüssel. Jedes getippte Wort muss treffen („Zeitlimit parsen“ findet `scan.parse_timeout_ms`).
- Treffer sind gelb markiert, und eine Gruppe ohne Treffer verschwindet.
- „Ändern“ speichert eine Zahl, einen Schalter oder eine Liste, die nicht sicherheitsrelevant ist, in der App. Der Wert gilt ab dem nächsten Scan (oder ab dem nächsten Start, das sagt der Dialog). „Standard“ nimmt einen gespeicherten Wert zurück.
- Der Dialog erklärt in ein bis zwei Sätzen, was der Parameter tut.

**Was sich ändern lässt.**

- Die Leistungsziele (Gruppe „Leistungsziele“) gelten ab dem nächsten Start.
- In der Gruppe „Stufe 2“ gelten Zeitgrenze, Speicher, Ausgabe, Indexgröße, Anteil abgebildeter Verwendungen (`level2.min_mapped`) und Zahl neuer Symbole ab dem nächsten Scan, die Zahl paralleler Läufe ab dem nächsten Start.
- Grau bleiben der Schalter `level2.enabled` und die beiden Pausen, weil sie davor schützen, dass fremder Code ungefragt läuft. Der Tooltip nennt den Grund.

**Listen.** Eine Liste (Testordner, Testmuster, beschreibende Aufrufe) schreiben Sie mit einem Eintrag pro Zeile, wie in der Datei.

- Bei den Ordnern und den Mustern zeigt der Dialog daneben, welche Dateien des neuesten Snapshots des geöffneten Projekts jeder Eintrag trifft, und sagt es, wenn ein Muster keines ist.
- Ohne geöffnetes Projekt oder ohne Scan ist die Vorschau ausgegraut und nennt den Grund.

**Reiter „Zugänge“.** „Mit GitHub oder GitLab anmelden“ meldet mit einem Gerätecode an, statt einen eingefügten Token zu speichern.

- Die App zeigt einen Code und eine Seite, Sie bestätigen im Browser, und der Token geht direkt in den Schlüsselspeicher des Systems.
- Die OAuth-App (ihre Client-ID ist öffentlich) legen Sie beim Anbieter an; für einen eigenen Server geben Sie dessen https-Adresse ein.
- Das Fenster kann man schließen, während die Anmeldung wartet. Sie wird im Hintergrund fertig, und die Liste „Anmeldungen“ zeigt das Ergebnis.

Eine Liste im Dialog „Parameter“, hier die Testmuster, hat einen Eintrag pro Zeile. Die rechte Hälfte zeigt für jeden Eintrag, wie viele Dateien des neuesten Scans er trifft, und nennt die ersten fünf; „keine Datei passt“ und „kein gültiges Glob“ sagen dir früh, dass ein Eintrag nichts tut oder sich nicht speichern lässt.

![Der Dialog einer Liste mit der Vorschau der Dateien, die jeder Eintrag trifft](../screenshots/settings-edit/ui-list-dialog-petrol.png)

Nach dem Speichern zeigt die Tabelle die Liste in einer Zeile mit der Quelle „In der App gespeichert“; „Standard“ nimmt sie zurück.

![Die Tabelle der Parameter mit der gespeicherten Liste](../screenshots/settings-edit/ui-list-table-petrol.png)

Es gibt drei Themes: Hell, Petrol (Standard) und Dunkel. Wählen Sie in den Einstellungen im Reiter **Darstellung**; die Karte zeigt eine Live-Vorschau. Beim ersten Start bekommt ein dunkles Betriebssystem das Theme Dunkel. Unter der Sprachkarte legen Sie für jede Programmiersprache eine Farbe fest; die Chips der Sprachen im Explorer-Baum, in den Symboldetails und im Sprachbalken der Projekte übernehmen sie. „Zurücksetzen“ stellt die Themefarbe wieder her. Die Auswahl bleibt in diesem Browser gespeichert.

Theme und Sprache merkt sich **der Server** (Datei `preferences.json` im Datenordner, siehe [Installation](installation.md#wo-die-daten-liegen)), jeder Browser, der dieselbe Installation öffnet, zeigt also dieselbe Wahl. Der Browser behält eine Kopie, damit der erste Bildschirm ohne Anfrage auskommt; hat der Server eine Wahl gespeichert, gilt sie vor der Kopie. Die Datei enthält kein Geheimnis.

## Das Protokoll (Reiter „Diagnose“)

Wenn etwas schiefgeht, zeigt das Protokoll, was das Programm getan hat. Dafür brauchen Sie keine Konsole: Öffnen Sie die Einstellungen, Reiter **Diagnose**.

- **Stufe.** Aus, Warnungen (Standard), Info, Debug oder Trace. Die Wahl gilt sofort, ohne Neustart, und auch für ein Konsolenfenster desselben Laufs. Ab Debug werden große Scans langsamer und die Datei wird groß. Eine andere Stufe als der Standard **fällt nach 24 Stunden von selbst auf den Standard zurück**, damit ein vergessenes Trace die Platte nicht füllt; der Reiter zeigt die verbleibende Zeit. Nach einem Neustart gilt wieder der Standard (oder `CODESKIMR_LOG`, wenn Sie es gesetzt haben).
- **Datei.** Das Protokoll wird zusätzlich in `logs/codeskimr.log` im Datenordner geschrieben (siehe [Installation](installation.md#wo-die-daten-liegen)). Bei 10 MB wird die Datei umbenannt und eine neue beginnt; es bleiben höchstens fünf Dateien, also höchstens 50 MB. Zugangsdaten, Tokens und Quelltext stehen nicht darin: Sie werden vor dem Schreiben entfernt.
- **Knöpfe.** „Protokoll kopieren“ kopiert die letzten 2000 Zeilen (für eine Fehlermeldung), „Ordner öffnen“ öffnet den Ordner mit dem Programm Ihres Systems (nur auf dem Rechner der App), „Datei leeren“ leert die Datei und entfernt die alten. Darunter sehen Sie die letzten Zeilen.

Die Stufe entspricht der Umgebungsvariable `CODESKIMR_LOG` während eine im Reiter gewählte Stufe nur für das Programm selbst gilt (Bibliotheken bleiben bei Warnungen); der Reiter ersetzt dafür den Start aus einem Terminal. Beachten Sie: `CODESKIMR_LOG=trace` schreibt auch die Bibliotheken, die das Programm benutzt, auf Trace in die Protokolldatei; das Entfernen von Zugangsdaten und Tokens arbeitet mit Mustern, lesen Sie ein solches Protokoll also durch, bevor Sie es weitergeben.
