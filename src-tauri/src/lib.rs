#[cfg_attr(mobile, tauri::mobile_entry_point)]
mod subject;
use crate::subject::Subject;
use crate::subject::topic::Topic;
use serde::{Serialize};
use std::sync::Mutex;
use tauri::{State, AppHandle, Emitter};
use std::io;



#[derive(Debug, thiserror::Error)]
enum Error {
      #[error(transparent)]
      Io(#[from] io::Error),
      #[error(transparent)]
      SubjectError(#[from] subject::SubjectError),
      #[error(transparent)]
      TopicError(#[from] subject::topic::TopicError),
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
fn create_subject(app: AppHandle, difficulty: i32, understanding: i32, name: String, state: State<'_, Mutex<SubjectState>>) -> Result<(), Error>{
    let mut state = state.lock()?;
    let mut subject = Subject::new();
    let id = subject.next_id();
    subject.root = Some(Topic::new(
        id,
        difficulty,
        understanding,
        name));
    state.subject = subject.clone();
    app.emit("subject-created", &subject).unwrap();
    Ok(())
}


#[tauri::command]
fn set_difficulty(app: AppHandle, state: State<'_, Mutex<SubjectState>>, id: i32, difficulty: i32) -> Result<() ,Error>{
    let mut state = state.lock()?;
    let next_id = state.subject.next_id();
    //todo: remove this unwrap and replace with root topic is none
    let root = state.subject.root.as_mut().unwrap();
    let topic = root.get_subtopic(id).unwrap();
    topic.set_difficulty(difficulty);
    app.emit("attribute-set", &topic);
    Ok(())
}

#[tauri::command]
fn set_understanding(app: AppHandle, state: State<'_, Mutex<SubjectState>>, id: i32, understanding: i32) -> Result<(),Error>{
    let mut state = state.lock()?;
    let next_id = state.subject.next_id();
    //todo: remove this unwrap and replace with root topic is none
    let root = state.subject.root.as_mut().unwrap();
    let topic = root.get_subtopic(id).unwrap();
    topic.set_understanding(understanding);
    app.emit("attribute-set", &topic);
    Ok(())
}

#[tauri::command]
fn set_name(app: AppHandle, state: State<'_, Mutex<SubjectState>>, id: i32, name: String) -> Result<(),Error>{
    let mut state = state.lock()?;
    let next_id = state.subject.next_id();
    //todo: remove this unwrap and replace with root topic is none
    let root = state.subject.root.as_mut().unwrap();
    let topic = root.get_subtopic(id).unwrap();
    topic.set_name(name);
    app.emit("attribute-set", &topic);
    Ok(())
}
#[tauri::command]
fn add_subtopic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, id: i32, difficulty: i32, understanding: i32, name: String) -> Result<(),Error>{
    let mut state = state.lock()?;
    let next_id = state.subject.next_id();
    //todo: remove this unwrap and replace with an error saying root topic is none
    let root = state.subject.root.as_mut().unwrap();
    let topic = root.get_subtopic(id).unwrap();
    topic.add_subtopic(Topic::new(
            next_id,
            difficulty,
            understanding,
            name));
    app.emit("subject-changed", &state.subject);
    Ok(())
}

#[tauri::command]
fn save(state: State<'_, Mutex<SubjectState>>) -> Result<(), Error>{
    let state = state.lock()?;
    
    state.subject.save()?;
    Ok(())
}

#[tauri::command]
fn load(app: AppHandle, state: State<'_, Mutex<SubjectState>>) -> Result<(), Error>{
    let mut state = state.lock()?;
    
    state.subject = Subject::load()?;
    app.emit("subject-changed", &state.subject);
    Ok(())
}

#[tauri::command]
fn get_parent(state: State<'_, Mutex<SubjectState>>, id: i32) -> Result<Option<Topic>,Error>{
    let mut state = state.lock()?;
    let root = state.subject.root.as_mut().unwrap();
    let mut binding = root.clone();
    let topic = binding.get_subtopic(id).unwrap();
    let parent = Topic::get_parent(root, id);
    Ok(parent.cloned())
}

#[tauri::command]
fn remove_subtopic(app: AppHandle, state: State<'_, Mutex<SubjectState>>, id: i32) -> Result<(),Error>{
    let mut state = state.lock()?;
    let root = state.subject.root.as_mut().unwrap();
    match Topic::get_parent(root, id){
        None => state.subject.root = None,
        Some(parent) => parent.remove_subtopic(id)?
    }
    app.emit("subject-changed", &state.subject);
    Ok(())
}
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(SubjectState::default()))
        .invoke_handler(tauri::generate_handler![
            create_subject,
            save,
            load,
            add_subtopic,
            remove_subtopic,
            set_difficulty,
            set_understanding,
            set_name,
            get_parent
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
