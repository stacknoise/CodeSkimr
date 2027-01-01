# Parameters

## The list

The parameters are the settings of CodeSkimr: limits of a scan, thresholds of the convention checks, ports, timeouts and more. This chapter lists every one of them with its meaning, its possible values and its default. The list always matches the version you run.

### How to open

Open **Settings** in the left bar and choose the tab **Parameters**. It shows the same list for the running program, with the value in effect and where it comes from.

### Controls

- **Search:** type words in the field below the tab bar. Every word must match the key, the value, the group or the explanation.
- **Only changed values:** a switch narrows the list to the values that differ from the default.
- **Change:** the button in a row opens a dialog with the explanation, the default and the buttons Cancel, Back to default and Save. A value saved there is stored in `ui-settings.json` in the data folder of the program.
- **Default:** the button in a row that has a saved value goes back to the default.
- **Locked:** a grey button means that the app does not change this value, with the reason as tooltip. Security relevant values can only be changed in the configuration file.

### What you can read

| Question | Answer |
| --- | --- |
| Which file wins? | Later wins: the defaults, the user file `config.toml`, the project file `.codeskimr.toml` in the scanned folder, the values saved in the app, then `--set key=value` on the command line. |
| What does the column "Set in" say? | A dash means the usual case: the value can be set in the user file `config.toml`, in the project file `.codeskimr.toml`, on the command line with `--set key=value` and in the app (dialog "Change value"), and the app value counts from the next start. Only a difference from this is written out. |
| Why is a value "Locked"? | It is security relevant (it runs project code, sends source text out, opens the local server or allows dangerous address schemes in the editor link) or it deletes kept data. It stays in the configuration file. |
| Why does a project file not change a value? | A scanned repository must not switch on running its own build scripts or lift a protective limit. The project file cannot change the groups Editor link, Export, Interface, Level 2, MCP log, Work in progress and the AI explanation, and it can only lower the 4 scan limits marked "lower only". |

### Example

A large TypeScript project runs out of memory in the scan. In the tab Parameters you search for "memory", open `scan.max_memory_mb` and raise it. The value counts from the next scan. A coworker cannot raise it by committing a `.codeskimr.toml` to the repository, because the project file may only lower this limit.

### Limits

- A key with a name that contains `token`, `secret`, `password`, `credential`, `private` or `key` is shown without its value.
- Lists and tables (for example layers, rules and bridges) are edited on their own screens or in the project file; the dialog changes only numbers, switches, the language of `.h` files and the three lists of the convention checks.

## Annotations

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `annotations.default_page_size` | How many rows a list of annotations or alerts returns when the caller names no limit. It must not exceed the most per page. | whole number | `100` | – |
| `annotations.dismissed_retention_days` | Dismissed alerts are kept this many days and then deleted. The check runs at the start and once a day. | whole number | `30` | locked in the app: deletes kept data |
| `annotations.max_assignee_chars` | Longest name of the person a task is assigned to, in characters. | whole number | `100` | – |
| `annotations.max_name_chars` | Longest qualified name of a symbol that an annotation is put on, in characters. | whole number | `500` | – |
| `annotations.max_page_size` | Most rows a list of annotations or alerts may return in one page. | whole number | `500` | – |
| `annotations.max_parameter_chars` | Longest parameter type of such a symbol, in characters. | whole number | `200` | – |
| `annotations.max_parameters` | Most parameter types of such a symbol. | whole number | `32` | – |
| `annotations.max_text_chars` | Longest text of an annotation (note, task description, reason of a critical mark), in characters. | whole number | `4000` | – |
| `annotations.max_title_chars` | Longest title of a task, in characters. It must not exceed the longest text. | whole number | `500` | – |

## Architecture layers

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `layers` | The architecture layers of a project: each has a name, the namespaces it owns and optionally the layers it may use. They are written in the project file or on the screen Layers. | list of texts | empty | not in the app: configuration file |

## Architecture rules

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `rules.cycles` | Whether a cycle between modules is a violation: off or deny. It is written in the project file or on the screen Rules. | one of: `off`, `deny` | `off` | not in the app: configuration file |
| `rules.forbid` | Dependencies that are not allowed: the module named by from must not use the one named by to. They are written in the project file or on the screen Rules. | list of texts | empty | not in the app: configuration file |
| `rules.public_api` | Modules whose inside may be used from within the module only. Each entry names the module and the prefixes that count as inside. They are written in the project file or on the screen Rules. | list of texts | empty | not in the app: configuration file |

