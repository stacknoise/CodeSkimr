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
