// Fixture for the plain mappings of ADR 0160. The expected values are in
// crates/adapters/parsing/tests/rust_metrics.rs.

struct Row {
    id: i64,
    name: String,
}

struct Pair {
    id: i64,
    name: String,
    owner: Option<i64>,
}

impl Row {
    // Fields of a row, a method with names, an associated function and a constructor name.
    fn read(row: &Source, owner: Owner) -> Pair {
        Pair {
            id: row.get(0)?,
            name: owner.name.clone(),
            owner: Some(owner.id),
        }
    }

    // Shorthand fields only.
    fn shorthand(id: i64, name: String) -> Row {
        Row { id, name }
    }

    // A method call with a working argument is not plain.
    fn computes(row: &Source) -> Row {
        Row { id: row.get(compute(1)), name: row.name() }
    }

    // A branch is not plain.
    fn branches(row: &Source, flag: bool) -> Row {
        Row { id: if flag { 1 } else { 2 }, name: row.name() }
    }

    // A statement before the value is not plain.
    fn lets(row: &Source) -> Row {
        let id = row.id();
        Row { id, name: row.name() }
    }

    // No struct expression at all.
    fn sum(a: i64, b: i64) -> i64 {
        a + b
    }

    // Wrapped in `Ok`, with a try of an associated function.
    fn wrapped(cols: &Cols, raw: String) -> Result<Row> {
        Ok(Row {
            id: cols.take()?,
            name: Name::parse(raw)?,
        })
    }

    // Arithmetic in a field works.
    fn arithmetic(id: i64, name: String) -> Row {
        Row { id: id + 1, name }
    }

    // A call of a lower case function is not a constructor.
    fn lower(raw: String) -> Row {
        Row { id: compute(raw), name: raw }
    }

    // A `let` of an associated function with names, and enum variants as values.
    fn with_let(row: &Source) -> Pair {
        let cols = Cols::new(row);
        Pair { id: cols.take()?, name: Kind::Plain, owner: None }
    }

    // An empty body has no step.
    fn nothing() {}
}
