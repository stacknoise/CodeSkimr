package slots

annotation class Slot

class Holder(
    val head: @Slot () -> Unit = {},
    val action: (@Slot () -> Unit)? = null,
    val body: @Slot (Int, (String) -> Int) -> Unit,
)

fun provide(content: @Slot () -> Unit) {
    content()
}

fun later(): @Slot () -> Unit = {}

fun after() {
    provide { }
}

/** Takes a `@Slot () -> Unit`, which the grammar cannot read. */
fun described() {}

const val SHAPE = "@Slot () -> Unit"
