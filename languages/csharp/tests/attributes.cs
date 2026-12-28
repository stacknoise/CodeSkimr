namespace Demo;

public sealed class MarkerAttribute : System.Attribute { }

public sealed class PlainMark : System.Attribute { }

public sealed class TypedAttribute<T> : System.Attribute { }

[Marker]
public class Sample
{
    [Demo.Marker]
    public int A;

    [PlainMark, Typed<int>]
    public int B;

    [MarkerAttribute]
    public int C;
}
