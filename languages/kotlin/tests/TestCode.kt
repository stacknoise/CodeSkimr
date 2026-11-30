class TestCode {
    fun production() {}

    @Test
    fun marked() {}

    @ParameterizedTest
    fun parameterized(value: Int) {}

    @Deprecated("old")
    fun deprecated() {}

    @Import(Test::class)
    fun imported() {}
}
