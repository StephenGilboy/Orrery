//! What the words behind the clone and the folder for data ask for.

use std::ffi::OsString;

/// A Function whose inside is to be printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The path of its File.
    pub path: String,
    /// Its name, with what it is in: `BoundMotifs::check_call`.
    pub name: String,
    /// Which Commit's Pull request, as `Service::find_commit` takes it.
    pub commit: Option<String>,
}

/// Nothing if there are no words: then it is the check that is wanted.
pub fn asked(words: &[OsString]) -> Result<Option<Asked>, String> {
    let words = words.iter().map(|word| word.to_str());
    let words = words.collect::<Option<Vec<&str>>>();
    let words = words.ok_or("a word of the command isn't UTF-8")?;
    let (path, name, commit) = match *words {
        [] => return Ok(None),
        ["--inside", path, name] => (path, name, None),
        ["--inside", path, name, commit] => (path, name, Some(commit)),
        _ => return Err("give --inside PATH FUNCTION [COMMIT], or nothing".to_owned()),
    };
    Ok(Some(Asked {
        path: path.to_owned(),
        name: name.to_owned(),
        commit: commit.map(str::to_owned),
    }))
}
