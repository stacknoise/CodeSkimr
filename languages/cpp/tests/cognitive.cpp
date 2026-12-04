/* Fixture for the cognitive complexity, parameters and literals (ADR 0048). The expected values
   are in crates/adapters/parsing/tests/cpp_metrics.rs. */

int straight(int a) {
    return a + 1;
}

int nested(int a, int b) {
    if (a > 0) {
        for (int i = 0; i < b; i++) {
            if (a > b) {
                return 1;
            }
        }
    }
    return 0;
}

int chain(int a) {
    if (a == 1) {
        return 1;
    } else if (a == 2) {
        return 2;
    } else {
        return 3;
    }
}

int runs(int a, int b, int c, int d) {
    return a && b && c || d;
}

int branches(int k) {
    switch (k) {
        case 1:
            return 1;
        case 2:
            return 2;
        default:
            return 3;
    }
}

int jumps(int n) {
    int r = 0;
loop:
    r += n ? 1 : 2;
    if (r < 10) goto loop;
    return r;
}

int varargs(const char *fmt, ...) {
    return fmt != 0;
}

int *pointer(int *p, int n) {
    return p + n;
}

int none(void) {
    return 0;
}

static int loopy(int n) {
    int s = 0;
    while (n > 0) {
        do {
            s++;
        } while (s < 3);
        n--;
    }
    return s;
}

int& ref(int& a, int b = 2) {
    return a;
}

template <typename... T>
int pack(T... rest) {
    return 0;
}

int catching(int a) {
    try {
        if (a > 0) {
            throw a;
        }
    } catch (int e) {
        if (e > 1) {
            return e;
        }
    }
    return 0;
}

int callbacks(int a) {
    auto f = [a](int x) {
        if (x > 0) {
            return x;
        }
        return a;
    };
    return f(1);
}

int ranges(int (&xs)[3]) {
    int s = 0;
    for (int x : xs) {
        if (x > 1) {
            s += x;
        }
    }
    return s;
}
