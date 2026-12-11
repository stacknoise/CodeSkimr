"""Template-method inheritance: variants fill steps; a method takes the base as parameter."""


class StageWidget:
    def render(self) -> str:
        return self.header() + self.body()

    def header(self) -> str:
        return "h"

    def body(self) -> str:
        return ""

    def attach(self, parent: "StageWidget") -> None:
        self.parent = parent


class Drum(StageWidget):
    def body(self) -> str:
        return "drum"


class Wheel(StageWidget):
    def body(self) -> str:
        return "wheel"
