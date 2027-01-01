# Parameter

## Die Liste

Die Parameter sind die Einstellungen von CodeSkimr: Grenzen eines Scans, Schwellen der Konventionsprüfung, Ports, Zeitgrenzen und mehr. Dieses Kapitel listet jeden einzelnen mit Bedeutung, möglichen Werten und Standardwert. Die Liste passt immer zur Version, die Sie benutzen.

### So öffnen

Öffnen Sie in der linken Leiste **Einstellungen** und wählen Sie den Reiter **Parameter**. Er zeigt dieselbe Liste für das laufende Programm, mit dem geltenden Wert und seiner Herkunft.

### Bedienung

- **Suche:** Tippen Sie Wörter in das Feld unter der Reiterleiste. Jedes Wort muss zum Schlüssel, zum Wert, zur Gruppe oder zur Erklärung passen.
- **Nur geänderte Werte:** Ein Schalter beschränkt die Liste auf Werte, die vom Standard abweichen.
- **Ändern:** Der Knopf in einer Zeile öffnet einen Dialog mit der Erklärung, dem Standardwert und den Knöpfen Abbrechen, Zurück auf Standard und Speichern. Ein dort gespeicherter Wert liegt in `ui-settings.json` im Datenordner des Programms.
- **Standard:** Der Knopf in einer Zeile mit gespeichertem Wert setzt auf den Standard zurück.
- **Gesperrt:** Ein grauer Knopf heißt, dass die App diesen Wert nicht ändert; der Grund steht im Tooltip. Sicherheitsrelevante Werte lassen sich nur in der Konfigurationsdatei ändern.

### Was Sie ablesen können

| Frage | Antwort |
| --- | --- |
| Welche Datei gewinnt? | Später gewinnt: die Standardwerte, die Benutzerdatei `config.toml`, die Projektdatei `.codeskimr.toml` im gescannten Ordner, die in der App gespeicherten Werte, dann `--set Schlüssel=Wert` auf der Kommandozeile. |
| Was sagt die Spalte „Gesetzt in“? | Ein Strich heißt der Normalfall: Der Wert lässt sich in der Benutzerdatei `config.toml`, in der Projektdatei `.codeskimr.toml`, auf der Kommandozeile mit `--set Schlüssel=Wert` und in der App (Dialog „Wert ändern“) setzen, und der Wert aus der App gilt ab dem nächsten Start. Nur eine Abweichung davon steht ausgeschrieben da. |
| Warum ist ein Wert „gesperrt“? | Er ist sicherheitsrelevant (er führt Projektcode aus, schickt Quelltext hinaus, öffnet den lokalen Server oder erlaubt gefährliche Adress-Schemata im Editor-Link) oder er löscht aufbewahrte Daten. Er bleibt in der Konfigurationsdatei. |
| Warum ändert die Projektdatei einen Wert nicht? | Ein gescanntes Repository darf nicht einschalten, dass eigene Build-Skripte laufen, und keine Schutzgrenze anheben. Die Projektdatei kann die Gruppen Editor-Link, Export, Laufende Arbeit, MCP-Log, Oberfläche, Stufe 2 und die KI-Erklärung nicht ändern, und die 4 Scan-Grenzen mit „nur senken“ kann sie nur senken. |

### Beispiel

Ein großes TypeScript-Projekt geht im Scan der Speicher aus. Im Reiter Parameter suchen Sie nach „Speicher“, öffnen `scan.max_memory_mb` und erhöhen den Wert. Er gilt ab dem nächsten Scan. Ein Kollege kann ihn nicht erhöhen, indem er eine `.codeskimr.toml` ins Repository legt, denn die Projektdatei darf diese Grenze nur senken.

### Grenzen

- Ein Schlüssel, dessen Name `token`, `secret`, `password`, `credential`, `private` oder `key` enthält, wird ohne Wert gezeigt.
- Listen und Tabellen (zum Beispiel Schichten, Regeln und Brücken) werden auf ihren eigenen Bildschirmen oder in der Projektdatei bearbeitet; der Dialog ändert nur Zahlen, Schalter, die Sprache von `.h`-Dateien und die drei Listen der Konventionsprüfung.

## Abhängigkeitskarte

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `graph.max_files` | Höchstzahl der Dateien, die die Dateiebene der Matrix und der gebündelten Ansicht zeichnet, die meistreferenzierten zuerst. Der Rest wird gezählt. Zyklen und Verstöße werden immer unter allen Dateien gefunden. | ganze Zahl | `300` | – |
| `graph.max_modules` | Höchstzahl der Module, die der Reiter Module zeichnet und auflistet, die meistreferenzierten zuerst. Der Rest wird gezählt. Zyklen und Risiken werden immer unter allen Modulen gefunden. | ganze Zahl | `200` | – |
| `graph.max_places` | Höchstzahl der Stellen einer Abhängigkeit zwischen zwei Modulen, die aufgelistet werden. Die Gesamtzahl wird weiter gezählt. | ganze Zahl | `100` | – |
| `graph.node_gap` | Abstand zwischen zwei Kästen einer Reihe in der Abhängigkeitsansicht. | ganze Zahl | `24` | – |
| `graph.node_height` | Höhe des Kastens einer Schicht in der Abhängigkeitsansicht. | ganze Zahl | `44` | – |
| `graph.node_width` | Breite des Kastens einer Schicht in der Abhängigkeitsansicht. | ganze Zahl | `160` | – |
| `graph.placement_passes` | Aufwand des Layouts: wie viele Durchläufe die Kästen zwischen ihren Nachbarn zentrieren. | ganze Zahl | `6` | – |
| `graph.rank_gap` | Abstand zwischen zwei Reihen von Kästen in der Abhängigkeitsansicht. | ganze Zahl | `96` | – |
| `graph.risk_instability_gap` | Um wie viel weniger stabil das Modul sein muss, von dem es abhängt, damit es als Risiko zählt. 100 entspricht 0,10 auf der Skala von 0 bis 1; ein höherer Wert meldet weniger Risiken. | ganze Zahl | `100` | – |
| `graph.risk_max` | Höchstzahl der Risiken, die der Reiter Module auflistet, die meistgenutzten zuerst. | ganze Zahl | `5` | – |
| `graph.risk_min_incoming` | Ein Modul gilt als Risiko, wenn mindestens so viele Stellen es verwenden und es von einem weniger stabilen Modul abhängt. Ein höherer Wert meldet nur die am meisten genutzten Module. | ganze Zahl | `10` | – |
| `graph.row_boxes` | Höchstzahl der Kästen in einer Zeile einer Reihe. Eine längere Reihe bricht auf mehrere Zeilen um. | ganze Zahl | `8` | – |
| `graph.suggest_max_layers` | Höchstzahl der Schichten, die „Schichten vorschlagen“ vorschlägt. Ergeben die Abhängigkeiten mehr Ebenen, werden die benachbarten Schichten mit den wenigsten Verweisen dazwischen zusammengelegt. | ganze Zahl | `6` | – |
| `graph.sweeps` | Aufwand des Layouts: wie viele Durchläufe kreuzende Kanten verringern. Mehr Durchläufe ergeben ein ordentlicheres Bild und dauern länger. | ganze Zahl | `12` | – |