## Bridges

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `bridges.max_links` | Most places that one bridge rule may link. A rule that matches more is reported and links nothing. | whole number | `500` | not in the app: configuration file |
| `bridges.rule` | The bridge rules of a project: contracts that link symbols of two languages, such as a route that a service offers and a client calls. It is written in the project file or on the screen Bridges. | list of texts | empty | not in the app: configuration file |

## Comparison

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `compare.base_fetch_max_bytes` | Most bytes that fetching a base from the remote may load. | whole number | `536870912` | not in the project file |
| `compare.base_fetch_seconds` | Most seconds that fetching a base from the remote may take when the local copy does not have it yet. | whole number | `120` | not in the project file |
| `compare.base_scan_max_bytes` | Most bytes of the whole tree of a base. The free disk space must be at least twice this value before anything is written. | whole number | `2147483648` | not in the project file |
| `compare.base_scan_max_depth` | Deepest folder level of the tree of a base. | whole number | `64` | not in the project file |
| `compare.base_scan_max_entries` | Most entries (files and folders) of the tree of a base that are read before it is written to the work folder. A larger tree stops the scan of the base. | whole number | `400000` | not in the project file |
| `compare.base_scan_max_file_bytes` | Most bytes of one file of a base. A larger file stops the scan of the base. | whole number | `52428800` | not in the project file |
| `compare.base_scan_max_files` | Most files of the tree of an old state (base) that is scanned for a comparison. A larger tree stops the scan of the base. | whole number | `200000` | not in the project file |
| `compare.base_scan_max_seconds` | Most seconds that writing the tree of a base may take. | whole number | `300` | not in the project file |
| `compare.base_scan_per_hour` | How many scans of a base may start per project and hour. | whole number | `6` | not in the project file |
| `compare.base_snapshots_kept` | How many snapshots of scanned bases a project keeps, at least 1. A further one replaces the oldest. | whole number | `3` | not in the project file |
| `compare.max_lines` | Most lines per side up to which the comparison of two symbols compares the lines one by one and marks the differences. A longer side is shown without marks. | whole number, at most 10000 | `2000` | – |
| `compare.max_symbols` | Most symbols that one list of a comparison (added, removed, changed, moved) holds. The totals are still counted. | whole number | `200` | – |
| `compare.max_usages` | Most usages listed per symbol whose usages a change can break. The total is still counted. | whole number | `50` | – |
| `compare.metric_loc_growth` | An object is only marked when its lines grew by at least this many. | whole number | `20` | – |
| `compare.metric_min_cc` | Smallest move of the cyclomatic complexity that counts as better or worse in the list of metric changes. A smaller move is noise. | whole number | `2` | – |
| `compare.metric_min_ce` | Smallest move of the efferent coupling that counts as better or worse. | whole number | `2` | – |
| `compare.metric_min_instability` | Smallest change of a module's instability that counts as better or worse in the comparison, in thousandths (100 means 0.10). Smaller changes are not listed. | whole number | `100` | – |
| `compare.metric_min_mi` | Smallest move of the maintainability index, in points, that counts as better or worse. | whole number | `5` | – |
| `compare.risk_many_callers` | From how many direct callers a changed symbol counts as widely used in the review of a change. This is a soft reason for the level "medium". | whole number | `10` | – |
| `compare.risk_soft_for_medium` | How many soft reasons a changed symbol needs for the level "medium" in the review of a change. One hard reason always makes it "high". | whole number | `2` | – |

## Constants search

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `keys.config_folders` | Folders of the project, relative to its root, in which the constants search looks for configuration keys. A folder that does not exist is skipped. | list of texts | `["config"]` | not in the app: configuration file |
| `keys.i18n_folders` | Folders of the project, relative to its root, in which the constants search looks for translation keys. A folder that does not exist is skipped. | list of texts | `["locales"]` | not in the app: configuration file |
| `keys.max_depth` | How many folder levels below a configured folder the constants search looks into. | whole number | `6` | – |
| `keys.max_file_kb` | Largest file, in kilobytes, that the constants search reads. | whole number | `256` | – |
| `keys.max_files` | Most files read per call of the constants search. | whole number | `200` | – |

