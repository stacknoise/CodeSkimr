namespace Demo;

public sealed record Item(int Id, bool Flag);

public sealed record Entry(int Id, bool Flag, string Label);

public static class Make
{
    public static Item One() => new Item(1, Flag: true);

    public static Entry Two() => new Entry(2, Flag: false, "x");

    public static Item Three() => new(3, Flag: true);

    public static void Call() => Log(Flag: true);

    public static void Log(bool Flag) { }

    public static void Show(Item item) { }

    public static void Hand() => Show(new(4, Flag: true));
}
