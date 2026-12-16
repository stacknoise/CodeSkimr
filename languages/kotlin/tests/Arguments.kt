package counting

class Arguments {
    fun plain(a: Int) {}
    fun optional(a: Int, b: Int = 2) {}
    fun many(vararg rest: Int) {}

    fun run(list: IntArray) {
        plain(1)
        plain(a = 1)
        many(1, 2, 3)
        many(*list)
        optional(1)
        this.plain(value(1, 2))
        plain(1) { }
        plain { }
        val r = { plain(1) }
    }

    fun value(a: Int, b: Int): Int = a + b
}
