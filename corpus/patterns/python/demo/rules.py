"""Strategy through typing.Protocol (no inheritance) and a registry factory."""
from types import MappingProxyType
from typing import Protocol


SALE_PERCENT = 80
BULK_PERCENT = 90
PERCENT = 100


class PriceRule(Protocol):
    def apply(self, total: int) -> int: ...


class FlatRate:
    def apply(self, total: int) -> int:
        return total


class SaleRate:
    def apply(self, total: int) -> int:
        return total * SALE_PERCENT // PERCENT


class BulkRate:
    def apply(self, total: int) -> int:
        return total * BULK_PERCENT // PERCENT


class Checkout:
    def __init__(self, rule: PriceRule) -> None:
        self._rule = rule

    def price(self, total: int) -> int:
        return self._rule.apply(total)


_RULES = MappingProxyType({"flat": FlatRate, "sale": SaleRate, "bulk": BulkRate})


class PriceRuleFactory:
    def __init__(self, registry=_RULES) -> None:
        self._registry = registry

    def create(self, kind: str) -> PriceRule:
        return self._registry[kind]()


class LoggedRate:
    """Wraps another rule and adds behaviour around it: a decorator."""

    def __init__(self, inner: PriceRule) -> None:
        self._inner = inner

    def apply(self, total: int) -> int:
        return self._inner.apply(total)