## Ähnlicher Code

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `similarity.min_tokens` | Funktionen, die kürzer sind (gezählt in Code-Elementen), werden nicht auf ähnlichen Code geprüft, weil sehr kurze Funktionen zufällig gleich aussehen. Ein höherer Wert zeigt weniger, aber aussagekräftigere Treffer. | ganze Zahl | `30` | App: ab nächstem Scan |
| `similarity.ngram_size` | Aus wie vielen aufeinanderfolgenden Code-Elementen ein Stück besteht, wenn das Programm nach ähnlichem Code sucht. Ein höherer Wert findet nur längere übereinstimmende Abschnitte und übersieht kurze; ein niedrigerer findet mehr, auch zufällige Treffer. | ganze Zahl | `5` | App: ab nächstem Scan |
| `similarity.window_size` | Wie dicht die Suche nach ähnlichem Code den Code abtastet. Ein höherer Wert tastet seltener ab: das geht schneller und braucht weniger Speicher, aber kurze Übereinstimmungen können durchrutschen. | ganze Zahl | `4` | App: ab nächstem Scan |

## Anmerkungen

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `annotations.default_page_size` | Wie viele Zeilen eine Liste von Anmerkungen oder Hinweisen liefert, wenn der Aufrufer kein Limit nennt. Sie darf die Höchstzahl je Seite nicht übersteigen. | ganze Zahl | `100` | – |
| `annotations.dismissed_retention_days` | Verworfene Hinweise werden so viele Tage behalten und dann gelöscht. Die Prüfung läuft beim Start und einmal am Tag. | ganze Zahl | `30` | in der App gesperrt: löscht Daten |
| `annotations.max_assignee_chars` | Längster Name der Person, der eine Aufgabe zugewiesen ist, in Zeichen. | ganze Zahl | `100` | – |
| `annotations.max_name_chars` | Längster qualifizierter Name eines Symbols, an dem eine Anmerkung hängt, in Zeichen. | ganze Zahl | `500` | – |
| `annotations.max_page_size` | Höchstzahl der Zeilen, die eine Liste von Anmerkungen oder Hinweisen auf einer Seite liefern darf. | ganze Zahl | `500` | – |
| `annotations.max_parameter_chars` | Längster Parametertyp eines solchen Symbols in Zeichen. | ganze Zahl | `200` | – |
| `annotations.max_parameters` | Höchstzahl der Parametertypen eines solchen Symbols. | ganze Zahl | `32` | – |
| `annotations.max_text_chars` | Längster Text einer Anmerkung (Notiz, Aufgabenbeschreibung, Begründung einer kritischen Markierung) in Zeichen. | ganze Zahl | `4000` | – |
| `annotations.max_title_chars` | Längster Titel einer Aufgabe in Zeichen. Er darf den längsten Text nicht übersteigen. | ganze Zahl | `500` | – |

## Architektur-Schichten

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `layers` | Die Architekturschichten eines Projekts: jede hat einen Namen, die Namensräume, die ihr gehören, und optional die Schichten, die sie benutzen darf. Sie stehen in der Projektdatei oder auf dem Bildschirm Schichten. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |

## Architekturregeln

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `rules.cycles` | Ob ein Zyklus zwischen Modulen eine Verletzung ist: off oder deny. Sie steht in der Projektdatei oder auf dem Bildschirm Regeln. | eines von: `off`, `deny` | `off` | nicht in der App: Konfigurationsdatei |
| `rules.forbid` | Abhängigkeiten, die nicht erlaubt sind: das Modul unter from darf das Modul unter to nicht benutzen. Sie stehen in der Projektdatei oder auf dem Bildschirm Regeln. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |
| `rules.public_api` | Module, deren Inneres nur innerhalb des Moduls benutzt werden darf. Jeder Eintrag nennt das Modul und die Präfixe, die als innen zählen. Sie stehen in der Projektdatei oder auf dem Bildschirm Regeln. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |

## Brücken

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `bridges.max_links` | Höchstzahl der Stellen, die eine Brückenregel verknüpfen darf. Eine Regel, die mehr trifft, wird gemeldet und verknüpft nichts. | ganze Zahl | `500` | nicht in der App: Konfigurationsdatei |
| `bridges.rule` | Die Brückenregeln eines Projekts: Verträge, die Symbole zweier Sprachen verknüpfen, etwa eine Route, die ein Dienst anbietet und ein Client aufruft. Sie stehen in der Projektdatei oder auf dem Bildschirm Brücken. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |

