"""Cases of the no-literals rule (ADR 0058): one function per case."""


def clean(items):
    """A docstring is no literal."""
    total = 0
    for item in items:
        total += 1
    return total + item.count


def numbers():
    return 42 + 0 + 1 + 2.5


def strings(name):
    label = "x" + 'y'
    return f"{name}!" + label


def annotated(first: "Order", second: int = 7) -> "Order":
    return first


def joined():
    return "a" "b"


def interpolated(data):
    return f"{data['k']}"


def substituted(first, second):
    return f"{first}{second}"


def substituted_with_separators(first, second):
    return f"{first} {second}%" + f"{first}-{second}"


def substituted_with_text(first):
    return f"{first}-x"


def flags():
    return True or False or None


class Holder:
    FIELD = 99

    def method(self):
        """Doc."""
        return [1, 2, 3]


def raising(value):
    """Texts that only describe are exceptions (ADR 0135)."""
    if value is None:
        raise ValueError("value is missing")
    return value


def raising_computed(value):
    raise ValueError("bad " + value)


def describing(log, value):
    log.info("value is %s", value)
    return value or ""


def returning():
    return "kept"


class Failure(Exception):
    def __init__(self, name):
        super().__init__("failed")
        self.name = name


class Service:
    def __init__(self, store, clock, queue):
        """Wires the parts."""
        self.store = store
        self.clock = clock
        self.queue = queue.items

    def other(self, store, clock):
        self.store = store


class Working:
    def __init__(self, store):
        self.store = store
        self.count = len(store)


class Branching:
    def __init__(self, store):
        if store:
            self.store = store


class Defaulted:
    def __init__(self, events=None):
        self.events = events or NoEvents()


def weights():
    return 1.0 + 0.0 + 2.5


def raising_interpolated(value):
    raise ValueError(f"bad {value}")


class Seeded:
    def __init__(self, store):
        self.store = store
        self.rounds: dict[str, int] = {}
        self.items = []
        self.label = ""
        self.limit = 3


class SeededFilled:
    def __init__(self, store):
        self.store = store
        self.items = [store]


def describing_keys(value):
    return {"first": value, "second": value + 2}


def cast_type_name(value):
    return cast("Item", value)


def translated(self):
    return self.text("save-button") + other("raw-text") + self.ensure_name("field", "kept")


def negative(value):
    return value - 2 - -2 + 7