## Convention checks

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `conventions.allowed_numbers` | Numbers that are no literals for the convention check. The list replaces the standard: leave 0 or 1 out and they are reported. An entry is written as in the code, without underscore and type suffix (2, -1, 0.5); an entry with a minus applies only to the number with a minus sign directly before it. | list of texts | `["0", "1"]` | app: from the next scan |
| `conventions.allowed_strings` | Texts that are no literals for the convention check. The list replaces the standard: leave the empty text out and it is reported. An entry is the text between the quotes (/ or utf-8); the empty text is written as two quotes (""). | list of texts | `[""]` | app: from the next scan |
| `conventions.disabled_rules` | Convention rules that are switched off, by code (CHK-101, CHK-102, CHK-104, CHK-105, CHK-106). Their findings are not reported. CHK-103 follows the layers. | list of texts | empty | not in the app: configuration file |
| `conventions.duplicate_max_owners` | If more functions than this share the same code pattern (getters, constructors), the pattern is ignored when looking for duplicates. A lower value makes the check faster on large projects. | whole number | `50` | app: from the next scan |
| `conventions.duplicate_min_lines` | Functions with fewer code lines than this are not compared for duplicates. | whole number | `8` | app: from the next scan |
| `conventions.duplicate_similarity_percent` | From how similar two functions are reported as duplicates, in percent of their syntax fingerprints. | whole number | `85` | app: from the next scan |
| `conventions.exempt_calls` | Calls whose first text argument only describes (a translation key, a field name) and is no literal for the convention check. An entry is the last name of the call (t matches t(...) and i18n.t(...)); a star at the end stands for a beginning (ensure*). Named and further arguments still count. | list of texts | `["t", "tr", "translate", "gettext", "ngettext", "_", "ensure*"]` | app: from the next scan |
| `conventions.info_rules` | Convention rules whose findings are notes instead of errors, by code. They are reported and do not make the check fail unless it runs with the option for strict mode. A code is in one list only. | list of texts | empty | not in the app: configuration file |
| `conventions.max_cognitive_complexity` | Highest cognitive complexity of a function. A higher one is reported by the convention check. | whole number | `15` | app: from the next scan |
| `conventions.max_constructor_parameters` | Most parameters of a constructor. 0 means the same limit as for other functions. A constructor that only stores its parameters is never reported. | whole number | `0` | app: from the next scan |
| `conventions.max_function_lines` | Longest function in code lines. A longer one is reported by the convention check. | whole number | `40` | app: from the next scan |
| `conventions.max_parameters` | Most parameters of a function. A function with more is reported by the convention check. | whole number | `5` | app: from the next scan |
| `conventions.test_folders` | Names of folders whose files are tests. The convention check skips them. Every folder with such a name counts, at any depth. | list of texts | `["tests", "benches"]` | app: from the next scan |
| `conventions.test_patterns` | Globs on the file relative to the project; files that match are tests and the convention check skips them. A star stays inside one folder, two stars cross folders, a pattern without a leading two stars and slash starts at the project root. | list of texts | empty | app: from the next scan |
| `conventions.warning_rules` | Convention rules whose findings are warnings instead of errors, by code. They are reported and do not make the check fail unless it runs with the option for strict mode. A code is in one list only. | list of texts | empty | not in the app: configuration file |

## Dependency map

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `graph.max_files` | Most files the file level of the matrix and the bundled view draws, the most referenced first. The rest is counted. Cycles and violations are always found among all files. | whole number | `300` | – |
| `graph.max_modules` | Most modules the tab Modules draws and lists, the most referenced first. The rest is counted. Cycles and risks are always found among all modules. | whole number | `200` | – |
| `graph.max_places` | Most places of one dependency between two modules that are listed. The total is still counted. | whole number | `100` | – |
| `graph.node_gap` | Space between two boxes of a row in the dependency view. | whole number | `24` | – |
| `graph.node_height` | Height of the box of one layer in the dependency view. | whole number | `44` | – |
| `graph.node_width` | Width of the box of one layer in the dependency view. | whole number | `160` | – |
| `graph.placement_passes` | Effort of the layout: how many passes centre the boxes between their neighbours. | whole number | `6` | – |
| `graph.rank_gap` | Space between two rows of boxes in the dependency view. | whole number | `96` | – |
| `graph.risk_instability_gap` | How much less stable the module it depends on must be before it counts as a risk. 100 means 0.10 on the scale from 0 to 1; a higher value reports fewer risks. | whole number | `100` | – |
| `graph.risk_max` | Most risks the tab Modules lists, the most used first. | whole number | `5` | – |
| `graph.risk_min_incoming` | A module counts as a risk when at least this many places use it and it depends on a less stable module. A higher value reports only the most used modules. | whole number | `10` | – |
| `graph.row_boxes` | Most boxes in one line of a row. A longer row wraps into several lines. | whole number | `8` | – |
| `graph.suggest_max_layers` | Most layers that "Suggest layers" proposes. If the dependencies make more levels, the adjacent layers with the fewest references between them merge. | whole number | `6` | – |
| `graph.sweeps` | Effort of the layout: how many sweeps run to reduce crossing edges. More sweeps give a tidier picture and take longer. | whole number | `12` | – |

