"""Template-method inheritance: variants fill steps; a method takes the base as parameter."""


DRUM = "d"
WHEEL = "w"


class StageWidget:
    def render(self) -> str:
        return self.header() + self.body()

    def header(self) -> str:
        return ""

    def body(self) -> str:
        return ""

    def attach(self, parent: "StageWidget") -> None:
        self.parent = parent


class Drum(StageWidget):
    def body(self) -> str:
        return DRUM


class Wheel(StageWidget):
    def body(self) -> str:
        return WHEEL
