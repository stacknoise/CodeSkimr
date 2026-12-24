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

// A class in the global scope and a definition of its method outside any namespace.
struct Twin {
    int go() const;
};

int Twin::go() const { return 3; }
