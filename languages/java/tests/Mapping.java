// Fixture for the plain mappings of ADR 0160. The expected values are in
// crates/adapters/parsing/tests/java_metrics.rs.
package mapping;

public class Mapping {
    record Row(int id, String name) {}

    // Names, fields and a method call with names.
    Row read(Source row, Owner owner) {
        return new Row(row.id(), owner.name);
    }

    // Names only.
    Row shorthand(int id, String name) {
        return new Row(id, name);
    }

    // A call with a working argument is not plain.
    Row computes(Source row) {
        return new Row(row.get(compute(1)), row.name());
    }

    // A branch is not plain.
    Row branches(Source row, boolean flag) {
        return new Row(flag ? 1 : 2, row.name());
    }

    // A statement before the value is not plain.
    Row lets(Source row) {
        int id = row.id();
        return new Row(id, row.name());
    }

    // Arithmetic is not plain.
    Row arithmetic(Source row) {
        return new Row(row.id() + 1, row.name());
    }

    // No object creation at all.
    int sum(int a, int b) {
        return a + b;
    }

    // A text as argument of a call is not plain (names only, as in the Rust pack).
    Row textArgument(Source row) {
        return new Row(row.get("id"), row.name());
    }
}
