#[cfg_attr(mobile, tauri::mobile_entry_point)]
mod topic;
mod subjects;
use crate::subjects::subject::{SubjectError};
use crate::subjects::{Subjects};
use crate::topic::{Topic};
use std::sync::{Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use std::io;
use uuid::{Uuid};

#[derive(Debug, thiserror::Error)]
enum Error {
      #[error(transparent)]
      Io(#[from] io::Error),
      #[error("the mutex was poisoned")]
      PoisonError(String),
      #[error("tauri error")]
      TauriError(String),
      #[error(transparent)]
      SubjectError(#[from] SubjectError),
      #[error(transparent)]
      Uuid(#[from] uuid::Error)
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

pub(crate) struct SubjectState {
    subjects: Subjects,
}

impl SubjectState {
    fn new() -> Self {
        Self {
            subjects: Subjects::new(),
        }
    }

}

#[tauri::command]
fn create_subject(app: AppHandle, state: State<'_, Mutex<SubjectState>>) -> Result<(), Error>{
    // create a new subject with a root topic and add it to subject state
    // then emit an event to notify the frontend of the change
    let subjects = &mut state.lock()?.subjects;
    let new_subject = &*subjects.new_subject();
    app.emit("subject-changed", new_subject)?;
    Ok(())
}


#[tauri::command]
fn set_difficulty(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str, difficulty: usize) -> Result<() ,Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let subject = subjects.get_subject(subject_uuid);
    subject.set_difficulty(topic_uuid, difficulty)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn set_understanding(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str, understanding: usize) -> Result<() ,Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let subject = subjects.get_subject(subject_uuid);
    subject.set_understanding(topic_uuid, understanding)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn set_name(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str, name: String) -> Result<() ,Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let subject = subjects.get_subject(subject_uuid);
    subject.set_name(topic_uuid, name)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn add_subtopic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str, name: String) -> Result<(), Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let subject = subjects.get_subject(subject_uuid);
    let topic = subject.get_topic(topic_uuid)?.clone();
    subject.add_topic(
        Topic::new(
            topic.difficulty,
            topic.understanding,
            name.clone()
        ), 
        topic_uuid
    )?;

    app.emit("subject-changed", subject.clone())?;
    Ok(())

}

#[tauri::command]
fn remove_topic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str) -> Result<(),Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let subject = subjects.get_subject(subject_uuid);
    subject.remove_topic(topic_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}


#[tauri::command]
fn move_topic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str, new_parent_id: &str) -> Result<(),Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let new_parent_uuid= Uuid::parse_str(new_parent_id)?;
    
    let subject = subjects.get_subject(subject_uuid);
    subject.move_topic(topic_uuid, new_parent_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn undo(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str) -> Result<(),Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let subject = subjects.get_subject(subject_uuid);
    subject.undo();
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

#[tauri::command]
fn redo(app: AppHandle, state: State<'_, Mutex<SubjectState>>, subject_id: &str) -> Result<(),Error>{
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid:Uuid = Uuid::parse_str(subject_id)?;
    let subject = subjects.get_subject(subject_uuid);
    subject.redo();
    app.emit("subject-changed", subject.clone())?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(Mutex::new(SubjectState::new()));
            Ok(())
        })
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
