use std::sync::Mutex;

use codeskimr_domain::{BranchName, GitUrl};

use super::*;

/// One call: the main project (none for a new group), its source and the requests.
type Asked = (Option<u64>, ProjectSource, Vec<SubProjectRequest>);

/// Remembers what it was asked to create and numbers the projects from 10 on.
#[derive(Default)]
struct Told {
    asked: Mutex<Vec<Asked>>,
}

fn project(number: u64, name: &str, source: &ProjectSource) -> Project {
    Project {
        id: ProjectId::new(number),
        name: ProjectName::new(name).unwrap(),
        source: source.clone(),
        layers: Vec::new(),
    }
}

impl Told {
    fn projects(subs: &[SubProjectRequest]) -> Vec<Project> {
        (11..)
            .zip(subs)
            .map(|(number, sub)| project(number, sub.name.as_str(), &sub.source))
            .collect()
    }
}

impl ProjectGroups for Told {
    fn placement(&self, _: ProjectId) -> Result<Option<codeskimr_domain::Placement>, CodedError> {
        Ok(None)
    }

    fn sub_projects(&self, _: ProjectId) -> Result<Vec<(ProjectId, RelativePath)>, CodedError> {
        Ok(Vec::new())
    }

    fn clone_paths(&self, _: &ProjectSource) -> Result<Vec<RelativePath>, CodedError> {
        Ok(Vec::new())
    }

    fn groups(&self) -> Result<codeskimr_application::ports::GroupList, CodedError> {
        Ok(vec![(
            ProjectId::new(1),
            vec![
                (ProjectId::new(2), RelativePath::new("src/backend").unwrap()),
                (ProjectId::new(3), RelativePath::new("src/web").unwrap()),
            ],
        )])
    }

    fn add_group(
        &self,
        name: ProjectName,
        source: ProjectSource,
        subs: &[SubProjectRequest],
    ) -> Result<codeskimr_application::ports::ProjectGroup, CodedError> {
        self.asked
            .lock()
            .unwrap()
            .push((None, source.clone(), subs.to_vec()));
        Ok(codeskimr_application::ports::ProjectGroup {
            main: Project {
                name,
                ..project(10, "main", &source)
            },
            subs: Self::projects(subs),
        })
    }

    fn add_sub_projects(
        &self,
        main: ProjectId,
        subs: &[SubProjectRequest],
    ) -> Result<Vec<Project>, CodedError> {
        let source = subs[0].source.clone();
        self.asked
            .lock()
            .unwrap()
            .push((Some(main.get()), source.clone(), subs.to_vec()));
        Ok(Self::projects(subs))
    }
}

/// Takes a text starting with `http` for a Git address and every other text for a folder.
struct Typed;

impl BrowseSource for Typed {
    fn source(
        &self,
        text: &str,
        branch: Option<&str>,
        _: Option<&str>,
    ) -> Result<ProjectSource, CodedError> {
        if text.starts_with("http") {
            return Ok(git(text, branch.unwrap_or("main")));
        }
        Ok(folder(text))
    }
}

fn folder(text: &str) -> ProjectSource {
    ProjectSource::Folder(FolderPath::new(text.to_owned()).unwrap())
}

fn git(url: &str, branch: &str) -> ProjectSource {
    ProjectSource::Git {
        url: GitUrl::new(url).unwrap(),
        branch: BranchName::new(branch).unwrap(),
        credential: None,
    }
}

/// Knows one project, the main project 10 with a folder source.
struct Known;

impl MainSources for Known {
    fn source_of(&self, id: ProjectId) -> Result<ProjectSource, CodedError> {
        if id.get() == 10 {
            Ok(folder("/work/shop"))
        } else {
            Err(CodedError::new(ErrorCode::ProjectNotFound))
        }
    }
}

fn subs(names: &[(&str, &str)]) -> Vec<SubInput> {
    names
        .iter()
        .map(|(name, path)| SubInput {
            name: (*name).to_owned(),
            path: (*path).to_owned(),
        })
        .collect()
}

fn add_group(told: &Arc<Told>, source: &str) -> Result<Created, CodedError> {
    AddGroup {
        groups: told.clone(),
        source: Arc::new(Typed),
    }
    .create(&AddGroupInput {
        source: source.to_owned(),
        branch: None,
        credential: None,
        name: " shop ".to_owned(),
        subs: subs(&[("backend", "src/backend"), ("web", "src/web")]),
    })
}

#[test]
fn the_groups_name_each_main_project_with_its_sub_projects() {
    let list = ProjectsGroups {
        groups: Arc::new(Told::default()),
    };
    let out = serde_json::to_value(
        list.groups
            .groups()
            .unwrap()
            .into_iter()
            .map(|(main, subs)| GroupOut {
                main: main.get(),
                subs: subs.into_iter().map(sub_out).collect(),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_eq!(out[0]["main"], 1);
    assert_eq!(
        out[0]["subs"][1],
        serde_json::json!({ "project": 3, "path": "src/web" })
    );
}

#[test]
fn a_folder_group_gives_every_sub_project_the_main_folder_plus_its_path() {
    let told = Arc::new(Told::default());
    let created = add_group(&told, "/work/shop").unwrap();
    assert_eq!(created.main, 10);
    assert_eq!(created.subs[1].path, "src/web");
    let asked = told.asked.lock().unwrap();
    let expected = Path::new("/work/shop").join("src").join("backend");
    assert_eq!(asked[0].2[0].source, folder(&expected.to_string_lossy()));
    assert_eq!(asked[0].2[0].name.as_str(), "backend");
}

#[test]
fn a_git_group_gives_every_sub_project_the_source_of_the_main_project() {
    let told = Arc::new(Told::default());
    add_group(&told, "https://example.com/shop.git").unwrap();
    let asked = told.asked.lock().unwrap();
    assert_eq!(
        asked[0].2[0].source,
        git("https://example.com/shop.git", "main")
    );
    assert_eq!(asked[0].2[0].source, asked[0].1);
}

#[test]
fn a_sub_path_that_leaves_the_folder_is_refused_before_the_core_is_asked() {
    let told = Arc::new(Told::default());
    let command = AddGroup {
        groups: told.clone(),
        source: Arc::new(Typed),
    };
    let error = command
        .create(&AddGroupInput {
            source: "/work/shop".to_owned(),
            branch: None,
            credential: None,
            name: "shop".to_owned(),
            subs: subs(&[("evil", "../etc")]),
        })
        .unwrap_err();
    assert_eq!(
        codeskimr_codes::Coded::code(&error),
        ErrorCode::SubPathInvalid
    );
    assert!(told.asked.lock().unwrap().is_empty());
}

#[test]
fn sub_projects_are_added_below_the_source_of_the_main_project() {
    let told = Arc::new(Told::default());
    let command = AddSubProjects {
        groups: told.clone(),
        sources: Arc::new(Known),
    };
    let created = command
        .add(&AddSubsInput {
            main: 10,
            subs: subs(&[("mobile", "src/mobile")]),
        })
        .unwrap();
    assert_eq!(created.subs[0].name, "mobile");
    let asked = told.asked.lock().unwrap();
    assert_eq!(asked[0].0, Some(10));
    let error = command
        .add(&AddSubsInput {
            main: 99,
            subs: subs(&[("x", "x")]),
        })
        .unwrap_err();
    assert_eq!(
        codeskimr_codes::Coded::code(&error),
        ErrorCode::ProjectNotFound
    );
}
