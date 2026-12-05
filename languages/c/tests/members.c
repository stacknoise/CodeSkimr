#define MAX_ITEMS 16
#define SQUARE(x) ((x) * (x))
#define GUARD_H

/// The limit of a list.
static const int LIMIT = 10;
const char *const NAME = "x";
int counter = 0;

/** A node of a list.
 * Second line. */
struct node {
    /// The payload.
    int value;
    struct node *next, *prev;
    char label[8];
    char grid[2][3];
    char *cache[2][3];
    int (*visit)(struct node *);
};

/// Colors of the palette.
enum color {
    /// The first one.
    RED,
    GREEN = 2,
    BLUE
};

typedef unsigned int uint_t;
typedef struct node node_t;

/// Counts the nodes.
static int count(struct node *n) {
    return n ? 1 + count(n->next) : 0;
}

int visit(struct node *n);

int walk(struct node *n) {
    return n->visit(n);
}

#include "members.h"
#include <stdio.h>

static int total(struct node *head, node_t *spare) {
    int sum = LIMIT;
    uint_t n = (uint_t)sizeof(struct node);
    head->value += 1;
    sum = sum + head->value;
    return count(head) + sum + n + (int)(spare != 0);
}

/* An export macro in front of the type and a name in parentheses. */
EXPORT_API callback_t exported_one (state *L, callback_t cb) { return cb; }
EXPORT_API state *(exported_two) (void) { return 0; }
EXPORT_API size_t exported_three (state *L) { return 1; }

typedef int (*callback_type)(state *L);
typedef state *state_pointer;
typedef int rows_type[4];
typedef void hook_type(int);
typedef void *(*allocator_type)(void *ud, size_t size);

static const luaL_Reg table_functions[] = { {"a", 0}, {0, 0} };
static const char *const table_names[] = { "x", "y" };
