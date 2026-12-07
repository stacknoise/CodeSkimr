package counting;

public class Arguments {
    void plain(int a) { }
    void many(int... rest) { }

    void run(int[] list) {
        plain(1);
        plain();
        many(1, 2, 3);
        plain(list.length > 0 ? 1 : 2);
        plain(value(1, 2));
        this.plain(1);
        Runnable r = () -> plain(1);
    }

    int value(int a, int b) { return a + b; }
}
