"""A client that only passes plain wire types around: no subscribe/notify."""


class Wire:
    pass


class UserWire(Wire):
    pass


class TaskWire(Wire):
    pass


class ApiClient:
    def fetch(self, kind: str) -> Wire:
        return Wire()

    def push(self, item: Wire) -> None:
        return None
