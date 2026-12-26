//! The `[indexer]` table of a language pack: how level 2 runs the indexer of the language
//! (ADR 0033). Every command line, version and install hint is language knowledge and lives in
//! the pack, never in code.

use codeskimr_application::ports::ToolVersion;
use codeskimr_application::ports::{
    ContainerPlan, IndexerSpec, PLACEHOLDER_CONFIG, PLACEHOLDER_FILES, PLACEHOLDER_OUTPUT,
    PLACEHOLDER_PACKAGE, PLACEHOLDER_PROJECT, PLACEHOLDER_SCRIPT, PLACEHOLDER_SEPARATOR,
    ToolRequirement, ToolSpec,
};
use codeskimr_domain::{
    Ceiling, PrereleaseSpec, RequirementFormat, RequirementSpec, RollForwardSpec, SymbolKind,
};
use std::collections::BTreeMap;
use std::path::{Component, Path};

use serde::Deserialize;

use crate::consts::{
    DRIVE_MARK, IMAGE_DIGEST_HEX_CHARS, IMAGE_DIGEST_MARK, INDEXER_BAD_COMPILE_DB,
    INDEXER_BAD_HOME_DIR, INDEXER_BAD_IMAGE, INDEXER_BAD_NETWORK, INDEXER_BAD_PROGRAM,
    INDEXER_BAD_SCRATCH_FILE, INDEXER_BAD_SYMBOL_KIND, INDEXER_BAD_VERSION, INDEXER_NO_OUTPUT,
    INDEXER_UNKNOWN_PLACEHOLDER, NETWORK_OFF, NOTHING, PATH_SEPARATORS, PLACEHOLDER_CLOSE,
    PLACEHOLDER_OPEN,
};

/// The file in which a project names the version of a tool it needs, such as `global.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementManifest {
    /// The file, relative to the project root.
    pub file: String,
    /// `json`, `toml` or `text`.
    pub format: String,
    /// The keys down to the version in a `json` or `toml` file.
    #[serde(default)]
    pub path: Vec<String>,
    /// Where the same file limits how new a tool may be, and what each policy means.
    #[serde(default)]
    pub roll_forward: Option<RollForwardManifest>,
}

/// `roll_forward` of a `requirement`: the key of the policy, what counts without one, and the
/// ceiling of each policy value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RollForwardManifest {
    /// The keys down to the policy.
    pub path: Vec<String>,
    /// The ceiling if the file holds no policy: `exact`, `same_band`, `same_minor`, `same_major`
    /// or `any`.
    pub default: String,
    /// The ceiling of each policy value of the file.
    pub values: BTreeMap<String, String>,
    /// Where the same file allows or forbids prerelease tools, if it can.
    #[serde(default)]
    pub allow_prerelease: Option<PrereleaseManifest>,
}

/// `allow_prerelease` of a `roll_forward`: the key of the boolean flag and what counts without it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrereleaseManifest {
    /// The keys down to the flag.
    pub path: Vec<String>,
    /// Whether a prerelease tool is allowed if the file holds no flag.
    pub default: bool,
}

impl RollForwardManifest {
    fn spec(&self) -> Result<RollForwardSpec, String> {
        let ceiling = |text: &String| text.parse::<Ceiling>().map_err(|_| text.clone());
        Ok(RollForwardSpec {
            path: self.path.clone(),
            default: ceiling(&self.default)?,
            values: self
                .values
                .iter()
                .map(|(policy, text)| Ok((policy.clone(), ceiling(text)?)))
                .collect::<Result<_, String>>()?,
            prerelease: self.allow_prerelease.as_ref().map(|flag| PrereleaseSpec {
                path: flag.path.clone(),
                default: flag.default,
            }),
        })
    }
}

impl RequirementManifest {
    fn spec(&self) -> Result<RequirementSpec, String> {
        let format = self
            .format
            .parse::<RequirementFormat>()
            .map_err(|_| self.format.clone())?;
        if self.file.trim().is_empty() {
            return Err(self.file.clone());
        }
        Ok(RequirementSpec {
            file: self.file.clone(),
            format,
            path: self.path.clone(),
            roll_forward: self
                .roll_forward
                .as_ref()
                .map(RollForwardManifest::spec)
                .transpose()?,
        })
    }
}

/// A program the user installs, in `language.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolManifest {
    /// Executable name, without a folder.
    pub program: String,
    /// Arguments that print the version.
    pub version_args: Vec<String>,
    /// Oldest version that works, such as `0.2.0`.
    pub min_version: String,
    /// The version the pack was checked with, such as `2.120.149`; a newer or older tool that
    /// still passes `min_version` is shown as not tested.
    #[serde(default)]
    pub tested_version: Option<String>,
    /// Where the project names the version it needs (the check of the tools reads it; the runner
    /// does not).
    #[serde(default)]
    pub requirement: Option<RequirementManifest>,
    /// The name of an npm package that is installed globally in place of a program on the `PATH`
    /// (ADR 0180); `program` then only names the tool in messages.
    #[serde(default)]
    pub npm_package: String,
}

