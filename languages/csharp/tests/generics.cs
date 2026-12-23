namespace Demo.Generics;

public interface IShape
{
    double Area();
}

public interface IPlain
{
    double Area();
}

public class Square : IShape
{
    public double Area() => 4;
}

public class Wall
{
    public double Area() => 8;
}

public class Painter<T> where T : IShape
{
    private T shape;

    public double Cost(T item) => item.Area() + shape.Area();
}

public class Tools
{
    public double Sum<T>(T item) where T : IShape => item.Area();

    public double Twice<T>(T item) where T : IShape, IPlain => item.Area();

    public double Open<T>(T item) where T : class => item.Area();
}