## Editor link

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `editor.allowed_schemes` | The schemes that an editor address may use. Any other scheme is refused. | list of texts | `["vscode", "vscode-insiders", "vscodium", "cursor", "idea", "zed", "subl"]` | not in the project file; locked in the app: security relevant |
| `editor.url_template` | The address that Open in editor makes the browser open. {path} and {line} are replaced by the file and the line. The scheme must be one of the allowed schemes. | text | `vscode://file/{path}:{line}` | not in the project file; locked in the app: security relevant |

## Explain code

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `explain.ai.anthropic_model` | The model name sent to the API of Anthropic. | text | `claude-sonnet-5-5` | not in the project file; locked in the app: security relevant |
| `explain.ai.enabled` | Whether the source text of one symbol may be sent to an AI provider to be explained. Off by default. It can only be changed in the configuration file or in the settings of the explanation, never through this list. | on or off | off | not in the project file; locked in the app: security relevant |
| `explain.ai.local_endpoint` | Address of the local model. Only a loopback address (127.0.0.1, ::1, localhost) counts as local; any other host is refused. | text | `http://127.0.0.1:11434` | not in the project file; locked in the app: security relevant |
| `explain.ai.local_model` | The model name sent to the local endpoint. | text | `llama3.2` | not in the project file; locked in the app: security relevant |
| `explain.ai.max_chars` | Most characters of source text that are sent. A longer symbol is refused with XPL-502, never cut. | whole number | `8000` | not in the project file; locked in the app: security relevant |
| `explain.ai.max_output_tokens` | Most tokens the explanation may have. Set it in the tab "AI explanation" of the settings; a value saved there counts over this one. | whole number | `4096` | not in the project file; locked in the app: security relevant |
| `explain.ai.provider` | The provider that explains: none, anthropic (API with a key from the key store of the system) or local (a model behind a loopback address). | one of: `none`, `anthropic`, `local` | `none` | not in the project file; locked in the app: security relevant |
| `explain.ai.review_generated_markers` | Texts that mark a file as generated when one of its first 20 lines holds one. The review leaves such a file out by default; it can be ticked again. | list of texts | `["auto-generated", "DO NOT EDIT", "@generated", "Code generated"]` | not in the project file; locked in the app: security relevant |
| `explain.ai.review_generated_suffixes` | File name endings that mark a file as generated. The review leaves such a file out by default; it can be ticked again. | list of texts | `[".g.cs", ".designer.cs", ".pb.go", "_pb2.py"]` | not in the project file; locked in the app: security relevant |
| `explain.ai.review_max_chars` | Most characters of source text that an AI code review sends (about four characters are one token). A longer text is refused with XPL-503, never cut. Only the settings file of the user changes it, never a project. | whole number | `400000` | not in the project file; locked in the app: security relevant |
| `explain.ai.review_max_output_tokens` | Most tokens the answer of an AI code review may have. | whole number | `8192` | not in the project file; locked in the app: security relevant |
| `explain.ai.review_timeout_seconds` | Seconds without any data from the provider after which a request of an AI code review is given up. | whole number | `180` | not in the project file; locked in the app: security relevant |
| `explain.ai.timeout_seconds` | Seconds without any data from the provider after which a request is given up. Set it in the tab "AI explanation" of the settings; a value saved there counts over this one. | whole number | `60` | not in the project file; locked in the app: security relevant |
| `explain.flow.max_nodes` | Most nodes that the flow diagram of a function shows unfolded. A function with more nodes is shown with its inner branches folded, and a click unfolds one. | whole number | `60` | – |

## Export

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `export.max_references` | The HTML export is refused for a project with more references than this. About 250 bytes per reference go into the page. Raise it on your own responsibility. | whole number | `600000` | not in the project file; app: from the next scan |

## File watcher

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `watcher.debounce_ms` | File events within this window, in milliseconds, are collapsed into one re-scan. | whole number | `200` | – |
| `watcher.max_wait_ms` | A batch of file events is handed over at the latest this long after its first event, so a build that writes all the time cannot starve the re-scan. | whole number | `2000` | – |

