int production() { return 1; }

TEST(Suite, Adds) {
  int a = production();
}

TEST_F(Fixture, Checks) {
  int b = 2;
}

BOOST_AUTO_TEST_CASE(boost_case) {
  int c = 3;
}

void testimony() {}