/// `[indexer]` of `language.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexerManifest {
    /// Name of the indexer for messages.
    pub name: String,
    /// How the user installs the indexer.
    pub install_hint: String,
    /// Variables set from the memory limit; `{heap_mb}` in a value is the heap share of the limit.
    #[serde(default)]
    pub memory_env: BTreeMap<String, String>,
    /// Texts of the console output of a failed run that mean the indexer ran out of memory.
    #[serde(default)]
    pub memory_markers: Vec<String>,
    /// Texts of the console output of a failed run that mean the indexer found nothing to index.
    #[serde(default)]
    pub empty_markers: Vec<String>,
    /// Files the indexer writes into the folder of the run for its own use (`tsconfig.json` with
    /// `--infer-tsconfig`); the runner removes one that was not there before the run.
    #[serde(default)]
    pub scratch_files: Vec<String>,
    /// File names the indexer needs in the project folder; `*` at the start matches any prefix.
    #[serde(default)]
    pub project_files: Vec<String>,
    /// File names whose folders are the workspaces of the indexer without being project files
    /// the scope page asks for (`tsconfig.json`): see `IndexerSpec::workspace_files`.
    #[serde(default)]
    pub workspace_files: Vec<String>,
    /// Folders of the project that the indexer or the build tool it starts writes into (`obj` and
    /// `bin` for .NET); the scan summary names them (ADR 0164).
    #[serde(default)]
    pub writes_folders: Vec<String>,
    /// The indexer program.
    pub tool: ToolManifest,
    /// What else has to be installed.
    #[serde(default)]
    pub toolchain: Vec<ToolManifest>,
    /// Arguments of the indexer; `{project}`, `{output}`, `{script}`, `{files}`, `{package}` and
    /// `{sep}` are replaced.
    pub args: Vec<String>,
    /// The name of an embedded script that the runner writes into the folder of the run; the
    /// placeholder `{script}` is its path (ADR 0180).
    #[serde(default)]
    pub script: String,
    /// Environment variables the indexer needs besides the base list.
    #[serde(default)]
    pub env_allow: Vec<String>,
    /// Folders of the real home that the indexer needs, by variable: `CARGO_HOME = ".cargo"`.
    /// The indexer itself runs with an empty home.
    #[serde(default)]
    pub home_dirs: BTreeMap<String, String>,
    /// Environment variables set to a fixed value.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// What the index says a definition is, by the name of its SCIP kind, as a symbol kind of
    /// the model (`[indexer.symbol_kinds]`, ADR 0055). Without it level 2 creates no symbols.
    #[serde(default)]
    pub symbol_kinds: BTreeMap<String, String>,
    /// The file name of the library root of a package (`lib.rs` for Rust). When the index gives
    /// one module symbol to several files of a package (the library and the build script are both
    /// `crate/`), a use that the folders do not place belongs to the file of this name (ADR 0061).
    #[serde(default)]
    pub library_root: String,
    /// Further runs of the same indexer for the code that the first run does not see because it
    /// belongs to another operating system (`[[indexer.second_run]]`, ADR 0266).
    #[serde(default)]
    pub second_run: Vec<SecondRunManifest>,
    /// How the indexer runs in a container (`[indexer.container]`, ADR 0138). Without it the
    /// language has no container run.
    #[serde(default)]
    pub container: Option<ContainerManifest>,
    /// `network = "off"`: the indexer needs no network. Empty: no statement. Only a container
    /// run switches the network off (ADR 0180); a pack with `off` names no allowed hosts.
    #[serde(default)]
    pub network: String,
}

/// `[[indexer.second_run]]` of `language.toml`: one more run of the indexer that shows the code
/// of another operating system (ADR 0266). Everything else comes from `[indexer]`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecondRunManifest {
    /// Arguments of this run, with the same placeholders as `[indexer] args`.
    pub args: Vec<String>,
    /// The embedded script that `{script}` stands for in these arguments.
    #[serde(default)]
    pub script: String,
    /// The operating systems (names as Rust gives them: `windows`, `linux`, `macos`) on which
    /// this run is left out, because the first run already shows the code of that system.
    #[serde(default)]
    pub skip_on: Vec<String>,
    /// A run with a `config` is no run for another operating system but the run for the files
    /// that no other run covered (ADR 0298): the text of the configuration it reads, in which
    /// `{files_json}` stands for the list of those files.
    #[serde(default)]
    pub config: String,
}

