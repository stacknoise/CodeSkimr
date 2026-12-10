// Fixture for the plain mappings of ADR 0160. The expected values are in
// crates/adapters/parsing/tests/csharp_metrics.rs.
namespace Mapping;

public record Row(int Id, string Name);

public class Pair
{
    public int Id { get; set; }
    public string Name { get; set; }
}

public class Mapper
{
    // Arguments of names, fields and a method call with names.
    public Row Read(Source row, Owner owner)
    {
        return new Row(row.Id, owner.Name);
    }

    // An initializer with names.
    public Pair Fill(Source row, Owner owner)
    {
        return new Pair { Id = row.Id, Name = owner.Name };
    }

    // An expression body.
    public Row Arrow(Source row) => new Row(row.Get(0), row.Name);

    // A call with a working argument is not plain.
    public Row Computes(Source row)
    {
        return new Row(row.Get(Compute(1)), row.Name);
    }

    // A branch is not plain.
    public Row Branches(Source row, bool flag)
    {
        return new Row(flag ? 1 : 2, row.Name);
    }

    // A statement before the value is not plain.
    public Row Lets(Source row)
    {
        var id = row.Id;
        return new Row(id, row.Name);
    }

    // Arithmetic is not plain.
    public Row Arithmetic(Source row) => new Row(row.Id + 1, row.Name);

    // No object creation at all.
    public int Sum(int a, int b)
    {
        return a + b;
    }

    // A text as argument of a call is not plain (names only, as in the Rust pack).
    public Row TextArgument(Source row) => new Row(row.Get("id"), row.Name);
}