## Interface

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `ui.approximate_languages` | Languages whose usages the screens mark as an approximation, because their level 2 agrees with the compiler in less than 99 % of the measured places. Use the ids of the language packs. | list of texts | `["python", "csharp", "kotlin"]` | not in the project file; locked in the app: security relevant |
| `ui.default_theme` | The theme that the interface uses until you choose one: hell, petrol or dunkel. | one of: `hell`, `petrol`, `dunkel` | `petrol` | not in the project file; locked in the app: security relevant |
| `ui.dir` | The folder with the built interface. A relative folder is looked up next to the program, then in the current folder. | text | `ui` | not in the project file; locked in the app: security relevant |
| `ui.launch_code_seconds` | How long a one-time launch code stays valid, in seconds. | whole number | `60` | not in the project file; locked in the app: security relevant |
| `ui.level2_poll_max_seconds` | How long the projects screen keeps asking, in seconds. After that it stops and offers the switch again. | whole number | `300` | not in the project file; locked in the app: security relevant |
| `ui.level2_poll_seconds` | How often the projects screen asks for the state of level 2 while the confirmation window is open, in seconds. | whole number | `2` | not in the project file; locked in the app: security relevant |

## Level 2

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `level2.compile_commands` | Where the compilation database of a C or C++ project lies: files below the project folder, with / as separator (out/debug/compile_commands.json), at most 8. They are searched in this order before compile_commands.json and build/compile_commands.json; the first file that exists is checked and used in the container. Read from the user file and the command line only. | list of texts | empty | not in the project file; locked in the app: security relevant |
| `level2.confirm_window_cooldown_seconds` | Pause in seconds after the confirmation window of level 2 was opened from the projects screen. During the pause no other window is opened for any project. Read from the user file and the command line only. | whole number | `30` | not in the project file; locked in the app: security relevant |
| `level2.enabled` | The master switch for level 2. Level 2 runs the build tools of a project, so it is off by default, and every project needs one confirmation by you before an indexer starts. Read from the user file and the command line only. | on or off | off | not in the project file; locked in the app: security relevant |
| `level2.indexer_memory_mb.<indexer>` | Most memory in megabytes for one indexer, by its name (rust-analyzer, scip-dotnet, scip-java, scip-python, scip-typescript). 0 means the indexer follows level2.max_memory_mb. A large TypeScript project needs far more than the other indexers. Never read from the project file. | whole number | `0` | not in the project file; app: tab Analysis, from the next scan |
| `level2.max_created_symbols` | Most symbols that one index may make level 2 create, for example the types a macro generates. An index that wants more fails as a whole with RES-303, nothing of it is stored and the scan keeps level 1. At most 10,000,000. | whole number, at most 10000000. | `100000` | not in the project file; app: from the next scan |
| `level2.max_index_bytes` | Largest index file in bytes that level 2 reads. A larger one is refused with RES-501 and the scan keeps level 1. At most 4 GiB; the file is read into the memory of the program as a whole. | whole number, at most 4294967296 | `268435456` | not in the project file; app: from the next scan |
| `level2.max_memory_mb` | Most memory in megabytes that an indexer and its child processes together may hold. More fails with RES-504 and the scan keeps level 1. An indexer with its own limit in the table below uses that one. At most 1,048,576 (1 TiB). | whole number, at most 1048576 | `4096` | not in the project file; app: from the next scan |
| `level2.max_output_bytes` | Most bytes an indexer may write in total, console output and files in its temporary folder. More fails with RES-503 and the scan keeps level 1. At most 16 GiB; not below the index size. | whole number, at most 17179869184 | `536870912` | not in the project file; app: from the next scan |
| `level2.max_parallel_runs` | Most level 2 runs at the same time over all projects, from 1 to 8. A scan that finds no free place keeps level 1 and reports the reason busy. A higher value needs more memory and cores. | whole number, between 1 and 8. | `1` | not in the project file |
| `level2.min_language_share` | Smallest share from 0 to 1 of the lines of code of the project that a language must hold for a failed level 2 import to count as an error (RES-302). With less (for example a few helper scripts next to the real code) the scan reports the hint RES-305 and keeps level 1. 0 turns the check off. | number | `0.05` | not in the project file; app: from the next scan |
| `level2.min_mapped` | Share from 0 to 1 of the uses of project symbols that the index must be able to map to symbols of the scan. A lower share fails with RES-302 and the scan keeps level 1. Lower it to find out how much an index maps; a low value accepts weak indexes. | number | `0.5` | not in the project file; app: from the next scan |
| `level2.min_project_uses` | Fewest uses of project symbols that an index must hold for level 2 to give a verdict on the language. With fewer (for example a few helper scripts next to the real code) the scan reports the hint RES-305 instead of an error and keeps level 1. 0 turns the check off. | whole number | `20` | not in the project file; app: from the next scan |
| `level2.runtime` | Where the indexers run: native starts them as programs of your computer, container runs each one in a container of Docker or Podman, without network and with a copy of the project only. A language without a container image is then not indexed. Read from the user file and the command line only. | one of: `native`, `container` | `native` | not in the project file; locked in the app: security relevant |
| `level2.timeout_seconds` | Longest time in seconds that one indexer may run. After that it is stopped together with its child processes and the scan keeps level 1 (RES-502). At most 43,200 (12 hours). | whole number, at most 43200 | `900` | not in the project file; app: from the next scan |
| `level2.ui_cooldown_seconds` | Pause in seconds after a level 2 run that the browser started has ended in any way, before the same project may start another one from the browser. The command line is not paused. At least 10. Read from the user file and the command line only. | whole number, at least 10. | `60` | not in the project file; locked in the app: security relevant |

