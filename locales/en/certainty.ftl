# The filter by certainty and the note that a list is preliminary (ADR 0171), shared by the lists of usages.

certainty-label = Certainty
certainty-all = All { $count }
certainty-verified = Verified only { $count }
certainty-unverified = Presumed only { $count }
certainty-preliminary = Preliminary: { $unverified } of { $total } places are not verified
certainty-empty-verified = No place is verified by level 2.
certainty-empty-unverified = Every place of this list is verified by level 2.

# The card "How sure is this result?" of the screens Rules and Layers (ADR 0181).
certainty-judged-title = How sure is this result?
certainty-judged-sentence = { $certain } of { $total } references ({ $percent } %) are certain. The presumed ones ({ $presumed }) are not judged, so "0 violations" means none among the certain ones.
certainty-judged-all = All { $total } references are certain, so the rules judge all of them.
certainty-judged-none = No references to judge yet.
certainty-judged-bar = Certain references: { $percent } %
certainty-judged-language = { $percent } % certain
certainty-judged-legend-certain = certain (judged)
certainty-judged-legend-presumed = presumed (not judged)
