// Fixture for the cognitive complexity, parameter and literal counts (ADR 0048, ADR 0058). The
// expected values are in crates/adapters/parsing/tests/kotlin_metrics.rs.
package demo

class Cognitive(private val a: Int, private val b: String) {
    constructor(a: Int) : this(a, "") {
        if (a > 0 && a < 9) {
            println(a)
        }
    }

    fun straight(a: Int): Int = a + 1

    fun nested(a: Int, b: Int): Int {
        if (a > 0) {
            for (i in 0 until b) {
                if (a > b) {
                    return 1
                }
            }
        }
        return 0
    }

    fun chain(a: Int): Int {
        if (a == 1) {
            return 1
        } else if (a == 2) {
            return 2
        } else {
            return 3
        }
    }

    fun runs(a: Boolean, b: Boolean, c: Boolean, d: Boolean): Boolean = (a && b && c) || d

    fun handler(x: String): Int {
        try {
            return x.toInt()
        } catch (error: NumberFormatException) {
            if (x.isNotEmpty()) {
                return 1
            }
        }
        return 0
    }

    fun callbacks(items: List<Int>) {
        items.forEach { x ->
            if (x > 1) {
                println(x)
            }
        }
    }

    fun branches(a: Int): Int {
        return when (a) {
            1 -> 1
            2 -> 2
            else -> 0
        }
    }

    fun loops(a: Int): Int {
        var n = a
        while (n > 0) {
            n--
        }
        do {
            n++
        } while (n < 3)
        outer@ for (x in 1..2) {
            for (y in 3..4) {
                if (x == y) {
                    continue@outer
                }
            }
        }
        return n
    }

    fun many(a: Int, b: String, c: Int = 3, vararg rest: Int): Int = a + c + rest.size + b.length

    fun ternaries(a: Int, b: Int): Int = if (a > 0) (if (b > 0) 1 else 2) else 3

    fun elvis(a: Int?, b: Int?): Int = a ?: b ?: 0
}
