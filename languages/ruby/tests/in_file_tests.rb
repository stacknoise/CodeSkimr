def production
  1
end

class OrderTest < Minitest::Test
  def setup
    @order = 1
  end

  def test_total
    assert_equal 1, @order
  end
end

class Order
  def total
    1
  end

  def test_connection
    true
  end
end

class Contest
  def run
    3
  end
end

class Checks < ActiveSupport::TestCase
  def build
    1
  end
end
