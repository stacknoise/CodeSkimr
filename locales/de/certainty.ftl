# Der Filter nach Sicherheit und der Hinweis, dass eine Liste vorläufig ist (ADR 0171), gemeinsam für die Listen mit Verwendungen.

certainty-label = Sicherheit
certainty-all = Alle { $count }
certainty-verified = Nur geprüft { $count }
certainty-unverified = Nur vermutet { $count }
certainty-preliminary = Vorläufig: { $unverified } von { $total } Stellen ungeprüft
certainty-empty-verified = Keine Stelle ist von Stufe 2 geprüft.
certainty-empty-unverified = Jede Stelle dieser Liste ist von Stufe 2 geprüft.

# Die Karte „Wie sicher ist dieses Ergebnis?“ der Seiten Regeln und Schichten (ADR 0181).
certainty-judged-title = Wie sicher ist dieses Ergebnis?
certainty-judged-sentence = { $certain } von { $total } Verweisen ({ $percent } %) sind sicher. Die vermuteten ({ $presumed }) werden nicht bewertet, „0 Verstöße“ heißt also: keiner unter den sicheren.
certainty-judged-all = Alle { $total } Verweise sind sicher, die Regeln bewerten alle.
certainty-judged-none = Noch keine Verweise zu bewerten.
certainty-judged-bar = Sichere Verweise: { $percent } %
certainty-judged-language = { $percent } % sicher
certainty-judged-legend-certain = sicher (bewertet)
certainty-judged-legend-presumed = vermutet (nicht bewertet)
