namespace Counting;

public class Calls
{
    public void Plain(int a) { }
    public void Many(params int[] rest) { }

    public void Run(int[] list)
    {
        Plain(1);
        Plain();
        Plain(a: 1);
        Plain(/* none */ 1);
        Plain(out var x);
        Many(1, 2, 3);
        Plain(list.Length > 0 ? 1 : 2);
        Plain(() => 1);
        Plain(GetValue(1, 2));
        this.Plain(1);
    }

    private int GetValue(int a, int b) => a + b;
}
