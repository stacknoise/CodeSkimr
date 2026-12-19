# Entwurfsmuster

Zwei Seiten gehören zu den Entwurfsmustern: der Katalog **Entwurfsmuster** mit einer Lektion je Muster und die Seite **Muster im Projekt**, die Fundstellen in Ihrem eigenen Code zeigt.

## Eine Lektion

Die Seite **Entwurfsmuster** erklärt die gängigen Entwurfsmuster, eine Lektion je Muster. Sie braucht weder ein Projekt noch einen Scan. Lektionen, Diagramme und das Ausprobieren funktionieren auch ohne Verbindung zum Server, nur die Farben des Codes brauchen ihn.

### So öffnen

Wählen Sie in der linken Leiste, im unteren Teil über dem Log, den Eintrag **Entwurfsmuster**. Wählen Sie dann ein Muster in der Liste.

### Aufbau

Alle 17 Muster haben eine Lektion mit fünf Schritten: Ausgangslage, Schnittstelle, Verdrahtung, Aufruf und Folgen. Jeder Schritt zeigt drei Dinge:

- den Text des Schritts, darunter das Diagramm, in dem die Kästchen und Pfeile des Schritts in der Akzentfarbe gezeichnet sind;
- den Code des Beispiels in Rust, TypeScript oder Python, mit den Zeilen des Schritts markiert;
- den Schalter **Ohne Muster / Mit Muster**, der das Beispiel vor und nach dem Muster zeigt.

### Bedienung

- Die Schrittleiste oben führt durch die Schritte; ebenso die Knöpfe **Zurück** und **Weiter** und die Pfeiltasten, wenn ein Schritt den Fokus hat.
- Der Schalter **Ohne Muster / Mit Muster** wechselt die Ansicht des Beispiels. In der Ansicht, um die es im Schritt nicht geht, ist nichts markiert.
- Unter den Schritten listet der Teil **Ausprobieren** die Teile des Beispiels als Schalter auf. Schalten Sie Teile an und aus und drücken Sie **Beispiel ausführen**. Es wird nichts ausgeführt: Die Lektion zeigt nur Zeile für Zeile, was das Beispiel täte, und nennt einen Teil, der aus ist, als übersprungen. Ein Schalter löscht das letzte Ergebnis.

### Was Sie ablesen können

| Frage                            | Antwort                                                                                                                         |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Welches Problem löst das Muster? | Der Schritt „Ausgangslage“ zeigt den Code ohne Muster und was daran schwierig ist.                                              |
| Wie sieht die Lösung aus?        | Die Schritte „Schnittstelle“ und „Verdrahtung“ zeigen im Diagramm und im Code, welche Teile es gibt und wie sie verbunden sind. |
| Wie wird es benutzt?             | Der Schritt „Aufruf“ zeigt, wie der Code das Muster verwendet.                                                                  |
| Wann passt es, wann nicht?       | Der Schritt „Folgen“ nennt Vorteile und Preis des Musters.                                                                      |

### Beispiel

Sie lesen die Lektion **Observer**. Im Schritt „Ausgangslage“ ruft ein Sender jeden Empfänger von Hand auf. Im Schritt „Verdrahtung“ sehen Sie im Diagramm, dass der Sender nur noch eine Liste von Beobachtern kennt. Schalten Sie unter **Ausprobieren** einen Beobachter aus und führen Sie das Beispiel aus: Die Lektion nennt ihn als übersprungen, die anderen werden benachrichtigt.

### Grenzen

Ein Muster ist ein Weg, ein wiederkehrendes Problem zu lösen, kein Gütesiegel; die Lektionen sagen, wann ein Muster passt und wann nicht. Die Beispiele sind klein und erfunden und stammen nicht aus Ihrem Projekt.

## Muster im Projekt

Die Seite **Muster im Projekt** listet die Stellen im neuesten Snapshot, an denen die Struktur wie ein Muster aussieht.

### So öffnen

Wählen Sie in der linken Leiste im oberen Teil den Eintrag **Muster im Projekt**. Er braucht ein geöffnetes Projekt: Ohne eines ist der Eintrag ausgegraut und sagt im Tooltip, warum. Ein noch nicht gescanntes Projekt zeigt einen Hinweis statt der Liste.

### Aufbau

