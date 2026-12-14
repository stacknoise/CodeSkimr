# Die Seite „Pfad“ und ihre Aktionen im Explorer: der kürzeste Aufrufpfad zwischen zwei Symbolen (ADR 0217, Mock 88).

nav-path = Pfad
callpath-aria = Kürzester Aufrufpfad zwischen zwei Symbolen
callpath-from = Von
callpath-to = Nach
callpath-none = nicht gewählt
callpath-pick-from = Symbol wählen, bei dem der Pfad beginnt
callpath-pick-to = Symbol wählen, bei dem der Pfad endet
callpath-count = Pfade
callpath-tests = Testcode mitzählen
callpath-shown = Zeigen
callpath-shown-flow = Ablaufdiagramm
callpath-flow-no-layer = ohne Schicht
callpath-flow-aria = Ablaufdiagramm des gewählten Pfads
callpath-shown-list = Schritte
callpath-shown-sequence = Sequenzdiagramm
callpath-level2 = Mit Stufe 2 prüfen
callpath-level2-off = Stufe 2 ist für dieses Projekt nicht verfügbar, oder jeder Schritt ist schon geprüft.
callpath-hint = Wähle ein Start- und ein Zielsymbol. Im Explorer füllen „Vom Objekt“ und „Zum Objekt“ je ein Ende.
callpath-loading = Der Pfad wird gesucht …
callpath-failed = Der Pfad konnte nicht gesucht werden.
callpath-count-line = { $count ->
    [one] 1 Pfad
   *[other] { $count } Pfade
  }, { $depth } Schritte tief gesucht. Der kürzeste steht vorn.
callpath-none-found = Kein Pfad innerhalb von { $depth } Schritten. Das heißt nicht, dass es keinen gibt: Aufrufe, die der Scan nicht sieht, etwa über Reflection oder von außerhalb des Projekts, stehen nicht im Index.
callpath-cut = Die Suche hat ihre Grenze erreicht, deshalb kann es einen kürzeren oder anderen Pfad geben.
callpath-steps-show = Schritte dieses Pfads zeigen
callpath-steps-hide = Schritte dieses Pfads ausblenden
callpath-route = Pfad { $number }
callpath-length = { $count ->
    [one] 1 Schritt
   *[other] { $count } Schritte
  }
callpath-presumed-count = { $count ->
    [one] 1 Schritt ist vermutet
   *[other] { $count } Schritte sind vermutet
  }
callpath-col-call = Aufruf
callpath-col-place = Stelle
callpath-col-check = Prüfung
callpath-checked-tip = Der Verweis ist sicher, oder Stufe 2 hat ihn erzeugt.
callpath-presumed-tip = Der Auflöser ist nicht sicher, welches Symbol aufgerufen wird. Ein Pfad ist so sicher wie sein schwächster Schritt.
callpath-alternatives = Andere Symbole, die diese Stelle aufrufen kann:
callpath-action-from = Vom Objekt
callpath-action-from-tip = Setzt dieses Symbol als Start eines Aufrufpfads und öffnet die Seite „Pfad“.
callpath-action-to = Zum Objekt
callpath-action-to-tip = Setzt dieses Symbol als Ziel eines Aufrufpfads und öffnet die Seite „Pfad“.
callpath-swap-tip = Tauscht Start und Ziel des Pfads.
callpath-reach-from-title = Symbole, die dieses erreichen kann
callpath-reach-to-title = Symbole, die dieses erreichen können
callpath-reach-empty = Von hier führt innerhalb von { $depth } Schritten kein Aufrufweg zu einem anderen Symbol. Wähle das andere Ende von Hand mit der Schaltfläche dieses Endes.
callpath-reach-empty-to = Zu diesem Symbol führt innerhalb von { $depth } Schritten von keinem anderen ein Aufrufweg. Wähle das andere Ende von Hand mit der Schaltfläche dieses Endes.
callpath-reach-failed = Die Symbole, die einen Pfad möglich machen, konnten nicht gelesen werden. Die Schaltfläche des Endes durchsucht alle Symbole.
callpath-reach-steps = { $count ->
    [one] 1 Schritt
   *[other] { $count } Schritte
}
callpath-reach-cut = Die Liste ist gekürzt; die Schaltfläche des Endes grenzt sie nach dem Namen ein.
callpath-reverse = In der Gegenrichtung gibt es einen Pfad.
callpath-reverse-swap = Start und Ziel tauschen
callpath-reverse-swap-tip = Tauscht die beiden Enden und zeigt diesen Pfad.
callpath-action = Pfad
callpath-action-tip = Setzt dieses Symbol als Start oder Ziel eines Aufrufpfads.
callpath-col-kind = Verwendung
callpath-kind-call = Aufruf
callpath-kind-read = Lesen
callpath-kind-write = Schreiben
callpath-kind-type-use = Typverwendung
callpath-flow-hint = Klicke einen Pfeil oder einen Kasten an, um zu sehen, wo der Aufruf steht und wie sicher er ist.
callpath-reach-detail = { $kind } in { $path }
callpath-reach-take-to = Als Ziel übernehmen
callpath-reach-take-from = Als Start übernehmen
callpath-clear-from = Leert den Start des Pfads
callpath-clear-to = Leert das Ziel des Pfads
