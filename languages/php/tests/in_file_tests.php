<?php

function production(): int
{
    return 1;
}

class OrderTest
{
    public function helper(): int
    {
        return 1;
    }

    public function testTotal(): void
    {
    }
}

class Plain
{
    #[Test]
    public function marked(): void
    {
    }

    #[Deprecated]
    public function unmarked(): void
    {
    }
}

class Contest
{
    public function run(): void
    {
    }
}

class Checks extends TestCase
{
    public function build(): int
    {
        return 1;
    }
}
