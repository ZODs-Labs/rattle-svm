//! `write-cases`: writes each serialization vector of a folder that the reader reads as a case, in
//! the `AnTT` text of seam S7 (`docs/seams/cases.md`), into a new folder outside every repository,
//! since a case copies its vector's data. It prints why each vector it refused was refused, then
//! the counts.
//!
//! Usage: `write-cases <folder of vectors> <new folder>`; `verify/README.md` says more.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use vectors::{
    FolderError, PROJECT_FILE, Vector, case_module, module_name, read_folder, root_module,
};

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let report = match write_cases(&arguments) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("write-cases: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(report.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("write-cases: cannot write the counts: {error}");
            ExitCode::FAILURE
        }
    }
}

fn write_cases(arguments: &[OsString]) -> Result<String, CommandError> {
    let [fixtures, folder] = arguments else {
        return Err(CommandError::Usage);
    };
    let folder = new_folder_outside_repositories(Path::new(folder))?;
    let mut refusals = Vec::new();
    let mut vectors = Vec::new();
    for entry in read_folder(Path::new(fixtures)).map_err(CommandError::Fixtures)? {
        match entry.read {
            Ok(vector) => vectors.push(vector),
            Err(refusal) => refusals.push(format!("refused {}: {refusal}\n", entry.name)),
        }
    }
    fs::create_dir(&folder).map_err(|error| CommandError::Create(folder.clone(), error))?;
    if let Err(error) = write_project(&folder, &vectors) {
        let removing = fs::remove_dir_all(&folder).err();
        return Err(CommandError::Write {
            folder,
            error,
            removing,
        });
    }
    Ok(format!(
        "{}vectors: {}\ncases: {}\nrefused: {}\n",
        refusals.concat(),
        vectors.len() + refusals.len(),
        vectors.len(),
        refusals.len()
    ))
}

/// `folder` made absolute, if it does not exist yet and neither its parent nor any folder above
/// holds a `.git`.
fn new_folder_outside_repositories(folder: &Path) -> Result<PathBuf, CommandError> {
    let names_a_new_folder = !folder
        .components()
        .any(|part| matches!(part, Component::CurDir | Component::ParentDir));
    let (Some(name), true) = (folder.file_name(), names_a_new_folder) else {
        return Err(CommandError::NotANewFolder(folder.to_path_buf()));
    };
    let parent = match folder.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let parent = fs::canonicalize(parent)
        .map_err(|error| CommandError::Parent(folder.to_path_buf(), error))?;
    let folder = parent.join(name);
    if fs::symlink_metadata(&folder).is_ok() {
        return Err(CommandError::Exists(folder));
    }
    match parent
        .ancestors()
        .find(|above| fs::symlink_metadata(above.join(".git")).is_ok())
    {
        Some(repository) => Err(CommandError::InsideRepository {
            repository: repository.to_path_buf(),
            folder,
        }),
        None => Ok(folder),
    }
}

/// Writes the project file, the root module and each case module into `folder`, which exists.
fn write_project(folder: &Path, vectors: &[Vector]) -> io::Result<()> {
    let source = folder.join("src");
    fs::create_dir(&source)?;
    fs::write(folder.join("antt-project.json"), PROJECT_FILE)?;
    fs::write(source.join("Lib.antt"), root_module(vectors))?;
    for vector in vectors {
        let module = source.join(format!("{}.antt", module_name(vector)));
        fs::write(module, case_module(vector))?;
    }
    Ok(())
}

enum CommandError {
    Usage,
    NotANewFolder(PathBuf),
    Parent(PathBuf, io::Error),
    Exists(PathBuf),
    InsideRepository {
        folder: PathBuf,
        repository: PathBuf,
    },
    Fixtures(FolderError),
    Create(PathBuf, io::Error),
    Write {
        folder: PathBuf,
        error: io::Error,
        removing: Option<io::Error>,
    },
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(
                f,
                "usage: write-cases <folder of serialization vectors> <new folder outside every \
                 repository>"
            ),
            Self::NotANewFolder(folder) => write!(
                f,
                "{} names no new folder: give a path that ends in the folder's name, without . or ..",
                folder.display()
            ),
            Self::Parent(folder, error) => write!(
                f,
                "cannot reach the folder above {}: {error}",
                folder.display()
            ),
            Self::Exists(folder) => write!(
                f,
                "{} exists already; the cases are written only into a new folder",
                folder.display()
            ),
            Self::InsideRepository { folder, repository } => write!(
                f,
                "{} lies inside the git repository at {}; the cases copy the vectors' data, so \
                 they are written only outside every repository",
                folder.display(),
                repository.display()
            ),
            Self::Fixtures(error) => write!(f, "{error}"),
            Self::Create(folder, error) => write!(f, "cannot make {}: {error}", folder.display()),
            Self::Write {
                folder,
                error,
                removing: None,
            } => write!(
                f,
                "cannot write the cases into {}: {error}; it was removed",
                folder.display()
            ),
            Self::Write {
                folder,
                error,
                removing: Some(removing),
            } => write!(
                f,
                "cannot write the cases into {}: {error}; removing it failed too: {removing}",
                folder.display()
            ),
        }
    }
}
