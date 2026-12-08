# Entwurfsmuster

Die Seite **Entwurfsmuster** (unterer Teil der linken Leiste, über dem Log) erklärt die gängigen Entwurfsmuster, eine Lektion je Muster. Sie braucht weder ein Projekt noch einen Scan; Lektionen, Diagramme und das Ausprobieren funktionieren auch ohne Verbindung zum Server, nur die Farben des Codes brauchen ihn (ohne ihn steht der Code ungefärbt da).

## Eine Lektion

Wähle ein Muster in der Liste. Alle 16 Muster haben eine Lektion; jede hat fünf Schritte: Ausgangslage, Schnittstelle, Verdrahtung, Aufruf und Folgen. Die Schrittleiste oben führt durch sie; ebenso die Knöpfe **Zurück** und **Weiter** und die Pfeiltasten, wenn ein Schritt den Fokus hat.

Jeder Schritt zeigt drei Dinge:

- den Text des Schritts, darunter das Diagramm, in dem die Kästchen und Pfeile des Schritts in der Akzentfarbe gezeichnet sind;
- den Code des Beispiels in Rust, TypeScript oder Python, mit den Zeilen des Schritts markiert und mit der Syntax der Sprache eingefärbt;
- den Schalter **Ohne Muster / Mit Muster**, der das Beispiel vor und nach dem Muster zeigt. In der Ansicht, um die es im Schritt nicht geht, ist nichts markiert.

## Ausprobieren

Unter den Schritten listet der Teil **Ausprobieren** die Teile des Beispiels als Schalter auf. Schalte Teile an und aus und drücke **Beispiel ausführen**. Es wird nichts ausgeführt: Die Lektion zeigt nur Zeile für Zeile, was das Beispiel täte, und nennt einen Teil, der aus ist, als übersprungen. Ein Schalter löscht das letzte Ergebnis.

## Was die Lektionen nicht sind

Ein Muster ist ein Weg, ein wiederkehrendes Problem zu lösen, kein Gütesiegel; die Lektionen sagen, wann ein Muster passt und wann nicht. Die Beispiele sind klein und erfunden und stammen nicht aus deinem Projekt.

## Muster im Projekt

Die Seite **Muster im Projekt** hat einen eigenen Eintrag im oberen Teil der linken Leiste. Sie braucht ein geöffnetes Projekt: Ohne eines ist der Eintrag ausgegraut und sagt im Tooltip, warum, und ein noch nicht gescanntes Projekt zeigt einen Hinweis statt der Liste.

Die Seite listet die Stellen im neuesten Snapshot, an denen die Struktur wie ein Muster aussieht: das Muster, das Symbol, seinen Pfad, seine Rolle (zum Beispiel Basis, Variante, Halter, Hülle) und die Sicherheit.

- Der Musterfilter schränkt die Liste ein, und der Zählknopf neben einem Muster im Katalog öffnet die Seite für dieses Muster.
- Ein Klick auf eine Zeile zeigt die Rollen der ganzen Stelle in der Spalte rechts.
- Ein Klick auf den Namen eines Symbols öffnet es im Explorer.

Ein Muster, dessen Regel noch nicht an öffentlichen Projekten gemessen ist (zunächst alle außer Decorator und Factory Method), wird nie als sicher gezeigt: Seine Stellen sind **wahrscheinlich** und tragen die Marke **experimentell**.

- **certain** (sicher) heißt: Struktur und ein Namenshinweis (etwa `Observer` oder `Factory`) passen zusammen.
- **probable** (wahrscheinlich) heißt: nur die Struktur passt.

Das ist eine Näherung aus den direkten Beziehungen des Scans, kein Urteil und kein Gütesiegel: Eine Stelle kann ein anderes Muster sein als das genannte, und ein Muster kann vorhanden sein, ohne gefunden zu werden. Sprachen, deren Muster nicht beurteilt werden, stehen unter der Tabelle.

Dieselbe Liste gibt es in der Konsole als `codeskimr patterns` und für Agenten als MCP-Werkzeug `find_patterns`.