## Code erklären

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `explain.ai.anthropic_model` | Der Modellname, der an die API von Anthropic gesendet wird. | Text | `claude-sonnet-5-5` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.enabled` | Ob der Quelltext eines Symbols zur Erklärung an einen KI-Anbieter gesendet werden darf. Standardmäßig aus. Ändern geht nur in der Konfigurationsdatei oder in den Einstellungen der Erklärung, nie über diese Liste. | an oder aus | aus | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.local_endpoint` | Adresse des lokalen Modells. Nur eine Loopback-Adresse (127.0.0.1, ::1, localhost) gilt als lokal; jeder andere Host wird abgelehnt. | Text | `http://127.0.0.1:11434` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.local_model` | Der Modellname, der an den lokalen Endpunkt gesendet wird. | Text | `llama3.2` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.max_chars` | Höchstzahl der Zeichen Quelltext, die gesendet werden. Ein längeres Symbol wird mit XPL-502 abgelehnt, nie gekürzt. | ganze Zahl | `8000` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.max_output_tokens` | Höchstzahl der Token, die die Erklärung haben darf. Einstellbar im Reiter „KI-Erklärung“ der Einstellungen; ein dort gespeicherter Wert gilt vor diesem. | ganze Zahl | `4096` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.provider` | Der Anbieter, der erklärt: none, anthropic (API mit einem Schlüssel aus dem Schlüsselbund des Systems) oder local (ein Modell hinter einer Loopback-Adresse). | eines von: `none`, `anthropic`, `local` | `none` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.review_generated_markers` | Texte, die eine Datei als erzeugt kennzeichnen, wenn eine ihrer ersten 20 Zeilen einen enthält. Der Review lässt solche Dateien standardmäßig weg; sie lassen sich wieder anhaken. | Liste von Texten | `["auto-generated", "DO NOT EDIT", "@generated", "Code generated"]` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.review_generated_suffixes` | Dateiendungen, die eine Datei als erzeugt kennzeichnen. Der Review lässt solche Dateien standardmäßig weg; sie lassen sich wieder anhaken. | Liste von Texten | `[".g.cs", ".designer.cs", ".pb.go", "_pb2.py"]` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.review_max_chars` | Höchstzahl der Zeichen Quelltext, die ein KI-Codereview sendet (etwa vier Zeichen sind ein Token). Ein längerer Text wird mit XPL-503 abgelehnt, nie gekürzt. Nur die Einstellungsdatei des Benutzers ändert den Wert, nie ein Projekt. | ganze Zahl | `400000` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.review_max_output_tokens` | Höchstzahl der Tokens, die die Antwort eines KI-Codereviews haben darf. | ganze Zahl | `8192` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.review_timeout_seconds` | Sekunden ohne Daten vom Anbieter, nach denen eine Anfrage eines KI-Codereviews aufgegeben wird. | ganze Zahl | `180` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.ai.timeout_seconds` | Sekunden ohne Daten vom Anbieter, nach denen eine Anfrage aufgegeben wird. Einstellbar im Reiter „KI-Erklärung“ der Einstellungen; ein dort gespeicherter Wert gilt vor diesem. | ganze Zahl | `60` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `explain.flow.max_nodes` | Höchstzahl der Knoten, die das Ablaufdiagramm einer Funktion aufgeklappt zeigt. Eine Funktion mit mehr Knoten wird mit eingeklappten inneren Zweigen gezeigt, ein Klick klappt einen auf. | ganze Zahl | `60` | – |

## Dateibeobachtung

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `watcher.debounce_ms` | Dateiereignisse innerhalb dieses Fensters in Millisekunden werden zu einem erneuten Scan zusammengefasst. | ganze Zahl | `200` | – |
| `watcher.max_wait_ms` | Ein Stapel von Dateiereignissen wird spätestens so lange nach dem ersten Ereignis übergeben, damit ein Build, der ständig schreibt, den erneuten Scan nicht aushungert. | ganze Zahl | `2000` | – |

## Editor-Link

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `editor.allowed_schemes` | Die Schemas, die eine Editor-Adresse benutzen darf. Jedes andere Schema wird abgelehnt. | Liste von Texten | `["vscode", "vscode-insiders", "vscodium", "cursor", "idea", "zed", "subl"]` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `editor.url_template` | Die Adresse, die „Im Editor öffnen“ im Browser öffnet. {path} und {line} werden durch Datei und Zeile ersetzt. Das Schema muss eines der erlaubten Schemas sein. | Text | `vscode://file/{path}:{line}` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |

## Export

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `export.max_references` | Der HTML-Export wird für ein Projekt mit mehr Verweisen abgelehnt. Je Verweis kommen etwa 250 Byte in die Seite. Erhöhen auf eigene Verantwortung. | ganze Zahl | `600000` | nicht in der Projektdatei; App: ab nächstem Scan |

## Grenzwerte der Metriken

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `metrics.cyclomatic_good_max` | Zyklomatische Komplexität: bis zu diesem Wert gilt sie als gut. | ganze Zahl | `5` | – |
| `metrics.cyclomatic_medium_max` | Zyklomatische Komplexität: bis zu diesem Wert gilt sie als mittel, darüber als hoch. | ganze Zahl | `10` | – |
| `metrics.instability_medium_max` | Instabilität eines Moduls (0,0 bis 1,0): bis zu diesem Wert gilt es als mittel, darüber als instabil. | Zahl | `0.8` | – |
| `metrics.instability_stable_max` | Instabilität eines Moduls (0,0 bis 1,0): bis zu diesem Wert gilt es als stabil. | Zahl | `0.5` | – |
| `metrics.maintainability_good_min` | Wartbarkeitsindex: ab diesem Wert gilt er als gut. | ganze Zahl | `55` | – |
| `metrics.maintainability_medium_min` | Wartbarkeitsindex: ab diesem Wert gilt er als mittel, darunter als schlecht. | ganze Zahl | `35` | – |

## Konstantensuche

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `keys.config_folders` | Ordner des Projekts, relativ zu seiner Wurzel, in denen die Konstantensuche nach Konfigurationsschlüsseln sucht. Ein Ordner, den es nicht gibt, wird übersprungen. | Liste von Texten | `["config"]` | nicht in der App: Konfigurationsdatei |
| `keys.i18n_folders` | Ordner des Projekts, relativ zu seiner Wurzel, in denen die Konstantensuche nach Übersetzungsschlüsseln sucht. Ein Ordner, den es nicht gibt, wird übersprungen. | Liste von Texten | `["locales"]` | nicht in der App: Konfigurationsdatei |
| `keys.max_depth` | Wie viele Ordnerebenen unter einem eingestellten Ordner die Konstantensuche durchsucht. | ganze Zahl | `6` | – |
| `keys.max_file_kb` | Größte Datei in Kilobyte, die die Konstantensuche liest. | ganze Zahl | `256` | – |
| `keys.max_files` | Höchstzahl der Dateien, die ein Aufruf der Konstantensuche liest. | ganze Zahl | `200` | – |

