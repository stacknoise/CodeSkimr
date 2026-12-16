// Fixture for the literal counts (ADR 0058, R-06). The expected values are in
// crates/adapters/parsing/tests/kotlin_metrics.rs.
package demo

const val FIELD = 42

class Literals {
    fun clean(items: IntArray): Int {
        var total = 0
        for (item in items) {
            total += 1
        }
        return total + items[0] + 1L + 0L
    }

    fun floats(): Double = 0.0 + 1.0f + 2.5

    fun numbers(): Int = 42 + 0x10 + 0b11 + 7L + 0 + 1

    fun strings(name: String, count: Int): String {
        val label = "x" + 'y'
        val block = """
            text
        """
        return name + count + label + block + "tail"
    }

    fun blank(): String {
        val none = ""
        return none + ""
    }

    fun local(): Int {
        val limit = 99
        val sum = 2 * 50
        return limit + sum + 7
    }

    @Suppress("unchecked")
    fun flags(value: Any?, names: List<String>): Boolean =
        value == null || true || false || names.contains("a")

    @Deprecated("old")
    fun annotated(@Suppress("unused") arg: String) {
        val task = { println("lambda " + 5) }
        task()
    }

    fun viaField(): Int = FIELD

    fun templated(name: String): String = "hello $name"
}
