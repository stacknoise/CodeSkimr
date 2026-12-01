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

TEST_P(Param, Runs) {
  int d = 4;
}

int TEST_ENABLED() { return 5; }

int TESTED_VALUE() { return 6; }
