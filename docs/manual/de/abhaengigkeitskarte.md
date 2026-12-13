# Abhängigkeitskarte

Die Abhängigkeitskarte zeigt die **Schichten** des aktiven Projekts als Kästen und wie sie voneinander abhängen. Sie beantwortet: Hält sich das Programm an seine Architektur, und wo nicht?

Sie braucht Schichten. Legen Sie sie in der Oberfläche fest (der Hinweis auf der leeren Karte führt dorthin) oder in `.codeskimr.toml` ([Projekte und Scan](projekte-und-scan.md#schichten)) und scannen Sie neu. Ohne Schichten steht auf dem Bildschirm „Keine Schichten zu zeigen“.

Die Seite hat mehrere Ansichten, die alle gleich beschrieben sind: Wozu sie dient, wie Sie sie öffnen, wie Sie sie bedienen, was Sie ablesen können und ein Beispiel.

| Ansicht                                               | Ebene                 | Wozu                                                                 |
| ----------------------------------------------------- | --------------------- | -------------------------------------------------------------------- |
| [Karte](#karte)                                       | Schichten             | Hält sich das Projekt an seine Schichtung?                           |
| [Module](#module)                                     | Module                | Wo ist es sicher zu ändern, wo riskant, wo gibt es Zyklen?           |
| [Matrix](#matrix)                                     | Module (oder Dateien) | Welches Modul nutzt welches, mit genauen Zahlen?                     |
| [Gebündelte Kanten](#gebündelte-kanten)               | Module (oder Dateien) | Wie sieht die Kopplung im ganzen Projekt aus?                        |
| [Bild der Schichten](#bild-der-schichten)             | Schichten             | Welche Schicht darf was, für Menschen, die nicht in Tabellen denken? |
| [Pfad](#pfad)                                         | Jede                  | Wie kommt der Code von einem Symbol zu einem anderen?                |
| [Namespaces und Typ-Fokus](#namespaces-und-typ-fokus) | Namespaces, Typ-Fokus | Wer nutzt einen Namensraum oder Typ, und was nutzt er?               |

## Karte

Die Karte zeigt jede Schicht als Kasten und jede Abhängigkeit zwischen Schichten als Linie. Sie ist die Ansicht für die Frage, ob sich das Projekt an seine Schichtung hält.

![Die Abhängigkeitskarte mit ihren Schichten](../../screenshots/visual/graph-petrol.png)

### So öffnen

Öffnen Sie in der linken Leiste **Abhängigkeiten**. Die Ebene „Schichten“ und die Ansicht „Karte“ sind die Vorgabe.

### Aufbau

- Ein Kasten je Schicht, eine Zeile je Schicht, äußere Schichten oben (die Reihenfolge Ihrer `[[layers]]`). Zwischen den Schichtbändern ist ein kleiner Abstand.
- Das Seitenpanel rechts ist immer da: Ohne Auswahl steht dort „Nichts ausgewählt“, und die Karte springt beim Auswählen oder Abwählen nicht mehr.
- Eine Linie zwischen zwei Kästen heißt „nutzt“. Ihre Beschriftung zählt die Verweise dahinter.
- Nutzen sich zwei Schichten gegenseitig, laufen die beiden Linien nebeneinander, jede mit eigener Zahl.
- Gestrichelte Linien sind wahrscheinliche Abhängigkeiten. Sie sind dünn und grau und werden nur gelb, wo sie den gewählten Kasten berühren.
- Linien gegen die festgelegte Schichtung sind in der Verstoßfarbe markiert, und die Legende zeigt, wie viele es sind. Ein Hinweis oben listet die Verstöße („Anzeigen“ wählt sie aus).
- Linien, die zu einem Zyklus gehören, sind nur bei einer Auswahl markiert, und zwar nur die, die das gewählte Modul berühren. Ohne Auswahl bleiben sie grau.
- Das Layout berechnet CodeSkimr selbst (geschichtetes Zeichnen), sodass dasselbe Projekt immer dasselbe Bild ergibt.

### Bedienung

- Das Mausrad zoomt; Ziehen mit der linken Maustaste auf dem freien Grund (oder mit der Mittelmaustaste oder gehaltener `Leertaste`) verschiebt; `F` (oder der Knopf „Einpassen“) passt die Karte ins Fenster ein.
- Ein Klick auf einen Kasten wählt ihn. Seine Linien sind nach Richtung gefärbt („Nutzt“ und „Genutzt von“), alle übrigen werden schwach. Das Seitenfeld zeigt die Schicht, ihre Zahl der Verweise, was sie **nutzt** und wovon sie **genutzt wird**, jeweils mit der Anzahl.
- Ein zweiter Klick auf den gewählten Kasten hebt die Auswahl auf. Sie bleibt, solange das Browserfenster offen ist.
- Kästen, die mit dem gewählten nicht verbunden sind, treten zurück (sie werden blass; Darüberfahren oder Fokus macht einen wieder voll sichtbar).
- `Enter` bei gewählter Schicht öffnet den Explorer für das Projekt.
- Die Legende erklärt jede Linienart, auch die dünnen grauen („übrige Abhängigkeit“). Ein Klick auf einen Legendeneintrag blendet diese Linienart aus; der Eintrag wird grau und durchgestrichen, ein zweiter Klick bringt sie zurück. Die Summen unter der Karte zählen weiter alle Linien.

Die Ebenen und das Menü „Anzeige“ gelten für alle Ansichten und stehen unter [Ebenen und Anzeige](#ebenen-und-anzeige).

### Was Sie ablesen können

| Frage                                                | Antwort                                                                                                                                                                             |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Hält sich das Projekt an seine Schichtung?           | Es gibt keine rote Linie. Jede rote Linie ist eine Abhängigkeit, die die Schichtregel verbietet; die Zahl daran sagt, an wie vielen Stellen.                                        |
| Welche Schicht ist die Grundlage, welche die Spitze? | Eine Schicht, von der viele Linien ausgehen, aber in die nur wenige führen, steht oben. Eine Schicht, in die viele Linien führen, trägt die anderen: Änderungen dort treffen viele. |
| Wie eng sind zwei Schichten verzahnt?                | Zwei Linien nebeneinander mit Zahlen in beide Richtungen heißen: Beide Schichten nutzen sich gegenseitig. Das ist oft der erste Schritt zu einem Zyklus.                            |
| Was trifft eine Änderung in einer Schicht?           | Wählen Sie den Kasten. „Genutzt von“ nennt die Schichten, die eine Änderung dort zu spüren bekommen.                                                                                |

### Beispiel

Ein Projekt hat die Schichten `ui`, `service` und `data`, und `ui` darf nur `service` nutzen. Sie sehen eine rote Linie von `ui` nach `data` mit der Zahl 7. Wählen Sie den Kasten `ui`: Das Seitenfeld nennt `data` unter „Nutzt“, und „Anzeigen“ im Hinweis oben wählt die Verstöße aus. Sieben Stellen in der Oberfläche greifen also an `service` vorbei auf die Daten zu; diese sieben Stellen sind Ihre Aufgabenliste.

## Module

Die Ansicht „Module“ zeigt die Namespaces des Projekts als Module, ein Kasten je Modul in der Zeile seiner Schicht. Sie ist die Ansicht für die Frage, wo eine Änderung sicher ist und wo nicht.

### So öffnen

Wählen Sie in der Werkzeugleiste die Ebene **Module**.

### Aufbau

Das Feld rechts hat eine Tabelle und drei Listen:

- **Tabelle.** Je Modul: an wie vielen Stellen in anderen Modulen es genutzt wird (`ein`), wie viele Stellen darin andere Module nutzen (`aus`), seine **Stabilität** `aus / (ein + aus)` und die Zahl seiner Typen. Gezählt werden Stellen im Code, nicht verschiedene Module oder Typen.
- **Zyklen.** Module, die sich im Ring voneinander abhängen. Zu jedem Zyklus steht, welche Abhängigkeiten man wegnimmt, um ihn zu beenden, die mit den wenigsten Stellen zuerst. Das ist ein Vorschlag nach der Zahl der zu ändernden Stellen, keine Aussage darüber, welche Richtung richtig ist.
- **Gegen die Schichtung** und **Auffällig.** Abhängigkeiten zwischen Modulen, die die Schichten nicht erlauben, und Module, die an vielen Stellen genutzt werden und von einem deutlich weniger stabilen Modul abhängen.

Stabilität 0 heißt: viele hängen vom Modul ab und es hängt von wenig ab, es sollte sich selten ändern; 1 heißt das Gegenteil. Ein Modul ohne jede Abhängigkeit hat keine.

### Bedienung

- Der Knopf „Die Stellen zeigen“ unter einer Abhängigkeit, die einen Zyklus beendet oder gegen die Schichtung geht, listet die Stellen dieser Abhängigkeit: Datei und Zeile, und welches Symbol des einen Moduls welches Symbol des anderen nutzt. Es sind höchstens `graph.max_places`; wie viele mehr es gibt, steht dabei.
- Code, der in keinem Namespace liegt (bei ABAP die Dateien direkt im Startordner, das Wurzelpaket), bildet das Modul **(Wurzel)**. Es wird wie jedes andere Modul aufgelistet, gezeichnet und gezählt, in Matrix, Karte, gebündelten Kanten und für Agenten; dort heißt es `(root)`.
- Mehr Module als `graph.max_modules` werden nicht gezeichnet und nicht aufgelistet (die am meisten verwendeten bleiben). Zyklen und die beiden Listen zählen immer alle Module.

Dieselben Zahlen gibt es auch außerhalb der Oberfläche:

| Wo            | Wie                                                                                                              |
| ------------- | ---------------------------------------------------------------------------------------------------------------- |
| Kommandozeile | `codeskimr modules` (`--json` für Skripte); `--from` und `--to` nennen eine Abhängigkeit und listen ihre Stellen |
| Agenten (MCP) | `get_dependencies` mit `level` `module`; `from_module` und `to_module` nennen eine Abhängigkeit                  |

### Was Sie ablesen können

| Frage                                 | Antwort                                                                                                                                                   |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wo ist es sicher zu ändern?           | Module mit Stabilität nahe 1 hängen von vielem ab und werden von wenigem genutzt, eine Änderung dort bleibt klein.                                        |
| Wo ist es riskant?                    | Module mit Stabilität nahe 0 werden von vielen genutzt; ändern Sie sie nur mit Bedacht.                                                                   |
| Was verhindert eine saubere Struktur? | Ein Zyklus zeigt Module, die sich nur zusammen verstehen und ändern lassen, und der Vorschlag nennt die Abhängigkeit, die sich am billigsten lösen lässt. |

### Beispiel

Das Modul `billing` hat `ein` 42 und `aus` 3, also Stabilität etwa 0,07: Es wird fast überall genutzt und braucht selbst kaum etwas. Planen Sie dort Änderungen an der öffentlichen Schnittstelle als Vorhaben mit Prüfliste, nicht nebenbei.

## Matrix

Die Matrix zeigt als Tabelle, welches Modul welches nutzt, mit der Zahl der Stellen in jedem Feld. Sie ist die Ansicht für genaue Zahlen und für Rückwege gegen die Schichtung.

![Die Matrix der Module mit dem gewählten Feld und seinem Seitenfenster](../../screenshots/matrix/matrix-petrol.png)

### So öffnen

Der Umschalter „Ansicht“ links in der Werkzeugleiste wechselt von der Karte zur **Matrix**. Die Matrix gibt es für die Ebene „Module“; auf einer anderen Ebene ist der Eintrag ausgegraut, und der Tooltip sagt warum.

### Aufbau

- Die Matrix hat dieselben Module als Zeilen und als Spalten. Eine Zeile nutzt eine Spalte, und die Zahl im Feld ist, wie viele Stellen sie nutzen. Die Zahl steht immer im Feld.
- Die Module sind nach Schichten gruppiert, zuerst die Schicht, die alle anderen nutzen, und innerhalb einer Schicht stehen die Module vorn, die nichts nutzen. Eine Abhängigkeit in der gewollten Richtung liegt darum unter der Diagonale, eine Abhängigkeit zurück darüber.
- Ein Feld, das die Schichten verletzt, ist rot, ein Feld in einem Zyklus hat einen orangen Rahmen, und die Farbe der übrigen Felder wird mit der Zahl der Verwendungen kräftiger.
- Eine Zeile unter der Überschrift zählt Module, Beziehungen, Verstöße und Zyklen.
- Die Matrix zeigt die Module der Ebene „Module“, höchstens `graph.max_modules` davon.

### Bedienung

Ein Klick (oder die Pfeiltasten) wählt ein Feld. Die Seitenleiste nennt dann:

- die beiden Module, die Zahl der Verwendungen und die Zahl in Gegenrichtung,
- ob die Beziehung erlaubt ist, zu einem Zyklus gehört oder ein Verstoß ist,
- die Schichten, und sie listet die Stellen im Code.

Die Seitenleiste listet außerdem jeden Verstoß gegen die Schichten als Knopf, der sein Feld wählt.

**Anzeige und Suche**

- „Nach Schichten gruppieren“ lässt sich ausschalten.
- Das Suchfeld markiert passende Module und blendet die anderen ab.
- „Als Markdown kopieren“ kopiert die Tabelle.
- Ab 60 Modulen klappt ein Druck auf den Namen einer Schicht sie ein; ein Knopf über der Tabelle zeigt sie wieder.

**Eine große Matrix lesen**

- Die Köpfe bleiben beim Scrollen im Bild: oben die Modulnamen, links Schicht, Name und Pfad. Eine Zeile zeigt den Namen eines Moduls und getrennt davon, grau, seinen Pfad; eine Spalte zeigt nur den Namen, und der Kopf ist so hoch, wie der längste Name braucht.
- Modulnamen stehen in Kurzform, der volle Pfad erscheint als Tooltip. Nur wenn zwei Module denselben Kurznamen haben, steht der Pfad ausgegraut darunter. Dasselbe gilt im Panel der gebündelten Kanten, dessen Modulliste nach Kurznamen sortiert ist; bei vielen Modulen wächst der Kreis, damit sich die Beschriftungen nicht überlappen.
- Zeile und Spalte unter dem Mauszeiger werden samt ihren Köpfen markiert, und der Tooltip eines Feldes nennt beide Module vollständig.
- „Zoom“ macht die Felder kleiner oder größer.
- „Nur Module mit Beziehungen“ lässt Module weg, die nichts nutzen und von nichts genutzt werden.
- Eine kleine Übersicht unten rechts (ab 30 Zeilen) zeigt die ganze Matrix mit dem Ausschnitt auf dem Bildschirm als Rahmen. Ein Klick darauf springt dorthin.

**Ordner.** Module, deren Namen denselben Pfad haben (`frontend.src.views.room` hat den Pfad `frontend.src.views`) und die in einer Schicht liegen, bilden einen Ordner.

- Ab 20 Modulen startet die Matrix mit zugeklappten Ordnern: eine Zeile und eine Spalte je Ordner, die Zahl ist die Summe der Verwendungen zwischen den Modulen zweier Ordner.
- Ein Klick auf den Namen eines Ordners klappt ihn auf und zeigt seine Module.
- Die beiden Symbole in der Ecke oben links der Matrix („Alle Ordner aufklappen“ und „Alle Ordner zuklappen“) tun das für alle. „Nach Ordnern gruppieren“ schaltet das Zuklappen ab.
- Ein Klick auf ein Feld eines zugeklappten Ordners listet die Modulpaare dahinter; ein Klick auf ein Paar klappt beide Ordner auf und wählt es.

**Fokus.** Ein Klick auf den Namen eines Moduls im Kopf, oder der Knopf „Fokus auf …“ im Seitenfenster, zeigt nur dieses Modul, die Module, die es nutzt, und die Module, die es nutzen (höchstens 40, die stärksten zuerst). Die Übersicht zeigt dann die ganze Matrix mit der Lage des Moduls. Das Auswahlfeld „Zeigen“ geht zur ganzen Matrix zurück.

**Dateien statt Module.** Das Auswahlfeld „Ebene“ neben dem Umschalter „Ansicht“ lässt die Matrix und die gebündelte Ansicht **Dateien** zeichnen.

- Eine Datei steht in der Schicht ihres Moduls; eine Abhängigkeit ist die Zahl der Verweise von einer Datei auf eine andere.
- Gezeichnet werden höchstens `graph.max_files` Dateien (die am meisten verwendeten bleiben); Zyklen und Verstöße zählen alle Dateien.
- Die Stellen im Code einer Beziehung zwischen zwei Dateien werden noch nicht aufgelistet; auf der Ebene „Module“ gibt es sie.

### Was Sie ablesen können

| Frage                       | Antwort                                                                                                                                                                                    |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Gibt es Rückwege?           | Ein Feld über der Diagonale ist eine Abhängigkeit entgegen der gewollten Richtung. Ist der Bereich über der Diagonale leer, ist die Schichtung sauber.                                     |
| Wer hängt an wem?           | Eine volle Zeile bedeutet: Dieses Modul nutzt viele andere. Eine volle Spalte bedeutet: Viele nutzen dieses Modul, es ist ein Dreh- und Angelpunkt.                                        |
| Gibt es Zyklen?             | Orange Rahmen markieren Felder, die in einem Zyklus liegen. Zwei Felder, die sich an der Diagonale spiegeln und beide gefüllt sind, sind das einfachste Beispiel: A nutzt B und B nutzt A. |
| Wo ballt sich die Kopplung? | Dunkle Felder zeigen die stärksten Beziehungen; ein Block dunkler Felder nahe der Diagonale ist ein Bereich, der sich gut herauslösen lässt.                                               |

### Beispiel

Sie sehen in der Zeile `web.checkout` ein rotes Feld in der Spalte `data.orders` mit der Zahl 4. Ein Klick nennt die Stellen: vier Aufrufe, die an der Servicegrenze vorbeigehen. Die Seitenleiste zeigt, dass die Gegenrichtung 0 ist; Sie lösen es also, indem Sie die vier Stellen über das Modul `service.orders` führen.

## Gebündelte Kanten

Die gebündelten Kanten zeigen alle Abhängigkeiten zwischen Modulen als ein Bild: Linien mit ähnlichem Weg laufen als Strang durch die Mitte, damit ein großes Projekt nicht zum Knäuel wird. Sie sind die Ansicht für die Gesamtform der Kopplung.

![Die gebündelten Kanten der Module](../../screenshots/bundled/bundled-petrol.png)

### So öffnen

Der dritte Eintrag des Umschalters „Ansicht“ zeigt die **gebündelten Kanten**. Sie gibt es für die Ebene „Module“.

### Aufbau

- Die Module stehen auf einem Kreis, nach Schichten gruppiert, mit einem Bogen je Schicht.
- Eine Linie ist eine Abhängigkeit zwischen zwei Modulen.
- Rote Linien sind Verstöße gegen die Schichten und bleiben immer sichtbar.
- Der Regler „Glättung der Bündel“ geht von lockeren Linien bis zu festen Strängen.

### Bedienung

- Wählen Sie ein Modul, im Bild oder in der Liste rechts: Dann treten die Linien hervor, was es nutzt, wer es nutzt und jeder Verstoß gegen die Schichten (rot, immer sichtbar). Der Rest wird abgeblendet.
- Die Seitenleiste nennt, wen das Modul nutzt, wer es nutzt, die Zahl der Verstöße, einen Zyklus und seine stärksten Beziehungen. Ein Druck auf eine davon wählt das Modul auf der anderen Seite.
- „Nur Verstöße“ zeigt nur die roten Linien.

### Was Sie ablesen können

| Frage                                               | Antwort                                                                                                     |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Gibt es Stränge, die quer durch das Projekt laufen? | Ein dicker Strang zwischen zwei Gruppen von Modulen zeigt eine starke Kopplung.                             |
| Welches Modul ist ein Dreh- und Angelpunkt?         | Ein Modul, von dem viele Linien in alle Richtungen gehen. Wählen Sie es, um zu sehen, ob die Kante rot ist. |
| Gibt es Verstöße gegen die Schichten?               | Rote Linien. Sie bleiben immer sichtbar, „Nur Verstöße“ zeigt nur sie.                                      |
| Wo finde ich genaue Zahlen?                         | Das Bild taugt für die Gesamtform; genaue Zahlen und die Stellen im Code gibt es in der [Matrix](#matrix).  |

### Beispiel

Sie wählen das Modul `util`: Die Linien zeigen, dass fast alle Module es nutzen und es selbst nichts nutzt. Das ist gesund. Würde `util` ein Modul einer höheren Schicht nutzen, wäre diese Linie rot.

## Bild der Schichten

Das Bild der Schichten zeigt jede Schicht als Band mit ihren Modulen und die Abhängigkeiten zwischen den Bändern als Pfeile. Es ist die Fassung für Menschen, die nicht in Tabellen denken.

![Die Schichten als Bänder mit ihren Modulen und dem Pfeil dazwischen](../../screenshots/layers-picture/layers-picture-petrol.png)

### So öffnen

Der Umschalter „Ansicht“ bietet auf der Ebene „Schichten“ auch das **Bild** der Schichten an; auf einer anderen Ebene ist der Eintrag ausgegraut.

### Aufbau

- Jede Schicht ist ein Band, die äußerste oben, mit ihren Modulen als kleinen Kästen (Name und Zahl der Dateien) und den Schichten, die sie nutzen darf, im Kopf des Bands.
- Zwischen zwei Bändern zeigt ein Pfeil, wie viele Verweise von der einen Schicht zur anderen gehen. Ein grauer Pfeil ist erlaubt.
- Ein roter Pfeil verletzt die Schichtregel oder eine Regel der Seite **Regeln**. Überspringt er Bänder, läuft er neben den Bändern dazwischen.
- Module ohne Schicht stehen in einer gestrichelten Spalte rechts, mit gestrichelten Pfeilen zu den Schichten, die sie nutzen. Keine Regel beurteilt sie.
- Ein Zyklus zwischen zwei Modulen einer Schicht und eine verletzte Regel innerhalb einer Schicht erscheinen als Plaketten unter den Modulen.
- Ein Zyklus über mehrere Schichten hat keine Plakette; er steht im Reiter „Module“ der Abhängigkeitskarte.
- Ein Verstoß, den nur die Abhängigkeitskarte sieht, ohne dass eine Regel ihn nennt, ist in der Seitenleiste als „Vermutet“ gekennzeichnet.

### Bedienung

- Wie die Karte lässt sich das Bild mit dem Mausrad zoomen und durch Ziehen verschieben; „Einpassen“ zeigt es wieder ganz, und die Legende steht unter dem Bild.
- Ein Klick auf einen roten Pfeil oder eine Regel-Plakette wählt sie aus. Die Seitenleiste nennt die beiden Schichten, die Regel, die Zahl der Stellen und die Prüfung und listet die Stellen als Paare von Symbolen; ein Name öffnet das Symbol im Explorer.
- **Zeigen** schaltet zwischen allen Pfeilen und nur den Verstößen um; die Legende blendet eine Linienart aus.
- Solange das Projekt nicht gescannt ist oder keine Schichten hat, sagt das Bild, was fehlt.
- Beurteilt werden nur sichere Verweise, wie auf der Seite Regeln.

### Was Sie ablesen können

| Frage                           | Antwort                                                                                                                               |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Welche Schicht darf was?        | Die Schichten, die ein Band nutzen darf, stehen in seinem Kopf. Ein grauer Pfeil ist erlaubt, ein roter nicht.                        |
| Ist eine Schicht sauber?        | Ein Band ohne roten Pfeil ist sauber.                                                                                                 |
| Wo fange ich an?                | Ein roter Pfeil nennt zwei Schichten, die Regel und die Zahl der Stellen; die Seitenleiste listet die Stellen als Paare von Symbolen. |
| Was ist noch nicht eingeordnet? | Module in der gestrichelten Spalte gehören zu keiner Schicht: Das ist die Liste dessen, was Sie noch einordnen sollten.               |

### Beispiel

Sie sehen einen roten Pfeil von `Oberfläche` nach `Daten` mit der Zahl 3 und der Regel „Oberfläche darf Daten nicht nutzen“. Ein Klick listet drei Paare, etwa `OrderView.load` nutzt `OrderTable.read`. Ein Klick auf `OrderView.load` öffnet es im Explorer, und Sie leiten den Zugriff über die Dienstschicht.

## Pfad

Der Pfad zeigt die kürzeste Kette von einem Symbol zu einem anderen: Wie kommt der Code von hier nach dort? Er folgt Schritt für Schritt den Verweisen, die der Scan gefunden hat: Aufrufen, Lese- und Schreibzugriffen auf Felder und der Verwendung von Typen. Er sagt zu jedem Schritt, wie er verwendet wird und wie sicher er ist.

![Der Pfad von `Basket.Total` nach `Pricing.Price` mit seinem Schritt](../../screenshots/call-path/call-path-petrol.png)

### So öffnen

- Öffnen Sie im Explorer eine Funktion oder Methode und öffnen Sie das Dropdown **Pfad** und wählen Sie **Pfad von hier** oder **Pfad hierhin**. Der Eintrag füllt ein Ende und öffnet diese Ansicht. Die Ansicht listet dann die Symbole auf, die zum anderen Ende passen; ein Klick übernimmt eines.
- Oder wählen Sie im Umschalter „Ansicht“ der Abhängigkeitskarte **Pfad** und wählen dort beide Enden. Die Ansicht funktioniert auf jeder Ebene.

### Bedienung

- **Von** und **Nach** nennen die beiden Symbole, gekürzt auf den Namen des Symbols; der ganze Pfad steht im Tooltip. **Wählen** öffnet die Suche; **Tauschen** vertauscht die Enden.
- Solange nur ein Ende gesetzt ist, listet die Ansicht die Symbole auf, die von ihm erreichbar sind oder es erreichen, die nächsten zuerst mit der Zahl der Schritte. **Wählen** bietet dann nur diese Symbole an; das Suchfeld grenzt sie nach dem Namen ein. Wären beide Enden dasselbe Symbol, wird das andere Ende geleert.
- Gibt es in der gewählten Richtung keinen Pfad, aber in der Gegenrichtung, sagt die Ansicht das und bietet **Start und Ziel tauschen** an.
- **Tiefe** begrenzt, wie viele Schritte die Suche geht (bis 12), **Pfade**, wie viele Pfade sie auflistet (bis 5). Der kürzeste Pfad steht vorn.
- **Testcode mitzählen** lässt Verweise aus Tests als Schritte zählen; standardmäßig zählen sie nicht.
- **Zeigen** schaltet zwischen den Schritten als Tabelle und dem Sequenzdiagramm des gewählten Pfads um. Das Diagramm zeichnet nur die Aufrufe des Pfads; ein vermuteter Aufruf ist gestrichelt.
- Ein Klick auf eine Pfadzeile wählt sie aus. Ein Name in der Tabelle öffnet das Symbol im Explorer.
- **Mit Stufe 2 prüfen** ist ausgegraut, wenn Stufe 2 für das Projekt nicht verfügbar ist oder jeder Schritt schon geprüft ist; der Tooltip sagt, was zutrifft.

| Wo            | Wie                                                                                               |
| ------------- | ------------------------------------------------------------------------------------------------- |
| Kommandozeile | `codeskimr path --from <Symbol> --to <Symbol>`; `--depth`, `--paths`, `--include-tests`, `--json` |
| Agenten (MCP) | `find_path` mit `from`, `to`, `depth`, `paths` und `include_tests`                                |

### Was Sie ablesen können

| Frage                                                   | Antwort                                                                                                                                                                                                                       |
| ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Kommt der Code von A nach B?                            | Eine Pfadzeile sagt ja. Sie listet die Schritte der Reihe nach mit Datei und Zeile und sagt in der Spalte **Verwendung**, ob ein Schritt ein Aufruf, ein Lesen, ein Schreiben oder die Verwendung eines Typs ist.             |
| Wie sicher ist der Pfad?                                | Ein Schritt ist **Geprüft**, wenn der Verweis sicher ist oder Stufe 2 ihn erzeugt hat, und **Vermutet**, wenn der Scan nicht sicher ist, welches Symbol aufgerufen wird. Ein Pfad ist so sicher wie sein schwächster Schritt. |
| Welche Symbole könnte ein vermuteter Schritt erreichen? | Der Schritt listet die anderen Symbole, die die Stelle aufrufen kann. Eines davon kann das richtige sein.                                                                                                                     |
| Welche Schichten durchläuft der Pfad?                   | Die Zeile nennt die Schichten in der Reihenfolge, in der der Pfad sie durchläuft.                                                                                                                                             |
| Was heißt „kein Pfad“?                                  | Nur, dass der Scan innerhalb der Tiefe keine Kette gefunden hat. Aufrufe über Reflection, von außerhalb des Projekts oder über Namenstexte stehen nicht im Index, ein Pfad kann trotzdem existieren.                          |
| Was bedeutet der Hinweis auf die Grenze?                | Die Suche hat ihre Grenze erreicht. Ein kürzerer oder anderer Pfad kann existieren; erhöhen Sie die Tiefe oder engen Sie die Frage ein.                                                                                       |

### Beispiel

Sie wollen wissen, ob der Web-Controller die Datenbank erreicht. Sie drücken **Pfad von hier** bei `Shop.OrderController.Place` und wählen `Shop.OrderTable.Insert` als Ziel. Die Ansicht listet einen Pfad mit drei Schritten über `Shop.OrderService.Place`, als **Vermutet** gekennzeichnet, weil der zweite Schritt auch einen anderen Speicher aufrufen könnte. Ein Klick auf den Namen dieses Schritts listet die Alternativen; den richtigen öffnen Sie im Explorer.

### Grenzen

- Durchsucht wird nur das aktive Projekt, nicht mehrere zugleich.
- Der Pfad folgt Verweisen, nicht einem Lauf des Programms: Er zeigt, dass ein Aufruf möglich ist, nicht, dass er stattfindet.

## Namespaces und Typ-Fokus

Die Ebenen „Namespaces“ und „Typ-Fokus“ zeigen nicht die ganze Architektur, sondern die Nachbarschaft eines Namensraums oder Typs: in der Mitte der gewählte Eintrag, oben die, die ihn nutzen, unten die, die er nutzt.

### So öffnen

- **Namespaces:** Wählen Sie in der Werkzeugleiste die Ebene „Namespaces“.
- **Typ-Fokus:** Wählen Sie die Ebene „Typ-Fokus“. Sie ist verfügbar, wenn im Explorer ein Typ gewählt ist.

### Aufbau

**Ebene „Namespaces“.** Sie ist wie der Typ-Fokus aufgebaut:

- Ein Namensraum steht in der Mitte (zuerst der mit den meisten Verweisen), oben die Namensräume, die ihn nutzen, unten die, die er nutzt.
- Der Name wird an den Punkten geteilt: Die Kachel zeigt den letzten Teil, der Rest steht klein als Pfad darunter.
- Mehr als 24 Nachbarn je Seite werden gekürzt und vermerkt. Lange Reihen brechen in mehrere Zeilen um (`graph.row_boxes`).

**Ebene „Typ-Fokus“.** Sie zeigt einen Typ in der Mitte (Typname in der Kachel, darunter klein die Namensräume als Pfad, die Reihen zentriert), oben die Typen, die ihn nutzen, unten die Typen, die er nutzt. Mehr als 12 Typen je Seite werden gekürzt und vermerkt.

### Bedienung

- Ein Klick wählt eine Kachel und zeigt rechts die Details, ein Doppelklick macht sie zur Mitte.
- Bei einer Auswahl treten die nicht verbundenen Kacheln zurück.

### Was Sie ablesen können

| Frage                                            | Antwort                                                                                                               |
| ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------- |
| Wer ist von diesem Namensraum oder Typ abhängig? | Die Kacheln oben. Sie bekommen eine Änderung zu spüren.                                                               |
| Was braucht er selbst?                           | Die Kacheln unten. Sie müssen Sie kennen, um ihn zu verstehen.                                                        |
| Wo ist die Nachbarschaft zu groß?                | Ein Hinweis nennt gekürzte Nachbarn: Dann hat der Eintrag mehr als 24 (Namespaces) oder 12 (Typen) Nachbarn je Seite. |

### Beispiel

Im Typ-Fokus auf `OrderService` stehen oben `OrderController` und `InvoiceJob`, unten `OrderRepository` und `PriceCalculator`. Ändern Sie `OrderService`, prüfen Sie die beiden oberen zuerst; die unteren sind das, was Sie lesen, um zu verstehen, was es tut.

## Ebenen und Anzeige

Die Ebenen „Schichten“ (Vorgabe), „Namespaces“, „Module“ und „Typ-Fokus“ stehen in der Werkzeugleiste und laden die Karte neu. Die Leiste bleibt auch ohne Schichten, damit die anderen Ebenen wählbar sind. Bei nur einer Schicht steht der Hinweis, dass eine Abhängigkeitskarte mindestens zwei braucht.

Die vier Ebenen sind in jeder Ansicht (Karte, Matrix, Gebündelt, Bild) sichtbar.

- Ein Klick auf eine Ebene führt zur Karte dieser Ebene.
- Was auf der Ebene nicht geht, ist ausgegraut, ein Hinweis sagt warum.
- Die Ein/Aus-Schalter stehen im Menü „Anzeige“, das die Zahl der eingeschalteten Optionen zeigt und beim Umschalten offen bleibt.
- Der Schalter „alle Verbindungen schwach“ zeigt oder verbirgt die Linien, die nicht zur Auswahl gehören; „nur Verstöße“ verbirgt jede Linie, die die Schichtung nicht verletzt.

## Bekannte Grenzen

- Eine Zeile unter der Karte sagt, wenn Importe ein Paket desselben Cargo-Workspace nennen, aber kein Symbol daraus (zum Beispiel weil der Build das Symbol erzeugt), mit der Zahl und den Paketen. Die Karte zählt so einen Import als eine Abhängigkeit auf das Paket als Ganzes: die Linien sind vollständig, was vom Paket genutzt wird, bleibt aber unbekannt. `get_architecture` und `check_rules` nennen dieselben Zahlen als `unresolved_uses`.
- Die Karte zeigt nur Beziehungen zwischen Schichten. Eine Linie gilt als „gegen die Schichtung“, wenn die Quellschicht eine `may_use`-Liste hat, die die Zielschicht nicht nennt ([Projekte und Scan](projekte-und-scan.md#schichten)); eine Schicht ohne `may_use` ist nicht beschränkt.
- Nehmen Sie die Karte als Hinweis, nicht als Urteil.
