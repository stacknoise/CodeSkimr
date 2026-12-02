# Entwurfsmuster

Die Seite **Entwurfsmuster** (linke Leiste, unter den Notizen) erklärt die gängigen Entwurfsmuster, eine Lektion je Muster. Sie braucht weder ein Projekt noch einen Scan; Lektionen, Diagramme und das Ausprobieren funktionieren auch ohne Verbindung zum Server, nur die Farben des Codes brauchen ihn (ohne ihn steht der Code ungefärbt da).

## Eine Lektion

Wähle ein Muster in der Liste. Jede Lektion hat fünf Schritte: Ausgangslage, Schnittstelle, Verdrahtung, Aufruf und Folgen. Die Schrittleiste oben führt durch sie; ebenso die Knöpfe **Zurück** und **Weiter** und die Pfeiltasten, wenn ein Schritt den Fokus hat.

Jeder Schritt zeigt drei Dinge:

- den Text des Schritts, darunter das Diagramm, in dem die Kästchen und Pfeile des Schritts in der Akzentfarbe gezeichnet sind;
- den Code des Beispiels in Rust, TypeScript oder Python, mit den Zeilen des Schritts markiert und mit der Syntax der Sprache eingefärbt;
- den Schalter **Ohne Muster / Mit Muster**, der das Beispiel vor und nach dem Muster zeigt. In der Ansicht, um die es im Schritt nicht geht, ist nichts markiert.

## Ausprobieren

Unter den Schritten listet der Teil **Ausprobieren** die Teile des Beispiels als Schalter auf. Schalte Teile an und aus und drücke **Beispiel ausführen**. Es wird nichts ausgeführt: Die Lektion zeigt nur Zeile für Zeile, was das Beispiel täte, und nennt einen Teil, der aus ist, als übersprungen. Ein Schalter löscht das letzte Ergebnis.

## Was die Lektionen nicht sind

Ein Muster ist ein Weg, ein wiederkehrendes Problem zu lösen, kein Gütesiegel; die Lektionen sagen, wann ein Muster passt und wann nicht. Die Beispiele sind klein und erfunden und stammen nicht aus deinem Projekt. Die Stellen in deinem eigenen Code, an denen ein Muster vorkommt, werden noch nicht gezeigt.
