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

    [Authorize(Roles = Test)]
    void Authorized() {}

    [Theory, InlineData(1)]
    void Listed(int value) {}
}

[TestFixture]
class Fixture
{
    void Inside() {}
}