## Local server

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `server.port` | The TCP port of the local server. The server listens on the loopback address 127.0.0.1 only. A port that is already taken stops the start. | whole number | `7421` | locked in the app: security relevant |

## MCP limits

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `mcp.context_items_long` | The same for the long budget. | whole number | `50` | – |
| `mcp.context_items_medium` | The same for the medium budget. | whole number | `10` | – |
| `mcp.context_items_short` | How many callers, dependencies, files and annotations the context of a symbol lists for the short budget. | whole number | `3` | – |
| `mcp.default_depth` | How many steps a usages walk goes when the caller names no depth. | whole number | `1` | – |
| `mcp.default_limit` | How many results an agent tool returns when the caller names no limit. | whole number | `20` | – |
| `mcp.default_similarity_percent` | From which similarity, in percent, the search for similar code lists functions when the caller names none. | whole number | `50` | – |
| `mcp.max_depth` | Most steps a usages walk may go, whatever the caller asks for. | whole number | `5` | – |
| `mcp.max_limit` | Most results an agent tool may return in one answer, whatever the caller asks for. | whole number | `100` | – |
| `mcp.max_snippet_bytes` | Largest code snippet, in bytes, that the search for similar code accepts. | whole number | `32768` | – |

## MCP log

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `mcp_log.keep_count` | The most calls that stay in the MCP log. If there are more, the oldest are deleted. A change counts at once. | whole number | `10000` | not in the project file; app: counts at once |
| `mcp_log.keep_days` | How many days the calls stay in the MCP log. Older calls are deleted. A change counts at once and is also shown under Retention in MCP setup. | whole number | `7` | not in the project file; app: counts at once |
| `mcp_log.keep_mb` | The most text in megabytes the MCP log holds (parameters, answers and names of the calls). If there is more, the oldest calls are deleted. A change counts at once. | whole number | `64` | not in the project file; app: counts at once |

## Metric thresholds

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `metrics.cyclomatic_good_max` | Cyclomatic complexity: at most this value is rated good. | whole number | `5` | – |
| `metrics.cyclomatic_medium_max` | Cyclomatic complexity: at most this value is rated medium, above it is rated high. | whole number | `10` | – |
| `metrics.instability_medium_max` | Instability of a module (0.0 to 1.0): at most this value is rated medium, above it is rated unstable. | number | `0.8` | – |
| `metrics.instability_stable_max` | Instability of a module (0.0 to 1.0): at most this value is rated stable. | number | `0.5` | – |
| `metrics.maintainability_good_min` | Maintainability index: at least this value is rated good. | whole number | `55` | – |
| `metrics.maintainability_medium_min` | Maintainability index: at least this value is rated medium, below it is rated poor. | whole number | `35` | – |

