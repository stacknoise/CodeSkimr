# Fixture for the plain mappings of ADR 0160. The expected values are in
# crates/adapters/parsing/tests/python_metrics.rs.


def read(row, owner):
    # Names, fields, a subscript and a method call with names.
    return Row(id=row[0], name=owner.name, extra=row.get(key))


def positional(row, owner):
    return Row(row.id, owner.name)


def as_dict(row, owner):
    return {"id": row.id, "name": owner.name}


def computes(row):
    return Row(id=row.get(compute(1)), name=row.name)


def branches(row, flag):
    return Row(id=1 if flag else 2, name=row.name)


def lets(row):
    ident = row.id
    return Row(id=ident, name=row.name)


def arithmetic(row):
    return Row(id=row.id + 1, name=row.name)


def total(a, b):
    return a + b


def text_argument(row):
    return Row(id=row.get("id"), name=row.name)