/// `[indexer.container]` of `language.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContainerManifest {
    /// The image, named by its digest: `name@sha256:<64 hex>`. A tag is refused.
    pub image: String,
    /// Variables set in the container.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Hosts the egress proxy lets through, port 443 only.
    #[serde(default)]
    pub allowed_hosts: Vec<String>,
    /// The name of the compilation database in the project folder of the container: the runner
    /// reads the one of the project, rewrites its paths, checks it and writes the result there.
    /// A plain file name; empty: the indexer needs none.
    #[serde(default)]
    pub compile_db: String,
}

impl ContainerManifest {
    fn plan(&self) -> Result<ContainerPlan, String> {
        let digest = self.image.split_once(IMAGE_DIGEST_MARK).map(|(_, hex)| hex);
        let pinned = digest.is_some_and(|hex| {
            hex.len() == IMAGE_DIGEST_HEX_CHARS && hex.bytes().all(|b| b.is_ascii_hexdigit())
        });
        if !pinned {
            return Err([INDEXER_BAD_IMAGE, self.image.as_str()].concat());
        }
        if self.compile_db.contains(PATH_SEPARATORS) {
            return Err([INDEXER_BAD_COMPILE_DB, self.compile_db.as_str()].concat());
        }
        Ok(ContainerPlan {
            image: self.image.clone(),
            env: pairs(&self.env),
            allowed_hosts: self.allowed_hosts.clone(),
            compile_db: self.compile_db.clone(),
        })
    }
}

impl ToolManifest {
    fn spec(&self) -> Result<ToolSpec, String> {
        if self.program.is_empty() || self.program.contains(PATH_SEPARATORS) {
            return Err([INDEXER_BAD_PROGRAM, self.program.as_str()].concat());
        }
        let min_version = ToolVersion::parse(&self.min_version)
            .ok_or_else(|| [INDEXER_BAD_VERSION, self.min_version.as_str()].concat())?;
        let tested_version = self
            .tested_version
            .as_deref()
            .map(|text| {
                ToolVersion::parse(text).ok_or_else(|| [INDEXER_BAD_VERSION, text].concat())
            })
            .transpose()?;
        Ok(ToolSpec {
            program: self.program.clone(),
            version_args: self.version_args.clone(),
            min_version,
            tested_version,
            npm_package: self.npm_package.clone(),
        })
    }
}

impl IndexerManifest {
    /// `home_dirs` as pairs; a folder must lie below the home, so no absolute path and no `..`.
    fn home_dirs(&self) -> Result<Vec<(String, String)>, String> {
        self.home_dirs
            .iter()
            .map(|(variable, folder)| {
                let path = Path::new(folder);
                let below_home = !folder.is_empty()
                    && path
                        .components()
                        .all(|part| matches!(part, Component::Normal(_)));
                if below_home {
                    Ok((variable.clone(), folder.clone()))
                } else {
                    Err([INDEXER_BAD_HOME_DIR, folder.as_str()].concat())
                }
            })
            .collect()
    }

    /// `scratch_files` as written: each entry is the name of one file in the project folder, so
    /// no empty name, no `.` or `..`, no separator and no drive or root (the runner removes the
    /// file after the run).
    fn scratch_files(&self) -> Result<Vec<String>, String> {
        self.scratch_files
            .iter()
            .map(|name| {
                let mut parts = Path::new(name).components();
                let plain = matches!(parts.next(), Some(Component::Normal(_)))
                    && parts.next().is_none()
                    && !name.contains(PATH_SEPARATORS)
                    && !name.contains(DRIVE_MARK);
                if plain {
                    Ok(name.clone())
                } else {
                    Err([INDEXER_BAD_SCRATCH_FILE, name.as_str()].concat())
                }
            })
            .collect()
    }

    /// `symbol_kinds` as pairs.
    fn symbol_kinds(&self) -> Result<Vec<(String, SymbolKind)>, String> {
        self.symbol_kinds
            .iter()
            .map(|(scip, kind)| {
                let kind = kind
                    .parse::<SymbolKind>()
                    .map_err(|_| [INDEXER_BAD_SYMBOL_KIND, kind.as_str()].concat())?;
                Ok((scip.clone(), kind))
            })
            .collect()
    }

    /// The files in which a project names the versions of the toolchain.
    ///
    /// # Errors
    /// The reason, if a file or format is empty or unknown.
    pub fn requirements(&self) -> Result<Vec<ToolRequirement>, String> {
        self.toolchain
            .iter()
            .filter_map(|tool| {
                let file = tool.requirement.as_ref()?;
                Some(file.spec().map(|file| ToolRequirement {
                    program: tool.program.clone(),
                    file,
                }))
            })
            .collect()
    }