## Performance budgets

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `budgets.cold_start_ms` | Target for the time from starting the program to the first usable screen, in milliseconds. The performance screen and the benchmarks compare against it. | whole number | `300` | – |
| `budgets.conventions_check_ms` | Target for checking the conventions of a whole project of 100,000 lines, in milliseconds. | whole number | `3000` | – |
| `budgets.explorer_switch_ms` | Target for switching the symbol in the Explorer, in milliseconds. | whole number | `16` | – |
| `budgets.full_scan_100k_loc_ms` | Target for a full scan of a project of 100,000 lines, in milliseconds. | whole number | `1000` | – |
| `budgets.graph_layout_ms` | Target for laying out a dependency map, in milliseconds. | whole number | `50` | – |
| `budgets.idle_cpu_percent` | Target for the processor load of the program while it does nothing, in percent. | whole number | `0` | – |
| `budgets.incremental_rescan_ms` | Target for rescanning after a few changed files, in milliseconds. | whole number | `300` | – |
| `budgets.memory_1m_loc_mb` | Target for the memory of the program with a project of one million lines, in megabytes. | whole number | `500` | – |
| `budgets.pack_load_ms` | Target for loading the language packs on a first scan, in milliseconds. | whole number | `1500` | – |
| `budgets.patterns_find_ms` | Target for finding the design patterns in a project of 100,000 lines, in milliseconds. | whole number | `1000` | – |
| `budgets.regression_tolerance_percent` | How much slower than the stored result a benchmark may get before it counts as a regression, in percent. | whole number | `10` | – |
| `budgets.scan_compare_ms` | Target for comparing two scans with the usages of the changed symbols, in milliseconds. | whole number | `250` | – |
| `budgets.search_keystroke_ms` | Target for the time between a key in the search field and the updated result list, in milliseconds. | whole number | `10` | – |
| `budgets.statistics_overview_ms` | Target for the questions of one statistics overview on a project of 20,000 symbols, in milliseconds. | whole number | `20` | – |
| `budgets.usages_query_ms` | Target for finding the usages of a symbol, in milliseconds. | whole number | `20` | – |

## Projects

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `projects.stale_hint` | Where the newest scans of the sub projects that a page shows together (such as the bridges of a main project) are further apart than this many days, the page says that one of them is older. | whole number | `1` | not in the app: configuration file |

## Scan

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `scan.excluded_folders` | Folder names that are never scanned, at any depth. The folder .claude holds the settings of coding agents and full copies of the project, which would double every finding. | list of texts | `["bin", "obj", ".git", ".claude", "node_modules", "target", "dist"]` | not in the app: configuration file |
| `scan.header_language` | The language in which a header file with the ending .h is read. auto decides by the project: C++ if it has C++ files and no C files, otherwise C. c or cpp fixes the language for the whole project. | one of: `auto`, `c`, `cpp` | `auto` | app: from the next scan |
| `scan.max_candidates` | Level 1 gives up a place in the code whose name alone matches more than this many symbols, because it is no sure usage of any of them. Level 2 resolves such places exactly. | whole number | `100` | project file: lower only; app: from the next scan |
| `scan.max_left_out_listed` | Most files that a scan names when it had to leave them out (wrong encoding, time limit, not readable). The summary counts the others. | whole number | `20` | app: from the next scan |
| `scan.max_memory_mb` | Most memory, in megabytes, that a scan may add to what the program held when it started. A scan that needs more is stopped and leaves no snapshot. | whole number | `16384` | project file: lower only; app: from the next scan |
| `scan.max_scope_entries` | Most entries (languages and folders together) that the scope of one project may leave out. | whole number | `200` | app: from the next scan |
| `scan.max_signature_chars` | Longest signature of a symbol, in characters. A longer one, for example a large constant, is cut and ends with an ellipsis. | whole number | `400` | app: from the next scan |
| `scan.max_source_mb` | Largest total size of the files of one source, in megabytes. A larger source is refused. | whole number | `2048` | project file: lower only; app: from the next scan |
| `scan.max_tsconfig_depth` | Most configuration files (`tsconfig.json`) that a chain of `extends` may pass when the aliases of imports are read. A longer chain gives no aliases, and its imports stay plain names. At most 32. | whole number, at most 32 | `5` | app: from the next scan |
| `scan.max_workers` | Most threads that analyse files at the same time. 0 means one per core. A lower number leaves cores to the rest of the computer. | whole number | `0` | app: from the next scan |
| `scan.overview_depth` | How deep the overview of a project's scope lists folders. The project folder is depth 0. | whole number | `3` | app: from the next scan |
| `scan.overview_max_folders` | Most folders that the overview of a project's scope lists. The others are only counted. | whole number | `200` | app: from the next scan |
| `scan.parse_timeout_ms` | Time limit for parsing one file, in milliseconds. A file that takes longer is left out of the scan. | whole number | `5000` | project file: lower only; app: from the next scan |

## Scans

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `scans.recent_count` | The list "Last scans" of a project shows this many of the newest scans, never more (the kept snapshots are independent of it). A project can choose its own number in the card "Kept scans". | whole number | `5` | – |
| `scans.recent_max` | The largest number of last scans a project may be set to. A higher default raises the limit. | whole number | `50` | – |

