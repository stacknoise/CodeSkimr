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

public class Plain
{
    private readonly string _name;
    private readonly object _store;

    public Plain(string name, object store)
    {
        this._name = name;
        _store = store ?? new object();
    }
}

public class Computes
{
    private int _count;

    public Computes(System.Threading.Tasks.Task<int> task)
    {
        _count = Compute(task).Result;
    }

    private static System.Threading.Tasks.Task<int> Compute(System.Threading.Tasks.Task<int> task) => task;
}

public class Heavy
{
    private object _store;

    public Heavy(object store)
    {
        _store = store ?? new System.Text.StringBuilder(Make());
    }

    private static int Make() => 1;
}

public class ChecksWithCall
{
    public ChecksWithCall(string name)
    {
        System.ArgumentNullException.ThrowIfNull(name.Trim());
    }
}
