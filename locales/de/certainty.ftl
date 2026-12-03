# Der Filter nach Sicherheit und der Hinweis, dass eine Liste vorläufig ist (ADR 0171), gemeinsam für die Listen mit Verwendungen.

certainty-label = Sicherheit
certainty-all = Alle { $count }
certainty-verified = Nur geprüft { $count }
certainty-unverified = Nur vermutet { $count }
certainty-preliminary = Vorläufig: { $unverified } von { $total } Stellen ungeprüft
certainty-empty-verified = Keine Stelle ist von Stufe 2 geprüft.
certainty-empty-unverified = Jede Stelle dieser Liste ist von Stufe 2 geprüft.
