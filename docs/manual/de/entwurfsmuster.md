# Entwurfsmuster

Die Seite **Entwurfsmuster** (der letzte Punkt im oberen Teil der linken Leiste) erklärt die gängigen Entwurfsmuster, eine Lektion je Muster (ADR 0152). Sie braucht kein Projekt und keinen Scan, und die Lektionen funktionieren ohne Verbindung zum Server: Diagramme, Schritte und Ausprobieren sind Teil des Programms. Nur die Farben des Codes kommen vom Server; ohne sie wird der Code ungefärbt gezeigt.

![Die Seite „Entwurfsmuster“ mit einer Lektion](../../screenshots/patterns/ui-patterns-petrol.png)

## Die Lektionen

Die Liste links ordnet die Muster nach Kategorie: **Erzeugung**, **Struktur** und **Verhalten**. Heute gibt es fünf Lektionen: Observer, Strategy, Factory Method, Singleton und Decorator. Weitere folgen.

Eine Lektion erklärt ein Muster in fünf Schritten: Ausgangslage, Schnittstelle, Verdrahtung (die Varianten, der Zugang oder das echte Objekt, je nach Muster), der Aufruf und die Folgen. Unter dem Titel sagt die Lektion, **wann es passt** und **wann nicht**.

- **Schritte.** Die Knöpfe **Zurück** und **Weiter** oder die Pfeiltasten gehen die Schritte entlang. Jeder Schritt markiert im Diagramm die Kästen und Pfeile, um die es geht, und im Code die betreffenden Zeilen.
- **Code.** Das Beispiel wird in Rust, TypeScript oder Python gezeigt; die Sprache wählen Sie über dem Code. Der Schalter **Ohne Muster / Mit Muster** zeigt den Code davor und danach: Der erste zeigt das Problem, der zweite die Lösung, und nur der zweite markiert Zeilen. Die Beispiele sind erfunden und kurz; sie sind zum Lesen da, nicht zum Kopieren in ein Projekt.
- **Ausprobieren.** Der Teil „Ausprobieren“ listet die Teile des Beispiels als Schalter. Schalten Sie Teile an und aus und drücken Sie **Beispiel ausführen**: Die Lektion sagt, was das Beispiel tun würde, etwa dass ein ausgeschalteter Teil kein Ereignis bekommt. Es wird nichts ausgeführt. Ändert man einen Schalter, verschwindet das frühere Ergebnis, und **Zurücksetzen** beginnt von vorn.

Lektion, Schritt, Sprache und Schalter bleiben erhalten, solange das Programm läuft; Sie können die Seite also verlassen und zurückkommen. Gespeichert werden sie nicht.

Die Seite sieht Ihren Code noch nicht an. Die Muster in einem Projekt zu finden ist geplant und wird in dieses Kapitel aufgenommen, sobald es das gibt.
