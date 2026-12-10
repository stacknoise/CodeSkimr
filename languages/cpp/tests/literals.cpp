/* Fixture for the rule of no literals (ADR 0058). Expected values: cpp_metrics.rs. */

int clean(int a) {
    return a + 0 + 1;
}

int numbers(int a) {
    return a * 42 + 0x10 + 017;
}

double floats(void) {
    return 0.0 + 1.0f + 2.5;
}

const char *strings(void) {
    const char *first = "x";
    char *second = "z";
    char c = 'y';
    return "ab" "cd";
}

char *blank(void) {
    char *none = "";
    char *utf = u8"";
    return L"";
}

int constant(void) {
    const int LIMIT = 99;
    int other = 98;
    return LIMIT + other;
}

int words() {
    int *p = nullptr;
    p = new int(7);
    delete p;
    return 0;
}
