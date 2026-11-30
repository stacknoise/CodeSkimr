namespace Demo;

public class Failure : System.Exception
{
    public Failure(string message) : base(message) { }
}

public class Stores
{
    private readonly string _name;
    private readonly object _store;

    public Stores(string name, object store)
    {
        // wiring only
        _name = name;
        this._store = store ?? throw new System.ArgumentNullException(nameof(store));
        System.ArgumentNullException.ThrowIfNull(name);
    }
}

public class Hands : Stores
{
    public Hands(string name) : base(name, new object())
    {
    }
}

public class Works
{
    private int _count;

    public Works(int count)
    {
        _count = count;
        Start();
    }

    private void Start() { }
}

public class Branches
{
    private int _count;

    public Branches(bool flag)
    {
        if (flag) { _count = 1; }
    }
}

public class Arrow
{
    private int _count;

    public Arrow(long count) => _count = (int)count;
}