## Konventionsprüfung

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `conventions.allowed_numbers` | Zahlen, die für die Konventionsprüfung kein Literal sind. Die Liste ersetzt den Standard: lassen Sie 0 oder 1 weg, werden sie gemeldet. Ein Eintrag steht so wie im Code, ohne Unterstrich und Typ-Endung (2, -1, 0.5); ein Eintrag mit Minus gilt nur für die Zahl mit direkt davorstehendem Minuszeichen. | Liste von Texten | `["0", "1"]` | App: ab nächstem Scan |
| `conventions.allowed_strings` | Texte, die für die Konventionsprüfung kein Literal sind. Die Liste ersetzt den Standard: lassen Sie den leeren Text weg, wird er gemeldet. Ein Eintrag ist der Text zwischen den Anführungszeichen (/ oder utf-8); der leere Text steht als zwei Anführungszeichen (""). | Liste von Texten | `[""]` | App: ab nächstem Scan |
| `conventions.disabled_rules` | Konventionsregeln, die ausgeschaltet sind, nach Code (CHK-101, CHK-102, CHK-104, CHK-105, CHK-106). Ihre Funde werden nicht gemeldet. CHK-103 folgt den Schichten. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |
| `conventions.duplicate_max_owners` | Teilen mehr Funktionen als so viele dasselbe Codemuster (Getter, Konstruktoren), wird das Muster bei der Suche nach Doppelungen ignoriert. Ein niedrigerer Wert macht die Prüfung bei großen Projekten schneller. | ganze Zahl | `50` | App: ab nächstem Scan |
| `conventions.duplicate_min_lines` | Funktionen mit weniger Codezeilen werden nicht auf Doppelungen verglichen. | ganze Zahl | `8` | App: ab nächstem Scan |
| `conventions.duplicate_similarity_percent` | Ab welcher Ähnlichkeit zwei Funktionen als Doppelung gemeldet werden, in Prozent ihrer Syntax-Fingerabdrücke. | ganze Zahl | `85` | App: ab nächstem Scan |
| `conventions.exempt_calls` | Aufrufe, deren erster Text-Parameter nur beschreibt (ein Übersetzungsschlüssel, ein Feldname) und für die Konventionsprüfung kein Literal ist. Ein Eintrag ist der letzte Name des Aufrufs (t gilt für t(…) und i18n.t(…)); ein Stern am Ende steht für einen Anfang (ensure*). Benannte und weitere Parameter zählen weiter. | Liste von Texten | `["t", "tr", "translate", "gettext", "ngettext", "_", "ensure*"]` | App: ab nächstem Scan |
| `conventions.info_rules` | Konventionsregeln, deren Funde Hinweise statt Fehler sind, nach Code. Sie werden gemeldet und lassen die Prüfung nicht scheitern, außer sie läuft mit der Option für den strengen Modus. Ein Code steht nur in einer Liste. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |
| `conventions.max_cognitive_complexity` | Höchste kognitive Komplexität einer Funktion. Eine höhere meldet die Konventionsprüfung. | ganze Zahl | `15` | App: ab nächstem Scan |
| `conventions.max_constructor_parameters` | Höchstzahl der Parameter eines Konstruktors. 0 heißt: dieselbe Grenze wie bei anderen Funktionen. Ein Konstruktor, der seine Parameter nur ablegt, wird nie gemeldet. | ganze Zahl | `0` | App: ab nächstem Scan |
| `conventions.max_function_lines` | Längste Funktion in Codezeilen. Eine längere meldet die Konventionsprüfung. | ganze Zahl | `40` | App: ab nächstem Scan |
| `conventions.max_parameters` | Höchstzahl der Parameter einer Funktion. Eine Funktion mit mehr meldet die Konventionsprüfung. | ganze Zahl | `5` | App: ab nächstem Scan |
| `conventions.test_folders` | Namen von Ordnern, deren Dateien Tests sind. Die Konventionsprüfung überspringt sie. Jeder Ordner mit so einem Namen zählt, in jeder Tiefe. | Liste von Texten | `["tests", "benches"]` | App: ab nächstem Scan |
| `conventions.test_patterns` | Globs auf die Datei relativ zum Projekt; passende Dateien sind Tests, die Konventionsprüfung überspringt sie. Ein Stern bleibt in einem Ordner, zwei Sterne gehen über Ordner, ein Muster ohne führendes „zwei Sterne und Schrägstrich“ beginnt an der Projektwurzel. | Liste von Texten | leer | App: ab nächstem Scan |
| `conventions.warning_rules` | Konventionsregeln, deren Funde Warnungen statt Fehler sind, nach Code. Sie werden gemeldet und lassen die Prüfung nicht scheitern, außer sie läuft mit der Option für den strengen Modus. Ein Code steht nur in einer Liste. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |

