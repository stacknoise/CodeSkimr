using static Demo.Calc.Math;

namespace Demo.Calc
{
    public static class Math
    {
        public static int Twice(int x) => x * 2;
    }

    public static class Text
    {
        public static int Twice(int x) => x + x;
    }
}

namespace Demo.App
{
    public class Runner
    {
        public int Run() => Twice(3);
    }
}
