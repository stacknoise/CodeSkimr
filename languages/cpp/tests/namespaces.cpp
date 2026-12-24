// Namespaces: anonymous, nested (C++17), reopened, and a definition outside its class.
namespace shop {
class Order {
public:
    int total() const;
};
}

namespace shop::billing {
struct Invoice {
    int amount;
};
}

namespace {
int hidden() { return 1; }
}

namespace shop {
int Order::total() const { return hidden(); }
}

int free_function() { return 2; }