## Laufende Arbeit

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `work.copy_chars` | Wie viele Zeichen der ganze Text zum Kopieren höchstens hat. | ganze Zahl | `4000` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.copy_items` | Wie viele Beanstandungen der Text zum Kopieren höchstens einzeln nennt; der Rest steht als „und N weitere“. | ganze Zahl | `20` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.copy_name_chars` | Wie viele Zeichen ein fremder Name (Symbol, Datei, Branch) im Text zum Kopieren für einen Agenten höchstens hat; mehr wird abgeschnitten. | ganze Zahl | `120` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.enabled` | Schaltet den Bereich „Laufende Arbeit“ ein: erst dann erscheint der Menüpunkt und die Branches werden abgefragt. Es gilt für alle Git-Projekte und wirkt nach einem Neustart der App. | an oder aus | aus | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.env_depth` | Wie viele Schritte aufgerufener Symbole zählen, wenn ein abgehakter Punkt „Umgebung geändert“ zeigt; 1 bis 3. | ganze Zahl | `1` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.fetch_depth` | Wie tief der Stand eines Branches geholt wird (flacher Abruf), höchstens 200. | ganze Zahl | `50` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.fetch_max_bytes` | Wie viele Bytes der Abruf eines Branch-Stands höchstens laden darf. | ganze Zahl | `268435456` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.fetch_seconds` | Wie viele Sekunden der Abruf eines Branch-Stands höchstens dauern darf. | ganze Zahl | `120` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.folder_roots` | Ordner, unter denen eine Ordnerquelle liegen darf. Leer heißt: keine Ordnerquelle. | Liste von Texten | leer | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.keep_days_after_merge` | Wie viele Tage die Stände einer Arbeit nach dem Merge oder Verwerfen behalten werden, mindestens 1. | ganze Zahl | `30` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.machine_polls_parallel` | Wie viele Abfragen auf diesem Rechner gleichzeitig laufen. | ganze Zahl | `2` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.machine_scans_per_hour` | Wie viele Arbeitsstände auf diesem Rechner je Stunde über alle Projekte gescannt werden. | ganze Zahl | `60` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.max_branches` | Wie vielen Branches je Projekt gleichzeitig gefolgt wird. | ganze Zahl | `10` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.max_ref_list_bytes` | Wie viele Bytes die Liste der Referenzen einer Abfrage haben darf. Mehr lässt die Abfrage scheitern. | ganze Zahl | `1048576` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.max_refs` | Wie viele Referenzen eine Gegenstelle in einer Abfrage nennen darf. Mehr lässt die Abfrage scheitern. | ganze Zahl | `2000` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.plan_chars` | Wie viele Zeichen ein Plan höchstens hat, den ein Agent über das MCP-Werkzeug submit_plan abgibt; mehr wird abgeschnitten. | ganze Zahl | `4000` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.plan_writes_per_hour` | Wie viele Pläne ein Agent je Arbeit und Stunde höchstens abgeben darf. | ganze Zahl | `6` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.poll_seconds` | Sekunden zwischen zwei Abfragen der Gegenstelle nach neuen Ständen der verfolgten Branches, mindestens 15. | ganze Zahl | `60` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.scans_per_hour` | Wie viele Arbeitsstände je Projekt und Stunde gescannt werden. | ganze Zahl | `30` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.states_kept` | Wie viele Stände einer laufenden Arbeit behalten werden, mindestens 1. Ein weiterer ersetzt den ältesten. | ganze Zahl | `5` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `work.task_file_bytes` | Wie groß die Aufgabendatei `.codeskimr/task.md` eines Branches höchstens sein darf, in Byte; eine größere Datei wird nicht gelesen. | ganze Zahl | `16384` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |

## Leistungsziele

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `budgets.cold_start_ms` | Ziel für die Zeit vom Programmstart bis zum ersten bedienbaren Bildschirm, in Millisekunden. Die Leistungsanzeige und die Benchmarks vergleichen damit. | ganze Zahl | `300` | – |
| `budgets.conventions_check_ms` | Ziel für die Konventionsprüfung eines ganzen Projekts von 100.000 Zeilen, in Millisekunden. | ganze Zahl | `3000` | – |
| `budgets.explorer_switch_ms` | Ziel für das Wechseln des Symbols im Explorer, in Millisekunden. | ganze Zahl | `16` | – |
| `budgets.full_scan_100k_loc_ms` | Ziel für einen vollständigen Scan eines Projekts mit 100.000 Zeilen, in Millisekunden. | ganze Zahl | `1000` | – |
| `budgets.graph_layout_ms` | Ziel für das Anordnen einer Abhängigkeitskarte, in Millisekunden. | ganze Zahl | `50` | – |
| `budgets.idle_cpu_percent` | Ziel für die Prozessorlast des Programms im Leerlauf, in Prozent. | ganze Zahl | `0` | – |
| `budgets.incremental_rescan_ms` | Ziel für das erneute Scannen nach einigen geänderten Dateien, in Millisekunden. | ganze Zahl | `300` | – |
| `budgets.memory_1m_loc_mb` | Ziel für den Speicher des Programms bei einem Projekt mit einer Million Zeilen, in Megabyte. | ganze Zahl | `500` | – |
| `budgets.pack_load_ms` | Ziel für das Laden der Sprachpakete beim ersten Scan, in Millisekunden. | ganze Zahl | `1500` | – |
| `budgets.patterns_find_ms` | Ziel für das Finden der Entwurfsmuster in einem Projekt mit 100.000 Zeilen, in Millisekunden. | ganze Zahl | `1000` | – |
| `budgets.regression_tolerance_percent` | Um wie viel langsamer als das gespeicherte Ergebnis ein Benchmark werden darf, bevor er als Verschlechterung gilt, in Prozent. | ganze Zahl | `10` | – |
| `budgets.scan_compare_ms` | Ziel für den Vergleich zweier Scans samt Verwendungen der geänderten Symbole, in Millisekunden. | ganze Zahl | `250` | – |
| `budgets.search_keystroke_ms` | Ziel für die Zeit zwischen einem Tastendruck im Suchfeld und der aktualisierten Trefferliste, in Millisekunden. | ganze Zahl | `10` | – |
| `budgets.statistics_overview_ms` | Ziel für die Abfragen einer Statistik-Übersicht bei einem Projekt mit 20.000 Symbolen, in Millisekunden. | ganze Zahl | `20` | – |
| `budgets.usages_query_ms` | Ziel für das Finden der Verwendungen eines Symbols, in Millisekunden. | ganze Zahl | `20` | – |

## Lokaler Server

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `server.port` | Der TCP-Port des lokalen Servers. Der Server lauscht nur auf der Loopback-Adresse 127.0.0.1. Ein Port, der schon belegt ist, bricht den Start ab. | ganze Zahl | `7421` | in der App gesperrt: sicherheitsrelevant |

## MCP-Grenzen

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `mcp.context_items_long` | Dasselbe für das lange Budget. | ganze Zahl | `50` | – |
| `mcp.context_items_medium` | Dasselbe für das mittlere Budget. | ganze Zahl | `10` | – |
| `mcp.context_items_short` | Wie viele Aufrufer, Abhängigkeiten, Dateien und Anmerkungen der Kontext eines Symbols beim kurzen Budget aufführt. | ganze Zahl | `3` | – |
| `mcp.default_depth` | Wie viele Schritte eine Verwendungssuche geht, wenn der Aufrufer keine Tiefe nennt. | ganze Zahl | `1` | – |
| `mcp.default_limit` | Wie viele Treffer ein Werkzeug für Agenten liefert, wenn der Aufrufer kein Limit nennt. | ganze Zahl | `20` | – |
| `mcp.default_similarity_percent` | Ab welcher Ähnlichkeit in Prozent die Suche nach ähnlichem Code Funktionen auflistet, wenn der Aufrufer keine nennt. | ganze Zahl | `50` | – |
| `mcp.max_depth` | Höchste Schrittzahl einer Verwendungssuche, egal was der Aufrufer verlangt. | ganze Zahl | `5` | – |
| `mcp.max_limit` | Höchstzahl der Treffer, die ein Werkzeug für Agenten in einer Antwort liefern darf, egal was der Aufrufer verlangt. | ganze Zahl | `100` | – |
| `mcp.max_snippet_bytes` | Größter Codeausschnitt in Byte, den die Suche nach ähnlichem Code annimmt. | ganze Zahl | `32768` | – |

## MCP-Log

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `mcp_log.keep_count` | Wie viele Aufrufe höchstens im MCP-Log bleiben. Bei mehr werden die ältesten gelöscht. Die Änderung gilt sofort. | ganze Zahl | `10000` | nicht in der Projektdatei; App: gilt sofort |
| `mcp_log.keep_days` | Wie viele Tage die Aufrufe im MCP-Log bleiben. Ältere Aufrufe werden gelöscht. Die Änderung gilt sofort und wird auch unter „MCP einrichten“ bei „Aufbewahrung“ angezeigt. | ganze Zahl | `7` | nicht in der Projektdatei; App: gilt sofort |
| `mcp_log.keep_mb` | Wie viel Text in Megabyte das MCP-Log höchstens hält (Parameter, Antworten und Namen der Aufrufe). Bei mehr werden die ältesten Aufrufe gelöscht. Die Änderung gilt sofort. | ganze Zahl | `64` | nicht in der Projektdatei; App: gilt sofort |

## Oberfläche

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `ui.approximate_languages` | Sprachen, deren Verwendungen die Bildschirme als Näherung kennzeichnen, weil ihre Stufe 2 in weniger als 99 % der gemessenen Stellen mit dem Compiler übereinstimmt. Nehmen Sie die Ids der Sprachpakete. | Liste von Texten | `["python", "csharp", "kotlin"]` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `ui.default_theme` | Das Thema, das die Oberfläche benutzt, bis Sie eines wählen: hell, petrol oder dunkel. | eines von: `hell`, `petrol`, `dunkel` | `petrol` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `ui.dir` | Der Ordner mit der gebauten Oberfläche. Ein relativer Ordner wird neben dem Programm gesucht, dann im aktuellen Ordner. | Text | `ui` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `ui.launch_code_seconds` | Wie lange ein einmaliger Startcode gültig bleibt, in Sekunden. | ganze Zahl | `60` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `ui.level2_poll_max_seconds` | Wie lange der Bildschirm Projekte weiterfragt, in Sekunden. Danach hört er auf und bietet den Schalter wieder an. | ganze Zahl | `300` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `ui.level2_poll_seconds` | Wie oft der Bildschirm Projekte nach dem Zustand von Stufe 2 fragt, solange das Bestätigungsfenster offen ist, in Sekunden. | ganze Zahl | `2` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |

## Projekte

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `projects.stale_hint` | Liegen die neuesten Scans der Unterprojekte, die eine Seite zusammen zeigt (etwa die Brücken eines Hauptprojekts), weiter als so viele Tage auseinander, weist die Seite darauf hin, dass einer älter ist. | ganze Zahl | `1` | nicht in der App: Konfigurationsdatei |

## Scan

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `scan.excluded_folders` | Ordnernamen, die nie gescannt werden, in jeder Tiefe. Der Ordner .claude enthält die Einstellungen von Coding-Agenten und volle Kopien des Projekts, die jeden Fund verdoppeln würden. | Liste von Texten | `["bin", "obj", ".git", ".claude", "node_modules", "target", "dist"]` | nicht in der App: Konfigurationsdatei |
| `scan.header_language` | Die Sprache, in der eine Headerdatei mit der Endung .h gelesen wird. auto entscheidet nach dem Projekt: C++, wenn es C++-Dateien und keine C-Dateien hat, sonst C. c oder cpp legt die Sprache für das ganze Projekt fest. | eines von: `auto`, `c`, `cpp` | `auto` | App: ab nächstem Scan |
| `scan.max_candidates` | Stufe 1 gibt eine Stelle im Code auf, deren Name allein auf mehr als so viele Symbole passt, weil sie bei keinem davon eine sichere Verwendung ist. Stufe 2 löst solche Stellen genau auf. | ganze Zahl | `100` | Projektdatei: nur senken; App: ab nächstem Scan |
| `scan.max_left_out_listed` | Höchstzahl der Dateien, die ein Scan beim Namen nennt, wenn er sie auslassen musste (falsche Kodierung, Zeitgrenze, nicht lesbar). Die übrigen zählt die Zusammenfassung. | ganze Zahl | `20` | App: ab nächstem Scan |
| `scan.max_memory_mb` | Höchster Speicher in Megabyte, den ein Scan zu dem hinzufügen darf, was das Programm beim Start hielt. Ein Scan, der mehr braucht, wird abgebrochen und hinterlässt keinen Snapshot. | ganze Zahl | `16384` | Projektdatei: nur senken; App: ab nächstem Scan |
| `scan.max_scope_entries` | Höchstzahl der Einträge (Sprachen und Ordner zusammen), die der Umfang eines Projekts ausschließen darf. | ganze Zahl | `200` | App: ab nächstem Scan |
| `scan.max_signature_chars` | Längste Signatur eines Symbols in Zeichen. Eine längere, etwa bei einer großen Konstante, wird gekürzt und endet mit „…“. | ganze Zahl | `400` | App: ab nächstem Scan |
| `scan.max_source_mb` | Größte Gesamtgröße der Dateien einer Quelle in Megabyte. Eine größere Quelle wird abgelehnt. | ganze Zahl | `2048` | Projektdatei: nur senken; App: ab nächstem Scan |
| `scan.max_tsconfig_depth` | Höchstzahl der Konfigurationsdateien (`tsconfig.json`), die eine Kette von `extends` durchlaufen darf, wenn die Aliase der Importe gelesen werden. Eine längere Kette liefert keine Aliase, und ihre Importe bleiben einfache Namen. Höchstens 32. | ganze Zahl, höchstens 32 | `5` | App: ab nächstem Scan |
| `scan.max_workers` | Höchstzahl der Threads, die gleichzeitig Dateien analysieren. 0 heißt: einer je Kern. Ein kleinerer Wert lässt dem Rest des Rechners Kerne frei. | ganze Zahl | `0` | App: ab nächstem Scan |
| `scan.overview_depth` | Wie tief die Übersicht des Projektumfangs Ordner auflistet. Der Projektordner hat Tiefe 0. | ganze Zahl | `3` | App: ab nächstem Scan |
| `scan.overview_max_folders` | Höchstzahl der Ordner, die die Übersicht des Projektumfangs auflistet. Die übrigen werden nur gezählt. | ganze Zahl | `200` | App: ab nächstem Scan |
| `scan.parse_timeout_ms` | Zeitgrenze für das Einlesen einer Datei in Millisekunden. Eine Datei, die länger braucht, bleibt im Scan außen vor. | ganze Zahl | `5000` | Projektdatei: nur senken; App: ab nächstem Scan |

## Scans

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `scans.recent_count` | Die Liste „Letzte Scans“ eines Projekts zeigt so viele der neuesten Scans, nie mehr (die behaltenen Snapshots sind davon unabhängig). Ein Projekt kann in der Karte „Behaltene Scans“ eine eigene Zahl wählen. | ganze Zahl | `5` | – |
| `scans.recent_max` | Die größte Zahl letzter Scans, auf die ein Projekt eingestellt werden darf. Ein höherer Standard hebt die Grenze an. | ganze Zahl | `50` | – |

## Snapshots

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `snapshots.warn_size_mb` | Der Reiter Scan warnt, wenn die Datei eines Projekts größer als so viele Megabyte ist. Löschen Sie Snapshots in der Liste und nutzen Sie „Datei verkleinern“, um sie zu verkleinern. | ganze Zahl | `2048` | – |

## Stufe 2

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `level2.compile_commands` | Wo die Compile-Datenbank eines C- oder C++-Projekts liegt: Dateien unterhalb des Projektordners, mit / als Trenner (out/debug/compile_commands.json), höchstens 8. Sie werden in dieser Reihenfolge vor compile_commands.json und build/compile_commands.json gesucht; die erste vorhandene Datei wird geprüft und im Container verwendet. Wird nur aus der Benutzerdatei und von der Kommandozeile gelesen. | Liste von Texten | leer | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `level2.confirm_window_cooldown_seconds` | Pause in Sekunden, nachdem das Bestätigungsfenster für Stufe 2 vom Bildschirm Projekte aus geöffnet wurde. Während der Pause wird für kein Projekt ein anderes Fenster geöffnet. Wird nur aus der Benutzerdatei und von der Kommandozeile gelesen. | ganze Zahl | `30` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `level2.enabled` | Der Hauptschalter für Stufe 2. Stufe 2 führt die Build-Werkzeuge eines Projekts aus, deshalb ist sie standardmäßig aus, und jedes Projekt braucht Ihre einmalige Bestätigung, bevor ein Indexer startet. Wird nur aus der Benutzerdatei und von der Kommandozeile gelesen. | an oder aus | aus | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `level2.indexer_memory_mb.<indexer>` | Höchster Speicher in Megabyte für einen Indexer, nach seinem Namen (rust-analyzer, scip-dotnet, scip-java, scip-python, scip-typescript). 0 heißt: der Indexer folgt level2.max_memory_mb. Ein großes TypeScript-Projekt braucht weit mehr als die anderen Indexer. Wird nie aus der Projektdatei gelesen. | ganze Zahl | `0` | nicht in der Projektdatei; App: Reiter Analyse, ab nächstem Scan |
| `level2.max_created_symbols` | Höchstzahl der Symbole, die ein Index Stufe 2 anlegen lassen darf, etwa die Typen, die ein Makro erzeugt. Ein Index, der mehr will, scheitert als Ganzes mit RES-303, nichts davon wird gespeichert und der Scan behält Stufe 1. Höchstens 10 000 000. | ganze Zahl, höchstens 10000000. | `100000` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.max_index_bytes` | Größte Indexdatei in Bytes, die Stufe 2 liest. Eine größere wird mit RES-501 abgelehnt und der Scan behält Stufe 1. Höchstens 4 GiB; die Datei wird ganz in den Speicher des Programms gelesen. | ganze Zahl, höchstens 4294967296 | `268435456` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.max_memory_mb` | Höchster Speicher in Megabyte, den ein Indexer und seine Kindprozesse zusammen belegen dürfen. Mehr führt zu RES-504 und der Scan behält Stufe 1. Ein Indexer mit eigener Grenze in der Tabelle darunter nutzt diese. Höchstens 1 048 576 (1 TiB). | ganze Zahl, höchstens 1048576 | `4096` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.max_output_bytes` | Höchstzahl der Bytes, die ein Indexer insgesamt schreiben darf, Konsolenausgabe und Dateien im temporären Ordner. Mehr führt zu RES-503 und der Scan behält Stufe 1. Höchstens 16 GiB; nicht unter der Indexgröße. | ganze Zahl, höchstens 17179869184 | `536870912` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.max_parallel_runs` | Höchstzahl der Läufe von Stufe 2 gleichzeitig über alle Projekte, von 1 bis 8. Ein Scan ohne freien Platz behält Stufe 1 und meldet den Grund „busy“. Ein höherer Wert braucht mehr Speicher und Kerne. | ganze Zahl, zwischen 1 und 8. | `1` | nicht in der Projektdatei |
| `level2.min_language_share` | Kleinster Anteil von 0 bis 1 an den Codezeilen des Projekts, den eine Sprache haben muss, damit ein gescheiterter Import von Stufe 2 als Fehler (RES-302) zählt. Hat die Sprache weniger (zum Beispiel ein paar Hilfsskripte neben dem eigentlichen Code), meldet der Scan den Hinweis RES-305 und behält Stufe 1. 0 schaltet die Prüfung ab. | Zahl | `0.05` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.min_mapped` | Anteil von 0 bis 1 der Verwendungen von Projektsymbolen, die der Index auf Symbole des Scans abbilden können muss. Ein kleinerer Anteil führt zu RES-302 und der Scan behält Stufe 1. Zum Herausfinden, wie viel ein Index abbildet, lässt sich der Wert senken; ein niedriger Wert nimmt auch schwache Indexe an. | Zahl | `0.5` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.min_project_uses` | Wenigste Verwendungen von Projektsymbolen, die ein Index enthalten muss, damit Stufe 2 für die Sprache ein Urteil abgibt. Bei weniger (zum Beispiel ein paar Hilfsskripte neben dem eigentlichen Code) meldet der Scan den Hinweis RES-305 statt eines Fehlers und behält Stufe 1. 0 schaltet die Prüfung ab. | ganze Zahl | `20` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.runtime` | Wo die Indexer laufen: native startet sie als Programme Ihres Rechners, container lässt jeden in einem Container von Docker oder Podman laufen, ohne Netz und nur mit einer Kopie des Projekts. Eine Sprache ohne Container-Abbild wird dann nicht indexiert. Wird nur aus der Benutzerdatei und von der Kommandozeile gelesen. | eines von: `native`, `container` | `native` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |
| `level2.timeout_seconds` | Längste Laufzeit eines Indexers in Sekunden. Danach wird er samt Kindprozessen beendet und der Scan behält Stufe 1 (RES-502). Höchstens 43 200 (12 Stunden). | ganze Zahl, höchstens 43200 | `900` | nicht in der Projektdatei; App: ab nächstem Scan |
| `level2.ui_cooldown_seconds` | Pause in Sekunden nach einem Lauf von Stufe 2, den der Browser gestartet hat und der auf irgendeine Weise geendet hat, bevor dasselbe Projekt vom Browser aus einen weiteren starten darf. Die Kommandozeile wird nicht ausgebremst. Mindestens 10. Wird nur aus der Benutzerdatei und von der Kommandozeile gelesen. | ganze Zahl, mindestens 10. | `60` | nicht in der Projektdatei; in der App gesperrt: sicherheitsrelevant |

