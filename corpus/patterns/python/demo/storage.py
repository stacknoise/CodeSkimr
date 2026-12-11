"""Repository through typing.Protocol, created by free functions."""
from typing import Protocol


MEMORY = "memory"


class ItemRepository(Protocol):
    def get(self, key: str) -> str: ...

    def save(self, key: str, value: str) -> None: ...


class MemoryItemStore:
    def __init__(self) -> None:
        self._items: dict[str, str] = {}

    def get(self, key: str) -> str:
        return self._items[key]

    def save(self, key: str, value: str) -> None:
        self._items[key] = value


class FileItemStore:
    def get(self, key: str) -> str:
        return key

    def save(self, key: str, value: str) -> None:
        return None


def create_item_store(kind: str) -> ItemRepository:
    return MemoryItemStore() if kind == MEMORY else FileItemStore()


class ItemService:
    def __init__(self, repository: ItemRepository) -> None:
        self._repository = repository