## Similar code

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `similarity.min_tokens` | Functions shorter than this (counted in code elements) are not checked for similar code, because very short functions look alike by chance. Raise it to see fewer, more meaningful matches. | whole number | `30` | app: from the next scan |
| `similarity.ngram_size` | How many consecutive code elements make up one piece when the program looks for similar code. A higher value finds only longer matching stretches and misses short ones; a lower value finds more, including chance matches. | whole number | `5` | app: from the next scan |
| `similarity.window_size` | How closely the search for similar code samples the code. A higher value samples less often: it is faster and needs less memory, but short matches can slip through. | whole number | `4` | app: from the next scan |

## Snapshots

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `snapshots.warn_size_mb` | The tab Scan warns when the file of a project is larger than this many megabytes. Delete snapshots in the list and use Shrink file to bring it down. | whole number | `2048` | – |

## Unused code

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `unused.ignore` | Symbols without a usage that stay on purpose. Each entry names files and symbols (globs, at least one) and a mandatory reason. They are written in the project file. | list of texts | empty | not in the app: configuration file |

## Work in progress

| Key | Meaning | Possible values | Default | Set in (differences only) |
| --- | --- | --- | --- | --- |
| `work.copy_chars` | How many characters the whole text to copy has at most. | whole number | `4000` | not in the project file; locked in the app: security relevant |
| `work.copy_items` | How many objections the text to copy lists one by one at most; the rest reads "and N more". | whole number | `20` | not in the project file; locked in the app: security relevant |
| `work.copy_name_chars` | How many characters a foreign name (symbol, file, branch) has at most in the text to copy for an agent; more is cut off. | whole number | `120` | not in the project file; locked in the app: security relevant |
| `work.enabled` | Switches on the area "Work in progress": only then the menu entry shows and branches are polled. It applies to all Git projects and takes effect after the app restarts. | on or off | off | not in the project file; locked in the app: security relevant |
| `work.env_depth` | How many steps of callees count when a checked item shows "Environment changed"; 1 to 3. | whole number | `1` | not in the project file; locked in the app: security relevant |
| `work.fetch_depth` | How deep the tip of a branch is fetched (shallow fetch), at most 200. | whole number | `50` | not in the project file; locked in the app: security relevant |
| `work.fetch_max_bytes` | How many bytes the fetch of a branch tip may load at most. | whole number | `268435456` | not in the project file; locked in the app: security relevant |
| `work.fetch_seconds` | How many seconds the fetch of a branch tip may take at most. | whole number | `120` | not in the project file; locked in the app: security relevant |
| `work.folder_roots` | Folders under which a folder source may lie. Empty means no folder source. | list of texts | empty | not in the project file; locked in the app: security relevant |
| `work.keep_days_after_merge` | How many days the states of a piece of work are kept after it was merged or dropped, at least 1. | whole number | `30` | not in the project file; locked in the app: security relevant |
| `work.machine_polls_parallel` | How many polls run at the same time on this machine. | whole number | `2` | not in the project file; locked in the app: security relevant |
| `work.machine_scans_per_hour` | How many work states are scanned per hour on this machine, over all projects. | whole number | `60` | not in the project file; locked in the app: security relevant |
| `work.max_branches` | How many branches are followed per project at the same time. | whole number | `10` | not in the project file; locked in the app: security relevant |
| `work.max_ref_list_bytes` | How many bytes the list of refs of one poll may have. More fails the poll. | whole number | `1048576` | not in the project file; locked in the app: security relevant |
| `work.max_refs` | How many refs a remote may offer in one poll. More fails the poll. | whole number | `2000` | not in the project file; locked in the app: security relevant |
| `work.plan_chars` | How many characters a plan has at most when an agent hands it in through the MCP tool submit_plan; more is cut off. | whole number | `4000` | not in the project file; locked in the app: security relevant |
| `work.plan_writes_per_hour` | How many plans an agent may hand in per work and hour at most. | whole number | `6` | not in the project file; locked in the app: security relevant |
| `work.poll_seconds` | Seconds between two polls of the remote for new tips of the followed branches, at least 15. | whole number | `60` | not in the project file; locked in the app: security relevant |
| `work.scans_per_hour` | How many work states are scanned per project and hour. | whole number | `30` | not in the project file; locked in the app: security relevant |
| `work.states_kept` | How many states of one piece of work are kept, at least 1. A further one replaces the oldest. | whole number | `5` | not in the project file; locked in the app: security relevant |
| `work.task_file_bytes` | How large the task file `.codeskimr/task.md` of a branch may be at most, in bytes; a larger file is not read. | whole number | `16384` | not in the project file; locked in the app: security relevant |
