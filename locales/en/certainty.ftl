# The filter by certainty and the note that a list is preliminary (ADR 0171), shared by the lists of usages.

certainty-label = Certainty
certainty-all = All { $count }
certainty-verified = Verified only { $count }
certainty-unverified = Presumed only { $count }
certainty-preliminary = Preliminary: { $unverified } of { $total } places are not verified
certainty-empty-verified = No place is verified by level 2.
certainty-empty-unverified = Every place of this list is verified by level 2.
