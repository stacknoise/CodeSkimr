"""Data models with a serialising base class."""
from dataclasses import dataclass


class Model:
    def to_dict(self) -> dict:
        return dict(self.__dict__)


@dataclass
class Person(Model):
    name: str


@dataclass
class Task(Model):
    title: str
    owner: Person


@dataclass
class Round(Model):
    tasks: list[Task]


def dump(model: Model) -> dict:
    return model.to_dict()
