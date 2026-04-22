#[cfg_attr(mobile, tauri::mobile_entry_point)]
mod subject;
use crate::subject::Subject;
use crate::subject::topic::Topic;
use serde::{Serialize, Deserialize};
use std::sync::Mutex;
use tauri::State;
use std::io;

#[derive(Debug, thiserror::Error)]
enum Error {
      #[error(transparent)]
      Io(#[from] io::Error),
      #[error(transparent)]
      SubjectError(#[from] subject::SubjectError),
      #[error("the mutex was poisoned")]
      PoisonError(String),
}

// we must manually implement serde::Serialize
impl serde::Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::ser::Serializer,
        {
            serializer.serialize_str(self.to_string().as_ref())
        }
}

impl<T> From<std::sync::PoisonError<T>> for Error {
    fn from(err: std::sync::PoisonError<T>) -> Self {
        Error::PoisonError(err.to_string())
    }
}
#[derive(Serialize)]
pub(crate) struct SubjectState {
    subject: Subject
}

impl Default for SubjectState {
    fn default() -> Self {

        Self {
            subject: Subject::default()
        }
    }
}

#[tauri::command]
fn create_subject(difficulty: i32, understanding: i32, name: String, state: State<'_, Mutex<SubjectState>>) -> Result<Subject, Error>{
    let mut state = state.lock()?;
    let mut subject = Subject::new();
    subject.root = Some(Topic::new(
        difficulty,
        understanding,
        name));
    state.subject = subject.clone();
    Ok(subject)
}


pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(SubjectState::default()))
        .invoke_handler(tauri::generate_handler![
            create_subject
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
