// Constructs that the first C++ pack missed (ADR 0174, amendment five).
#include <string>

namespace core::util {

/// Converts to a flag.
struct Flag {
  explicit operator bool() const { return on_; }
  operator std::string() const { return "on"; }
  bool on_ = false;
  bool (*check)(const Flag&, int);
};

struct Outer {
  struct Inner;
  void Run();
};

struct Outer::Inner {
  int Size() const;
};

}  // namespace core::util

namespace core::util {

bool operator==(const Flag& a, const Flag& b) { return a.on_ == b.on_; }
std::ostream& operator<<(std::ostream& os, const Flag& f);
std::ostream& operator<<(std::ostream& os, const Outer& o) { return os; }

}  // namespace core::util

GTEST_API_ std::string Describe(int value) { return {}; }

extern "C" inline void* ThreadEntry(void* arg) { return arg; }

namespace core::util {
void Outer::Inner::Reset() {}
}  // namespace core::util

namespace core::util {
const char* const Outer::kName = "outer";
const int Outer::kLimit = 3;
}  // namespace core::util

typedef struct _stat StatStruct;
typedef Gen<int>(GeneratorFunc)();
typedef std::ostream& (*Manipulator)(std::ostream&);

struct Holder {
  Flag* first = nullptr;
  Flag const second;
  const Flag* (*find)(const Holder&);
};

/**
EXPORT the value of the flag.
*/
int ExportedValue() { return 1; }
