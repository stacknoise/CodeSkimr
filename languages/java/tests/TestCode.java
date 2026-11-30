class TestCode {
    void production() {}

    @Test
    void marked() {}

    @org.junit.jupiter.api.Test
    void qualified() {}

    @ParameterizedTest
    @ValueSource(ints = 1)
    void parameterized(int value) {}

    @Deprecated
    void deprecated() {}

    void test() {}

    @Import(Test.class)
    void imported() {}

    @Test(timeout = 1)
    void withArguments() {}
}
