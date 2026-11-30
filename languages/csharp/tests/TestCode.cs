class TestCode
{
    void Production() {}

    [Fact]
    void Marked() {}

    [Theory]
    [InlineData(1)]
    void Theoretical(int value) {}

    [Obsolete("old")]
    void Obsolete() {}
}

[TestFixture]
class Fixture
{
    void Inside() {}
}
