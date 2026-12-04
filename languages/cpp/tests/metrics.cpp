int plain(void) { return 1; }

int branches(int a, int b) {
    if (a > 0 && b > 0) { return 1; }
    else if (a < 0 || b < 0) { return 2; }
    return a > b ? a : b;
}

void loops(int *xs, int n) {
    for (int i = 0; i < 3; i++) { }
    while (n > 0) { break; }
    do { } while (0);
}

const char *cases(int k) {
    switch (k) {
        case 1:
        case 2:
            return "a";
        default:
            return "b";
    }
}

int calls(int *p) {
    int total = 0;
    total += p[0] + helper(p, 2);
    return total;
}

int helper(int *p, int n);

int ranges(const int (&xs)[3]) {
    int s = 0;
    for (int x : xs) { s += x; }
    return s;
}

int handlers() {
    try { return 1; }
    catch (const int &e) { return 2; }
    catch (...) { return 3; }
}

bool words(bool a, bool b) { return a and b or not a; }

int lambdas(int n) {
    auto f = [n](int x) { return x > 0 ? x : n; };
    return f(1);
}
