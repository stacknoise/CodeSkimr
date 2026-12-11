WHERE ?4 = 0 OR (?4 = 1 AND dist IS NULL) OR (?4 = 2 AND dist > ?3) OR (?4 = 3 AND (dist IS NULL OR dist > ?3))
