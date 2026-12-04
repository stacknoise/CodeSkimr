#define LIMIT 8

namespace geo {

/// A shape.
class Shape {
public:
    /// The area.
    virtual double area() const = 0;
    virtual ~Shape() = default;
    static const int KIND = 1;
    int sides = 0;
protected:
    int x_, *y_;
    using Id = int;
private:
    enum class Mode { Fast, Slow };
};

struct Point {
    double x;
    double y;
};

constexpr int ORIGIN = 0;
typedef unsigned long size_type;
using Index = unsigned;

}

#include "members.hpp"

namespace geo {

class Circle : public Shape, private Id {
public:
    double area() const override { return r_ * r_; }
    void grow(Point *p) { p->x += r_; total_ = helper<int>(p->x); }
private:
    double r_ = 1.0;
    int total_ = 0;
};

template <typename T> T helper(T v) { return v; }

double use(const Circle &c) {
    Circle *k = new Circle();
    std::vector<Point> pts;
    try { return c.area() + k->area(); } catch (const Shape &e) { return ORIGIN; }
}

}

namespace geo {

// No access specifier: the members of a class are private.
class Hidden {
    int secret_;
    void touch() {}
};

class Mixed {
public:
    void open() {}
protected:
    template <typename T> void tmpl(T v) {}
private:
    template <typename T> void inner(T v) {}
};

}