Die Tabelle zeigt je Fundstelle das Muster, das Symbol, seine Datei, seine Rolle (zum Beispiel Basis, Variante, Halter, Hülle) und die Sicherheit. Rechts steht eine Spalte mit den Rollen der gewählten Stelle.

### Bedienung

- Das Auswahlfeld **Sprache** zeigt nur Stellen in Dateien einer Programmiersprache des Projekts.
- Der Musterfilter schränkt die Liste ein, und der Zählknopf neben einem Muster im Katalog öffnet die Seite für dieses Muster.
- Ein Klick auf eine Zeile zeigt die Rollen der ganzen Stelle in der Spalte rechts.
- Ein Klick auf den Namen eines Symbols öffnet es im Explorer.
- Dieselbe Liste gibt es in der Konsole als `codeskimr patterns` und für Agenten als MCP-Werkzeug `find_patterns`.

### Was Sie ablesen können

| Frage                               | Antwort                                                                                                                                                                                                                                                                   |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wo im Code steckt ein Muster?       | Die Spalten Symbol und Datei nennen die Stelle.                                                                                                                                                                                                                           |
| Welche Rolle spielt ein Symbol?     | Die Spalte Rolle, etwa Basis, Variante, Halter oder Hülle.                                                                                                                                                                                                                |
| Wie verlässlich ist der Fund?       | **certain** (sicher): Struktur und ein Namenshinweis wie `Observer` oder `Factory` passen zusammen. **probable** (wahrscheinlich): nur die Struktur passt.                                                                                                                |
| Warum ist ein Fund „experimentell“? | Die Regel des Musters ist noch nicht an öffentlichen Projekten gemessen (zurzeit alle Muster; Decorator und Factory Method wurden mit den neuen Regeln wieder zurückgesetzt). Solche Stellen sind nie sicher, sondern **wahrscheinlich** mit der Marke **experimentell**. |

### Beispiel

Sie filtern auf **Decorator**. Eine Zeile zeigt eine Klasse mit der Rolle „Hülle“ und der Sicherheit **certain**, weil ihr Name auf `Decorator` endet. Ein Klick auf die Zeile zeigt rechts die Rollen der ganzen Stelle, ein Klick auf den Namen öffnet die Klasse im Explorer.

### Grenzen

Strategie, Beobachter, Zustand, Befehl und Dekorierer brauchen Verhalten, das ersetzt wird: Die Varianten müssen eine Methode der Basis überschreiben. Eine Hierarchie von Ausnahmen oder von Datenklassen ist daher kein Muster. Eine Basisklasse gilt nur mit einem Namen wie `Strategy` oder `Policy` als Strategie, eine Schnittstelle braucht ihn nicht. In Python und TypeScript ist eine Klasse, die alle Methoden eines `Protocol` oder einer Schnittstelle hat, auch dann eine Variante, wenn sie ihn nie nennt. Eine Fabrik ist ein Typ mit einem Member `create`, `make` oder `build`, dessen Rückgabetyp eine Basis mit mehreren Varianten ist. Auch eine Funktion mit einem solchen deklarierten Rückgabetyp zählt (etwa `create_store`). Ein Repository braucht einen Namen wie `Repository` oder `Store`. Eine Strategie, ein Zustand oder ein Befehl mit solchem Namen und mindestens zwei Varianten wird auch gefunden, wenn kein Typ die Basis hält (die Basis wird etwa nur von einer Fabrikfunktion oder vom Aufrufer gewählt). Ein Zustand darf auch eine versiegelte Hierarchie ohne Methoden sein, wenn die Basis `State` oder `Status` im Namen trägt. Ein Singleton ist ein Typ mit versteckter Konstruktion und statischem Zugriff, eine Klasse mit statischem Zugriff neben dem Feld, das die Instanz hält (in Python etwa `_instance` und eine `@classmethod instance`), oder ein statischer Typ wie ein Kotlin-`object` mit einem Namen wie `Registry` oder `Singleton`. JavaScript hat keine Typangaben, deshalb werden dort nur Formen gefunden, die keine brauchen (Template Method, Factory Method, Abstract Factory, Iterator, Singleton, Builder).

Das ist eine Näherung aus den direkten Beziehungen des Scans, kein Urteil und kein Gütesiegel: Eine Stelle kann ein anderes Muster sein als das genannte, und ein Muster kann vorhanden sein, ohne gefunden zu werden. Sprachen, deren Muster nicht beurteilt werden, stehen unter der Tabelle.
