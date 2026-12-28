namespace Demo;

public interface IGuardClause { }

public sealed class Guard : IGuardClause
{
    public static IGuardClause Against { get; } = new Guard();
    private Guard() { }
}

public static class GuardClauseExtensions
{
    public static T Null<T>(this IGuardClause guardClause, T input, string name) where T : class
    {
        return input;
    }
}

public class Use
{
    public void Run(object o)
    {
        Guard.Against.Null(o, "o");
        IGuardClause g = Guard.Against;
        g.Null(o, "o");
    }
}
