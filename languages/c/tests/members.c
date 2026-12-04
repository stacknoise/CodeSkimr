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
