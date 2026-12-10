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

/// The template and its specializations.
template <typename T> struct Traits { int primary; };
template <typename T> struct Traits<T *> { int pointer; };
template <> struct Traits<int> { int integer; };

/// A class with an export macro and an attribute.
class EXPORT_API Exported { public: int shown; };
class EXPORT_API [[nodiscard]] Checked final { int hidden; };

STATEMENT_MACRO_PUSH(4100)
namespace after_macro { int inside() { return 1; } }

/// Aliases of every shape.
struct Aliases {
    typedef typename std::tuple_element<1, Pair>::type Dependent;
    typedef MACRO_TYPE_(T) FromMacro;
    typedef int *Pointer;
    typedef void (*Callback)(int);
    using Using = typename Pair::Result;
};

constexpr char kTable[] = "x";
const char *const kText = "y";
static const char *const kNames[] = {"a", "b"};
