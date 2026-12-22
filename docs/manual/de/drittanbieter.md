# Drittanbieter-Software

CodeSkimr baut auf freien Bibliotheken auf. Deren Lizenzen verlangen, dass der Lizenztext mit dem Programm mitgeliefert wird; der Reiter „Drittanbieter“ der Einstellungen zeigt diese Texte, damit Sie sie immer in dem Programm finden, das Sie benutzen.

## Drittanbieter-Software

Der Reiter listet jeden Lizenztext einmal, zusammen mit den Bibliotheken und ihren Versionen, für die er gilt.

### So öffnen

Öffnen Sie die **Einstellungen** und wählen Sie den Reiter **Drittanbieter** zwischen „Info“ und „Diagnose“.

### Aufbau

Oben stehen der Titel, die Zahl der Bibliotheken und Lizenztexte und der Knopf **Als Datei speichern**. Darunter folgen ein kurzer Hinweis und das Suchfeld. Dann kommt eine Karte je Lizenztext: die Lizenz und die Zeile mit dem Rechteinhaber, die Zahl der Bibliotheken, der Knopf **Text zeigen** und die Namen der Bibliotheken mit ihren Versionen.

![Der Reiter „Drittanbieter“ mit einer Karte je Lizenztext](../../screenshots/third-party/ui-list-petrol.png)

![Eine Karte mit aufgeklapptem Lizenztext](../../screenshots/third-party/ui-text-petrol.png)

### Bedienung

- **Text zeigen** öffnet den vollständigen Lizenztext der Karte; **Text zuklappen** faltet ihn wieder zu.
- Das Suchfeld grenzt die Karten nach dem Namen einer Bibliothek, nach der Lizenz oder nach dem Rechteinhaber ein.
- **Als Datei speichern** lädt alle Texte, jeden einmal unter den Bibliotheken, für die er gilt, als einfache Datei `THIRD-PARTY-NOTICES.txt` herunter.

### Was Sie ablesen können

| Frage                                       | Antwort                                                                                            |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Welche Bibliotheken stecken im Programm?    | Die Namen unter jeder Karte, mit der eingebauten Version.                                          |
| Unter welcher Lizenz steht eine Bibliothek? | Die Marke links in der Karte, zum Beispiel „MIT“ oder „Apache-2.0“.                                |
| Wer hält das Urheberrecht?                  | Die fett gesetzte Zeile der Karte und der volle Text unter **Text zeigen**.                        |
| Warum steht „Standardtext“ im Text?         | Die Bibliothek bringt keine eigene Lizenzdatei mit; die Karte zeigt den Standardtext ihrer Lizenz. |

### Beispiel

Man fragt Sie, unter welcher Lizenz die Bibliothek `axum` steht. Sie tippen „axum“ ins Suchfeld, sehen, dass sie mit zwei weiteren Bibliotheken unter MIT steht, öffnen **Text zeigen** und lesen den Rechteinhaber.

### Grenzen

- Die Liste umfasst, was in das Programm und seine Seiten eingebaut ist. Die Sprachwerkzeuge, die Sie für Ebene 2 selbst installieren (zum Beispiel `scip-go`), gehören nicht zu CodeSkimr und stehen nicht darin.
- Die Liste entsteht beim Bau des Programms und nennt die Versionen dieses Baus.
