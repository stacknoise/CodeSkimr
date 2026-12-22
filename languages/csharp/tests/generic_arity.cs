namespace Demo.Arity;

public static class Box
{
    public static Box<T> Wrap<T>(T value) => new(value);
    public static Box<T> Empty<T>() => Wrap(default(T)!);
}

public sealed record Box<T>(T Value)
{
    public static Box<T> Copy(Box<T> other) => other;
    public static Box<T> Make() => Box.Wrap(default(T)!);
}

public sealed record Pair<A, B>(A First, B Second);

public sealed class Only<T>;

public static class Use
{
    public static void Run()
    {
        var one = Box.Wrap(1);
        var name = nameof(Box);
        var open = typeof(Box<>);
        var closed = typeof(Box<int>);
        var pair = typeof(Pair<,>);
        Box<string> text = Box.Wrap("x");
        var made = new Box<int>(2);
        var alone = nameof(Only);
    }
}

public sealed class Marker { }

public sealed class Marker<T> : System.Attribute { }

[Marker<int>]
public sealed class Tagged { }
