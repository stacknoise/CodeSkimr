# Abhängigkeitskarte

Die Abhängigkeitskarte zeigt die **Schichten** des aktiven Projekts als Kästen und wie sie voneinander abhängen. Sie beantwortet: Hält sich das Programm an seine Architektur, und wo nicht?

Sie braucht Schichten. Legen Sie sie in der Oberfläche fest (der Hinweis auf der leeren Karte führt dorthin) oder in `.codeskimr.toml` ([Projekte und Scan](projekte-und-scan.md#schichten)) und scannen Sie neu. Ohne Schichten steht auf dem Bildschirm „Keine Schichten zu zeigen“.

## Die Karte lesen

![Die Abhängigkeitskarte mit ihren Schichten](../../screenshots/visual/graph-petrol.png)

- Ein Kasten je Schicht, eine Zeile je Schicht, äußere Schichten oben (die Reihenfolge Ihrer `[[layers]]`). Zwischen den Schichtbändern ist ein kleiner Abstand. Das Seitenpanel rechts ist immer da: ohne Auswahl steht dort „Nichts ausgewählt“, und die Karte springt beim Auswählen oder Abwählen nicht mehr.
- Eine Linie zwischen zwei Kästen heißt „nutzt“. Ihre Beschriftung zählt die Verweise dahinter.
- Nutzen sich zwei Schichten gegenseitig, laufen die beiden Linien nebeneinander, jede mit eigener Zahl.
- Gestrichelte Linien sind wahrscheinliche Abhängigkeiten. Sie sind dünn und grau und werden nur gelb, wo sie den gewählten Kasten berühren.
- Die Legende erklärt jede Linienart, auch die dünnen grauen („übrige Abhängigkeit“). Ein Klick auf einen Legendeneintrag blendet diese Linienart aus; der Eintrag wird grau und durchgestrichen, ein zweiter Klick bringt sie zurück. Die Summen unter der Karte zählen weiter alle Linien.
- Ein zweiter Klick auf den gewählten Kasten hebt die Auswahl auf. Sie bleibt, solange das Browserfenster offen ist.
- Linien gegen die festgelegte Schichtung sind in der Verstoßfarbe markiert, und die Legende zeigt, wie viele es sind. Ein Hinweis oben listet die Verstöße („Anzeigen“ wählt sie aus). Linien, die zu einem Zyklus gehören, sind nur bei einer Auswahl markiert, und zwar nur die, die das gewählte Modul berühren; ohne Auswahl bleiben sie grau.

Das Layout berechnet CodeSkimr selbst (geschichtetes Zeichnen), sodass dasselbe Projekt immer dasselbe Bild ergibt.

**Welche Fragen die Karte beantwortet.**

| Frage                                                | Woran Sie es sehen                                                                                                                                                                  |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Hält sich das Projekt an seine Schichtung?           | Es gibt keine rote Linie. Jede rote Linie ist eine Abhängigkeit, die die Schichtregel verbietet; die Zahl daran sagt, an wie vielen Stellen.                                        |
| Welche Schicht ist die Grundlage, welche die Spitze? | Eine Schicht, von der viele Linien ausgehen, aber in die nur wenige führen, steht oben. Eine Schicht, in die viele Linien führen, trägt die anderen: Änderungen dort treffen viele. |
| Wie eng sind zwei Schichten verzahnt?                | Zwei Linien nebeneinander mit Zahlen in beide Richtungen heißen: Beide Schichten nutzen sich gegenseitig. Das ist oft der erste Schritt zu einem Zyklus.                            |
| Was trifft eine Änderung in einer Schicht?           | Wählen Sie den Kasten. „Genutzt von“ nennt die Schichten, die eine Änderung dort zu spüren bekommen.                                                                                |

_Beispiel:_ Ein Projekt hat die Schichten `ui`, `service` und `data`, und `ui` darf nur `service` nutzen. Sie sehen eine rote Linie von `ui` nach `data` mit der Zahl 7. Wählen Sie den Kasten `ui`: Das Seitenfeld nennt `data` unter „Nutzt“, und „Anzeigen“ im Hinweis oben wählt die Verstöße aus. Sieben Stellen in der Oberfläche greifen also an `service` vorbei auf die Daten zu; diese sieben Stellen sind Ihre Aufgabenliste.

## Bedienung

- Das Mausrad zoomt; Ziehen mit der linken Maustaste auf dem freien Grund (oder mit der Mittelmaustaste oder gehaltener `Leertaste`) verschiebt; `F` (oder der Knopf „Einpassen“) passt die Karte ins Fenster ein.
- Ein Klick auf einen Kasten wählt ihn. Seine Linien sind nach Richtung gefärbt („Nutzt“ und „Genutzt von“), alle übrigen werden schwach. Das Seitenfeld zeigt die Schicht, ihre Zahl der Verweise, was sie **nutzt** und wovon sie **genutzt wird**, jeweils mit der Anzahl.
- Die Ebene „Schichten“ (Vorgabe), „Namespaces“, „Module“ oder „Typ-Fokus“ in der Werkzeugleiste lädt die Karte neu. Die Leiste bleibt auch ohne Schichten, damit die anderen Ebenen wählbar sind. Bei nur einer Schicht steht der Hinweis, dass eine Abhängigkeitskarte mindestens zwei braucht.

**Ebene „Namespaces“.** Sie ist wie der Typ-Fokus aufgebaut:

- Ein Namensraum steht in der Mitte (zuerst der mit den meisten Verweisen), oben die Namensräume, die ihn nutzen, unten die, die er nutzt.
- Ein Klick wählt eine Kachel und zeigt rechts die Details, ein Doppelklick macht sie zur Mitte.
- Der Name wird an den Punkten geteilt: Die Kachel zeigt den letzten Teil, der Rest steht klein als Pfad darunter.
- Mehr als 24 Nachbarn je Seite werden gekürzt und vermerkt. Lange Reihen brechen in mehrere Zeilen um (`graph.row_boxes`).

**Ebene „Typ-Fokus“.** Sie zeigt einen Typ in der Mitte (Typname in der Kachel, darunter klein die Namensräume als Pfad, die Reihen zentriert), oben die Typen, die ihn nutzen, unten die Typen, die er nutzt. Sie ist verfügbar, wenn im Explorer ein Typ gewählt ist. Mehr als 12 Typen je Seite werden gekürzt und vermerkt.

Die Ebenen „Schichten“, „Namespaces“, „Module“ und „Typ-Fokus“ sind in jeder Ansicht (Karte, Matrix, Gebündelt, Bild) sichtbar.

- Ein Klick auf eine Ebene führt zur Karte dieser Ebene.
- Was auf der Ebene nicht geht, ist ausgegraut, ein Hinweis sagt warum.
- Die Ein/Aus-Schalter stehen im Menü „Anzeige“, das die Zahl der eingeschalteten Optionen zeigt und beim Umschalten offen bleibt.
- Der Schalter „alle Verbindungen schwach“ zeigt oder verbirgt die Linien, die nicht zur Auswahl gehören; „nur Verstöße“ verbirgt jede Linie, die die Schichtung nicht verletzt.

Weitere Bedienung:

- Kästen, die mit dem gewählten nicht verbunden sind, treten zurück (sie werden blass; Darüberfahren oder Fokus macht einen wieder voll sichtbar).
- `Enter` bei gewählter Schicht öffnet den Explorer für das Projekt.

## Module

Die Ebene „Module“ in der Werkzeugleiste zeigt die Namespaces des Projekts als Module, ein Kasten je Modul in der Zeile seiner Schicht (ADR 0108). Das Feld rechts hat eine Tabelle und drei Listen:

- **Tabelle.** Je Modul: an wie vielen Stellen in anderen Modulen es genutzt wird (`ein`), wie viele Stellen darin andere Module nutzen (`aus`), seine **Stabilität** `aus / (ein + aus)` und die Zahl seiner Typen. Stabilität 0 heißt: viele hängen vom Modul ab und es hängt von wenig ab, es sollte sich selten ändern; 1 heißt das Gegenteil. Ein Modul ohne jede Abhängigkeit hat keine. Gezählt werden Stellen im Code, nicht verschiedene Module oder Typen.
- **Zyklen.** Module, die sich im Ring voneinander abhängen. Zu jedem Zyklus steht, welche Abhängigkeiten man wegnimmt, um ihn zu beenden, die mit den wenigsten Stellen zuerst. Das ist ein Vorschlag nach der Zahl der zu ändernden Stellen, keine Aussage darüber, welche Richtung richtig ist.
- **Gegen die Schichtung** und **Auffällig.** Abhängigkeiten zwischen Modulen, die die Schichten nicht erlauben, und Module, die an vielen Stellen genutzt werden und von einem deutlich weniger stabilen Modul abhängen.

Code, der in keinem Namespace liegt (bei ABAP die Dateien direkt im Startordner, das Wurzelpaket), bildet das Modul **(Wurzel)**. Es wird wie jedes andere Modul aufgelistet, gezeichnet und gezählt, in Matrix, Karte, gebündelten Kanten und für Agenten; dort heißt es `(root)` (ADR 0201).

Mehr Module als `graph.max_modules` werden nicht gezeichnet und nicht aufgelistet (die am meisten verwendeten bleiben). Zyklen und die beiden Listen zählen immer alle Module.

Der Knopf „Die Stellen zeigen“ unter einer Abhängigkeit, die einen Zyklus beendet oder gegen die Schichtung geht, listet die Stellen dieser Abhängigkeit: Datei und Zeile, und welches Symbol des einen Moduls welches Symbol des anderen nutzt. Es sind höchstens `graph.max_places`; wie viele mehr es gibt, steht dabei.

Dieselben Zahlen gibt es auch außerhalb der Oberfläche:

| Wo            | Wie                                                                                                              |
| ------------- | ---------------------------------------------------------------------------------------------------------------- |
| Kommandozeile | `codeskimr modules` (`--json` für Skripte); `--from` und `--to` nennen eine Abhängigkeit und listen ihre Stellen |
| Agenten (MCP) | `get_dependencies` mit `level` `module`; `from_module` und `to_module` nennen eine Abhängigkeit                  |

**Was Sie aus der Modulansicht lesen können.** Die Tabelle beantwortet drei praktische Fragen.

- _Wo ist es sicher zu ändern?_ Module mit Stabilität nahe 1 hängen von vielem ab und werden von wenigem genutzt, eine Änderung dort bleibt klein.
- _Wo ist es riskant?_ Module mit Stabilität nahe 0 werden von vielen genutzt; ändern Sie sie nur mit Bedacht.
- _Was verhindert eine saubere Struktur?_ Ein Zyklus zeigt Module, die sich nur zusammen verstehen und ändern lassen, und der Vorschlag nennt die Abhängigkeit, die sich am billigsten lösen lässt.

_Beispiel:_ Das Modul `billing` hat `ein` 42 und `aus` 3, also Stabilität etwa 0,07: Es wird fast überall genutzt und braucht selbst kaum etwas. Planen Sie dort Änderungen an der öffentlichen Schnittstelle als Vorhaben mit Prüfliste, nicht nebenbei.

## Matrix

![Die Matrix der Module mit dem gewählten Feld und seinem Seitenfenster](../../screenshots/matrix/matrix-petrol.png)

Der Umschalter „Ansicht“ links in der Werkzeugleiste wechselt von der Karte zur **Matrix** (ADR 0192). Die Matrix gibt es für die Ebene „Module“; auf einer anderen Ebene ist der Eintrag ausgegraut, und der Tooltip sagt warum.

Die Matrix ist eine Tabelle mit denselben Modulen als Zeilen und als Spalten. Eine Zeile nutzt eine Spalte, und die Zahl im Feld ist, wie viele Stellen sie nutzen. Die Module sind nach Schichten gruppiert, zuerst die Schicht, die alle anderen nutzen, und innerhalb einer Schicht stehen die Module vorn, die nichts nutzen. Eine Abhängigkeit in der gewollten Richtung liegt darum unter der Diagonale, eine Abhängigkeit zurück darüber. Ein Feld, das die Schichten verletzt, ist rot, ein Feld in einem Zyklus hat einen orangen Rahmen, und die Farbe der übrigen Felder wird mit der Zahl der Verwendungen kräftiger. Die Zahl steht immer im Feld.

Ein Klick (oder die Pfeiltasten) wählt ein Feld. Die Seitenleiste nennt dann:

- die beiden Module, die Zahl der Verwendungen und die Zahl in Gegenrichtung,
- ob die Beziehung erlaubt ist, zu einem Zyklus gehört oder ein Verstoß ist,
- die Schichten, und sie listet die Stellen im Code.

Weitere Bedienung der Matrix:

- „Nach Schichten gruppieren“ lässt sich ausschalten.
- Das Suchfeld markiert passende Module und blendet die anderen ab.
- „Als Markdown kopieren“ kopiert die Tabelle.
- Eine Zeile unter der Überschrift zählt Module, Beziehungen, Verstöße und Zyklen. Die Seitenleiste listet jeden Verstoß gegen die Schichten als Knopf, der sein Feld wählt.
- Ab 60 Modulen klappt ein Druck auf den Namen einer Schicht sie ein; ein Knopf über der Tabelle zeigt sie wieder.
- Die Matrix zeigt die Module der Ebene „Module“, höchstens `graph.max_modules` davon.

**Eine große Matrix lesen.**

- Die Köpfe bleiben beim Scrollen im Bild: oben die Modulnamen, links Schicht, Name und Pfad. Eine Zeile zeigt den Namen eines Moduls und getrennt davon, grau, seinen Pfad; eine Spalte zeigt nur den Namen, und der Kopf ist so hoch, wie der längste Name braucht.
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

Das Auswahlfeld „Ebene“ neben dem Umschalter „Ansicht“ lässt die Matrix und die gebündelte Ansicht **Dateien** statt Module zeichnen. Eine Datei steht in der Schicht ihres Moduls; eine Abhängigkeit ist die Zahl der Verweise von einer Datei auf eine andere. Gezeichnet werden höchstens `graph.max_files` Dateien (die am meisten verwendeten bleiben), Zyklen und Verstöße zählen alle Dateien. Die Stellen im Code einer Beziehung zwischen zwei Dateien werden noch nicht aufgelistet; auf der Ebene „Module“ gibt es sie.

**Was Sie aus der Matrix lesen können.**

- _Gibt es Rückwege?_ Ein Feld über der Diagonale ist eine Abhängigkeit entgegen der gewollten Richtung. Ist der Bereich über der Diagonale leer, ist die Schichtung sauber.
- _Wer hängt an wem?_ Eine volle Zeile bedeutet: Dieses Modul nutzt viele andere. Eine volle Spalte bedeutet: Viele nutzen dieses Modul, es ist ein Dreh- und Angelpunkt.
- _Gibt es Zyklen?_ Orange Rahmen markieren Felder, die in einem Zyklus liegen. Zwei Felder, die sich an der Diagonale spiegeln und beide gefüllt sind, sind das einfachste Beispiel: A nutzt B und B nutzt A.
- _Wo ballt sich die Kopplung?_ Dunkle Felder zeigen die stärksten Beziehungen; ein Block dunkler Felder nahe der Diagonale ist ein Bereich, der sich gut herauslösen lässt.

_Beispiel:_ Sie sehen in der Zeile `web.checkout` ein rotes Feld in der Spalte `data.orders` mit der Zahl 4. Ein Klick nennt die Stellen: vier Aufrufe, die an der Servicegrenze vorbeigehen. Die Seitenleiste zeigt, dass die Gegenrichtung 0 ist; Sie lösen es also, indem Sie die vier Stellen über das Modul `service.orders` führen.

## Gebündelte Kanten

![Die gebündelten Kanten der Module](../../screenshots/bundled/bundled-petrol.png)

Der dritte Eintrag des Umschalters „Ansicht“ zeigt die **gebündelten Kanten** (ADR 0193), für die Ebene „Module“. Die Module stehen auf einem Kreis, nach Schichten gruppiert, mit einem Bogen je Schicht. Eine Linie ist eine Abhängigkeit zwischen zwei Modulen; Linien mit ähnlichem Weg laufen als Strang durch die Mitte, damit ein großes Projekt nicht zum Knäuel wird. Der Regler „Glättung der Bündel“ geht von lockeren Linien bis zu festen Strängen.

Wähle ein Modul, im Bild oder in der Liste rechts, dann treten die Linien hervor: was es nutzt, wer es nutzt und jeder Verstoß gegen die Schichten (rot, immer sichtbar); der Rest wird abgeblendet. Die Seitenleiste nennt, wen das Modul nutzt, wer es nutzt, die Zahl der Verstöße, einen Zyklus und seine stärksten Beziehungen; ein Druck auf eine davon wählt das Modul auf der anderen Seite. „Nur Verstöße“ zeigt nur die roten Linien. Das Bild taugt für die Gesamtform; für genaue Zahlen gibt es die Matrix.

**Was Sie aus dem Bild lesen können.** Das Bild ist für den Überblick: Gibt es Stränge, die quer durch das Projekt laufen? Ein dicker Strang zwischen zwei Gruppen von Modulen zeigt eine starke Kopplung. Ein Modul, von dem viele Linien in alle Richtungen gehen, ist ein Dreh- und Angelpunkt; wählen Sie es, um zu sehen, ob die Kante rot ist. Rote Linien sind Verstöße gegen die Schichten und bleiben immer sichtbar. Genaue Zahlen und die Stellen im Code gibt es in der Matrix.

_Beispiel:_ Sie wählen das Modul `util`: Die Linien zeigen, dass fast alle Module es nutzen und es selbst nichts nutzt. Das ist gesund. Würde `util` ein Modul einer höheren Schicht nutzen, wäre diese Linie rot.

## Bild der Schichten

![Die Schichten als Bänder mit ihren Modulen und dem Pfeil dazwischen](../../screenshots/layers-picture/layers-picture-petrol.png)

Der Umschalter „Ansicht“ bietet auf der Ebene „Schichten“ auch das **Bild** der Schichten an (ADR 0196); auf einer anderen Ebene ist der Eintrag ausgegraut. Wie die Karte lässt es sich mit dem Mausrad zoomen und durch Ziehen verschieben; „Einpassen“ zeigt es wieder ganz, und die Legende steht unter dem Bild.

**Was das Bild zeigt**

- Jede Schicht ist ein Band, die äußerste oben, mit ihren Modulen als kleinen Kästen (Name und Zahl der Dateien) und den Schichten, die sie nutzen darf, im Kopf des Bands.
- Zwischen zwei Bändern zeigt ein Pfeil, wie viele Verweise von der einen Schicht zur anderen gehen. Ein grauer Pfeil ist erlaubt.
- Ein roter Pfeil verletzt die Schichtregel oder eine Regel der Seite **Regeln**. Überspringt er Bänder, läuft er neben den Bändern dazwischen.
- Module ohne Schicht stehen in einer gestrichelten Spalte rechts, mit gestrichelten Pfeilen zu den Schichten, die sie nutzen. Keine Regel beurteilt sie.

**Plaketten und Hinweise**

- Ein Zyklus zwischen zwei Modulen einer Schicht und eine verletzte Regel innerhalb einer Schicht erscheinen als Plaketten unter den Modulen.
- Ein Zyklus über mehrere Schichten hat keine Plakette; er steht im Reiter „Module“ der Abhängigkeitskarte.
- Ein Verstoß, den nur die Abhängigkeitskarte sieht, ohne dass eine Regel ihn nennt, ist in der Seitenleiste als „Vermutet“ gekennzeichnet.

Ein Klick auf einen roten Pfeil oder eine Regel-Plakette wählt sie aus. Die Seitenleiste nennt die beiden Schichten, die Regel, die Zahl der Stellen und die Prüfung und listet die Stellen als Paare von Symbolen; ein Name öffnet das Symbol im Explorer. **Zeigen** schaltet zwischen allen Pfeilen und nur den Verstößen um; die Legende blendet eine Linienart aus. Solange das Projekt nicht gescannt ist oder keine Schichten hat, sagt das Bild, was fehlt. Beurteilt werden nur sichere Verweise, wie auf der Seite Regeln.

**Was Sie aus dem Bild der Schichten lesen können.** Es ist die Fassung für Menschen, die nicht in Tabellen denken: Welche Schicht darf was? Welche Pfeile sind erlaubt, welche nicht? Ein Band ohne roten Pfeil ist sauber. Ein roter Pfeil nennt zwei Schichten, die Regel und die Zahl der Stellen; die Seitenleiste listet die Stellen als Paare von Symbolen, damit Sie wissen, wo Sie anfangen. Module in der gestrichelten Spalte gehören zu keiner Schicht: Das ist die Liste dessen, was Sie noch einordnen sollten.

_Beispiel:_ Sie sehen einen roten Pfeil von `Oberfläche` nach `Daten` mit der Zahl 3 und der Regel „Oberfläche darf Daten nicht nutzen“. Ein Klick listet drei Paare, etwa `OrderView.load` nutzt `OrderTable.read`. Ein Klick auf `OrderView.load` öffnet es im Explorer, und Sie leiten den Zugriff über die Dienstschicht.

## Bekannte Grenzen

Eine Zeile unter der Karte sagt, wenn Importe ein Paket desselben Cargo-Workspace nennen, aber kein Symbol daraus (zum Beispiel weil der Build das Symbol erzeugt), mit der Zahl und den Paketen. Die Karte zählt so einen Import als eine Abhängigkeit auf das Paket als Ganzes: die Linien sind vollständig, was vom Paket genutzt wird, bleibt aber unbekannt. `get_architecture` und `check_rules` nennen dieselben Zahlen als `unresolved_uses`.

Die Karte zeigt nur Beziehungen zwischen Schichten. Eine Linie gilt als „gegen die Schichtung“, wenn die Quellschicht eine `may_use`-Liste hat, die die Zielschicht nicht nennt ([Projekte und Scan](projekte-und-scan.md#schichten)); eine Schicht ohne `may_use` ist nicht beschränkt. Nehmen Sie die Karte als Hinweis, nicht als Urteil.
