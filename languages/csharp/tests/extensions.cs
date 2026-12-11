using System;
using static Demo.Util.Helpers;

namespace Demo.Util
{
    public static class Helpers
    {
        public static int Twice(int x) => x * 2;
        public static string Shout(this string text) => text + "!";
        public static string Pad(this string text, int n) => text + n;
    }

    public static class Other
    {
        public static string Shout(this int value) => "x";
    }

    public class Inner
    {
        public int Size() => 1;
    }

    public class Outer
    {
        public Inner Part = new Inner();
        public Inner Get() => Part;
    }

    public class Own
    {
        public int Pad(int n) => n;
    }

    public class User
    {
        public void Run(string s, Outer o)
        {
            var a = s.Shout();
            var b = Twice(3);
            var c = o.Part.Size();
            var d = o.Get().Size();
            var e = s.Pad(2);
            var f = new Own().Pad(1);
            var g = s.Length;
        }
    }
}
