# The screen "Does this exist already?": the questions of the MCP tools find_constants and
# find_similar_code in the UI (issue #892, ADR 0099).

nav-lookup = Exists already?
lookup-title = Does this exist already?
lookup-subtitle = Before you write something, look for a constant, a key or a similar function in the project. The answers are the same as those of `codeskimr constants` and `codeskimr similar` and of an agent.
lookup-no-project = Choose a project first to search in.
lookup-tabs-label = Kind of search
lookup-tab-constants = Constants and keys
lookup-tab-similar = Similar code
lookup-find = Search
lookup-finding = Searching
lookup-failed = The search could not be done.
lookup-snapshot = Last scan { $when }
lookup-cut = There are more matches; the first { $limit } are shown.
lookup-explorer-hint = Shows "{ $name }" in the explorer.
lookup-col-name = Name
lookup-col-owner = Path
lookup-col-path = File
lookup-col-signature = Declaration
lookup-col-kind = Kind
lookup-col-place = File
lookup-col-similarity = Similar
lookup-col-function = Function
lookup-col-lines = Lines
lookup-constants-query-label = Part of the name
lookup-constants-placeholder = Part of the name, for example timeout
lookup-need-query = Enter a part of the name first.
lookup-constants-result = { $constants ->
    [one] { NUMBER($constants) } constant
   *[other] { NUMBER($constants) } constants
}, { $keys ->
    [one] { NUMBER($keys) } key
   *[other] { NUMBER($keys) } keys
}
lookup-constants-heading = Constants
lookup-constants-none = No constant has this name. What you plan does not exist in the code yet.
lookup-constants-table = Constants with this name
lookup-keys-heading = Keys
lookup-keys-table = Keys with this name
lookup-keys-none = No key of a configuration file or a translation has this name.
lookup-keys-not-searched = Keys are only searched if the project is a folder on this computer and you may read source code.
lookup-key-config = Configuration
lookup-key-i18n = Translation
lookup-mode-label = Starting point
lookup-mode-snippet = Paste code
lookup-mode-symbol = Function of the project
lookup-language-label = Language
lookup-language-choose = Choose a language
lookup-snippet-label = Code you look for something similar to
lookup-snippet-placeholder = Paste the code you want to write or just wrote.
lookup-symbol-label = Function
lookup-symbol-placeholder = Name of the function, for example formatMoney; a part of the name is enough
lookup-symbol-list-label = Functions found
lookup-symbol-pick = Choose function
lookup-symbol-pick-title = Choose the function to search similar code for
lookup-symbol-choose = Several functions match this name. Choose the function in the list that you want similar code for.
lookup-need-snippet = Paste some code first.
lookup-need-language = Choose the language of the code first.
lookup-need-symbol = Enter the name of a function first.
lookup-similar-result = { $count ->
    [one] { NUMBER($count) } similar function
   *[other] { NUMBER($count) } similar functions
} from { $min } %
lookup-similar-none = No function is similar enough to reach the threshold of { $min } %.
lookup-similar-table = Similar functions