    /// Checks that every placeholder of the arguments exists and that one names the output.
    fn check_args(&self) -> Result<(), String> {
        Self::check_args_of(&self.args)
    }

    /// Checks the arguments `args` like [`IndexerManifest::check_args`].
    fn check_args_of(args: &[String]) -> Result<(), String> {
        let mut writes_output = false;
        for arg in args {
            writes_output |= arg.contains(PLACEHOLDER_OUTPUT);
            let rest = KNOWN_PLACEHOLDERS
                .iter()
                .fold(arg.clone(), |text, known| text.replace(known, NOTHING));
            if rest.contains(PLACEHOLDER_OPEN) || rest.contains(PLACEHOLDER_CLOSE) {
                return Err([INDEXER_UNKNOWN_PLACEHOLDER, arg.as_str()].concat());
            }
        }
        if writes_output {
            Ok(())
        } else {
            Err(INDEXER_NO_OUTPUT.to_owned())
        }
    }

    /// Checks the table and turns it into what the runner needs.
    ///
    /// # Errors
    /// The reason, if a program is a path, a version cannot be read, an argument holds a
    /// placeholder that does not exist, or no argument tells the indexer where to write.
    /// `naming` is the separator of qualified names of the language, which level 2 needs to name
    /// the symbols it creates, and whether the pack names symbols after the path of their file.
    pub fn spec(&self, naming: (&str, bool)) -> Result<IndexerSpec, String> {
        let (separator, names_after_file) = naming;
        self.check_args()?;
        let network_off = self.network_off()?;
        Ok(IndexerSpec {
            name: self.name.clone(),
            indexer: self.tool.spec()?,
            toolchain: self
                .toolchain
                .iter()
                .map(ToolManifest::spec)
                .collect::<Result<_, _>>()?,
            args: self.args.clone(),
            env_allow: self.env_allow.clone(),
            home_dirs: self.home_dirs()?,
            env: pairs(&self.env),
            memory_env: pairs(&self.memory_env),
            memory_markers: self.memory_markers.clone(),
            empty_markers: self.empty_markers.clone(),
            project_files: self.project_files.clone(),
            workspace_files: self.workspace_files.clone(),
            writes_folders: self.writes_folders.clone(),
            scratch_files: self.scratch_files()?,
            install_hint: self.install_hint.clone(),
            symbol_kinds: self.symbol_kinds()?,
            script: self.script.clone(),
            config: String::new(),
            rest_run: false,
            separator: separator.to_owned(),
            library_root: self.library_root.clone(),
            names_after_file,
            container: self
                .container
                .as_ref()
                .map(ContainerManifest::plan)
                .transpose()?,
            network_off,
        })
    }

    /// The further runs of the indexer for the code of other operating systems, left out where
    /// `host` (the name of the system the program runs on) is in their `skip_on` (ADR 0266).
    ///
    /// # Errors
    /// The reason, if the table or the arguments of a run are not valid.
    pub fn second_runs(
        &self,
        naming: (&str, bool),
        host: &str,
    ) -> Result<Vec<IndexerSpec>, String> {
        let mut runs = Vec::new();
        for run in self
            .second_run
            .iter()
            .filter(|run| !run.skip_on.iter().any(|system| system == host))
        {
            Self::check_args_of(&run.args)?;
            let mut spec = self.spec(naming)?;
            spec.args.clone_from(&run.args);
            spec.script.clone_from(&run.script);
            spec.config.clone_from(&run.config);
            spec.rest_run = !run.config.is_empty();
            runs.push(spec);
        }
        Ok(runs)
    }

    /// Whether the pack switches the network off; only `off` is known, and it excludes hosts.
    fn network_off(&self) -> Result<bool, String> {
        if self.network.is_empty() {
            return Ok(false);
        }
        let hosts = self
            .container
            .as_ref()
            .is_some_and(|c| !c.allowed_hosts.is_empty());
        if self.network == NETWORK_OFF && !hosts {
            Ok(true)
        } else {
            Err([INDEXER_BAD_NETWORK, self.network.as_str()].concat())
        }
    }
}

/// The placeholders an argument may hold.
const KNOWN_PLACEHOLDERS: &[&str] = &[
    PLACEHOLDER_OUTPUT,
    PLACEHOLDER_PROJECT,
    PLACEHOLDER_SCRIPT,
    PLACEHOLDER_FILES,
    PLACEHOLDER_CONFIG,
    PLACEHOLDER_PACKAGE,
    PLACEHOLDER_SEPARATOR,
];

/// The entries of a table as pairs, in the order of the names.
fn pairs(table: &BTreeMap<String, String>) -> Vec<(String, String)> {
    table.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}
