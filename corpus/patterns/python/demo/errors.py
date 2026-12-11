"""Exception hierarchy: inheritance only, no replaceable behaviour."""


class DemoError(Exception):
    pass


class UnknownKindError(DemoError):
    pass


class InvalidPlanError(DemoError):
    pass


class MissingEntryError(DemoError):
    pass
