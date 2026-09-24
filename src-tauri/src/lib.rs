#[cfg_attr(mobile, tauri::mobile_entry_point)]
mod topic;
mod subjects;
use crate::subjects::subject::{SubjectError};
use crate::subjects::{Subjects};
use crate::topic::{Topic};
use crate::subjects::subject::Subject;
use std::sync::{Mutex};
use petgraph::graph::{NodeIndex};
use tauri::{State, AppHandle, Emitter};
use std::io;

#[derive(Debug, thiserror::Error)]
enum Error {
      #[error(transparent)]
      Io(#[from] io::Error),
      #[error("the mutex was poisoned")]
      PoisonError(String),
      #[error("tauri error")]
      TauriError(String),
      #[error("{0}")]
      SubjectError(String)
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
impl From<tauri::Error> for Error {
    fn from(err: tauri::Error) -> Self {
        Error::TauriError(err.to_string())
    }
}
impl From<SubjectError> for Error {
    fn from(err: SubjectError) -> Self {
        Error::SubjectError(err.to_string())
    }
}

pub(crate) struct SubjectState {
    subjects: Subjects
}

impl Default for SubjectState {
    fn default() -> Self {
        Self {
            subjects: Subjects::new()
        }
    }
}

#[tauri::command]
fn create_subject(app: AppHandle, state: State<'_, Mutex<SubjectState>>) -> Result<(), Error>{
    // create a new subject with a root topic and add it to subject state
    // then emit an event to notify the frontend of the change
    let subjects = &mut state.lock().unwrap().subjects;
    let new_subject = &*subjects.new_subject();
    app.emit("subject-changed", new_subject)?;
    Ok(())
}


#[tauri::command]
fn set_difficulty(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize, id: usize, difficulty: usize) -> Result<() ,Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.set_difficulty(NodeIndex::new(id), difficulty)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn set_understanding(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize, id: usize, understanding: usize) -> Result<() ,Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.set_understanding(NodeIndex::new(id), understanding)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn set_name(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize, id: usize, name: String) -> Result<() ,Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.set_name(NodeIndex::new(id), name);
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn add_subtopic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize, id: usize, name: String) -> Result<(), Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    let topic = subject.get_topic(NodeIndex::new(id))?.clone();
    subject.add_topic(
        Topic {
            difficulty: topic.difficulty,
            understanding: topic.understanding,
            name: name.clone()
        },
        NodeIndex::new(id)
    )?;

    app.emit("subject-changed", subject.clone())?;
    Ok(())

}

#[tauri::command]
fn remove_topic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize, id: usize) -> Result<(),Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.remove_topic(NodeIndex::new(id))?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}


#[tauri::command]
fn move_topic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize, id: usize, new_parent: usize) -> Result<(),Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.move_topic(NodeIndex::new(id), NodeIndex::new(new_parent))?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn undo(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize) -> Result<(),Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.undo();
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn redo(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: usize) -> Result<(),Error>{
    let subjects = &mut state.lock().unwrap().subjects;
    let subject = subjects.get_subject(subject_id);
    subject.redo();
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(SubjectState::default()))
        .invoke_handler(tauri::generate_handler![
            create_subject,
            add_subtopic,
            remove_topic,
            move_topic,
            set_difficulty,
            set_understanding,
            set_name,
            undo,
            redo
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