## Ungenutzter Code

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `unused.ignore` | Symbole ohne Verwendung, die absichtlich bleiben. Jeder Eintrag nennt Dateipfade und Symbole (Globs, mindestens eines) und einen Pflichtgrund. Sie stehen in der Projektdatei. | Liste von Texten | leer | nicht in der App: Konfigurationsdatei |

## Vergleich

| Schlüssel | Bedeutung | Mögliche Werte | Standard | Gesetzt in (nur Abweichungen) |
| --- | --- | --- | --- | --- |
| `compare.base_fetch_max_bytes` | Höchstmenge in Byte, die das Holen einer Basis vom Server laden darf. | ganze Zahl | `536870912` | nicht in der Projektdatei |
| `compare.base_fetch_seconds` | Höchstdauer in Sekunden, um eine Basis vom Server zu holen, wenn die lokale Kopie sie noch nicht hat. | ganze Zahl | `120` | nicht in der Projektdatei |
| `compare.base_scan_max_bytes` | Höchstgröße des ganzen Baums einer Basis in Byte. Vor dem Schreiben muss mindestens das Doppelte davon auf dem Datenträger frei sein. | ganze Zahl | `2147483648` | nicht in der Projektdatei |
| `compare.base_scan_max_depth` | Größte Ordnertiefe im Baum einer Basis. | ganze Zahl | `64` | nicht in der Projektdatei |
| `compare.base_scan_max_entries` | Höchstzahl der Einträge (Dateien und Ordner) im Baum einer Basis, die gelesen werden, bevor er in den Arbeitsordner geschrieben wird. Ein größerer Baum stoppt den Scan der Basis. | ganze Zahl | `400000` | nicht in der Projektdatei |
| `compare.base_scan_max_file_bytes` | Höchstgröße einer einzelnen Datei einer Basis in Byte. Eine größere Datei stoppt den Scan der Basis. | ganze Zahl | `52428800` | nicht in der Projektdatei |
| `compare.base_scan_max_files` | Höchstzahl der Dateien im Baum eines alten Stands (Basis), der für einen Vergleich gescannt wird. Ein größerer Baum stoppt den Scan der Basis. | ganze Zahl | `200000` | nicht in der Projektdatei |
| `compare.base_scan_max_seconds` | Höchstdauer in Sekunden für das Schreiben des Baums einer Basis. | ganze Zahl | `300` | nicht in der Projektdatei |
| `compare.base_scan_per_hour` | Wie viele Scans einer Basis je Projekt und Stunde starten dürfen. | ganze Zahl | `6` | nicht in der Projektdatei |
| `compare.base_snapshots_kept` | Wie viele Snapshots gescannter Basen ein Projekt behält, mindestens 1. Ein weiterer ersetzt den ältesten. | ganze Zahl | `3` | nicht in der Projektdatei |
| `compare.max_lines` | Höchstzahl der Zeilen je Seite, bis zu der der Vergleich zweier Symbole die Zeilen einzeln vergleicht und die Unterschiede markiert. Eine längere Seite wird ohne Markierung gezeigt. | ganze Zahl, höchstens 10000 | `2000` | – |
| `compare.max_symbols` | Höchstzahl der Symbole, die eine Liste eines Vergleichs (neu, entfernt, geändert, verschoben) enthält. Die Summen werden weiter gezählt. | ganze Zahl | `200` | – |
| `compare.max_usages` | Höchstzahl der aufgelisteten Verwendungen je Symbol, dessen Verwendungen eine Änderung brechen kann. Die Gesamtzahl wird weiter gezählt. | ganze Zahl | `50` | – |
| `compare.metric_loc_growth` | Ein Objekt wird nur markiert, wenn seine Zeilenzahl um mindestens so viele gewachsen ist. | ganze Zahl | `20` | – |
| `compare.metric_min_cc` | Kleinste Verschiebung der zyklomatischen Komplexität, die in der Liste der Kennzahlen-Änderungen als besser oder schlechter zählt. Eine kleinere ist Rauschen. | ganze Zahl | `2` | – |
| `compare.metric_min_ce` | Kleinste Verschiebung der ausgehenden Kopplung, die als besser oder schlechter zählt. | ganze Zahl | `2` | – |
| `compare.metric_min_instability` | Kleinste Änderung der Instabilität eines Moduls, die im Vergleich als besser oder schlechter zählt, in Tausendsteln (100 entspricht 0,10). Kleinere Änderungen werden nicht aufgelistet. | ganze Zahl | `100` | – |
| `compare.metric_min_mi` | Kleinste Verschiebung des Wartbarkeitsindex in Punkten, die als besser oder schlechter zählt. | ganze Zahl | `5` | – |
| `compare.risk_many_callers` | Ab so vielen direkten Aufrufern gilt ein geändertes Symbol in der Prüfung einer Änderung als viel benutzt. Das ist ein weicher Grund für die Stufe „mittel“. | ganze Zahl | `10` | – |
| `compare.risk_soft_for_medium` | Wie viele weiche Gründe ein geändertes Symbol in der Prüfung einer Änderung für die Stufe „mittel“ braucht. Ein harter Grund macht es immer „hoch“. | ganze Zahl | `2` | – |
