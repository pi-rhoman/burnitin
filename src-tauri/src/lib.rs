mod subjects;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
mod topic;
use crate::subjects::subject::{Subject, SubjectError};
use crate::subjects::{Subjects, SubjectsAction, SubjectsError};
use crate::topic::Topic;
use serde_json::json;
use std::io;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_store::StoreExt;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the mutex was poisoned")]
    PoisonError(String),
    #[error("tauri error")]
    TauriError(String),
    #[error(transparent)]
    SubjectsError(#[from] SubjectsError),
    #[error(transparent)]
    SubjectError(#[from] SubjectError),
    #[error(transparent)]
    Uuid(#[from] uuid::Error),
    #[error(transparent)]
    Store(#[from] tauri_plugin_store::Error)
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
    app: AppHandle,
}

impl SubjectState {
    fn new(app: AppHandle) -> Self {
        Self {
            subjects: Subjects::new(),
            app: app,
        }
    }

    fn save_subject_ids(&self) -> Result<(), tauri_plugin_store::Error> {
        let store = self.app.store("subjects.json")?;
        store.set("subjects", json!(self.subjects.get_ids()));
        store.close_resource();
        Ok(())
    }

    fn load_subjects(&mut self) -> Result<(), Error>{
        let store = self.app.store("subjects.json")?;
        if let Some(subject_ids) = store.get("subjects"){ // if we have a subjects field in subjects.json
            if let Some(subject_ids) = subject_ids.as_array(){ // if the type of that field is an array
                for subject_id in subject_ids{
                    let subject_uuid = Uuid::parse_str(subject_id.as_str().unwrap())?;
                    self.load_subject(subject_uuid)?;
                }

            }
        }
        
        store.close_resource();
        Ok(())
    }

    fn save_subject(&self, subject_id: Uuid) -> Result<(), Error>{
        let binding = subject_id.to_string();
        let urn = binding.as_str();
        let store = self.app.store("subjects.json")?;
        store.set("subject_".to_owned() + urn, json!(self.subjects.get_subject(subject_id)?));
        store.close_resource();
        Ok(())
    }

    fn load_subject(&mut self, subject_id: Uuid) -> Result<(), tauri_plugin_store::Error>{
        let store = self.app.store("subjects.json")?;
        let subject_value = store.get(format!("subject_{}", subject_id)).unwrap();
        let subject: Subject = serde_json::from_value(subject_value)?;
        self.subjects.load_subject(subject);
        //println!("{:?}", subject_value);
        store.close_resource();
        Ok(())
    }

    fn delete_subject(&mut self, subject_id: Uuid) -> Result<(), Error>{
        let store = self.app.store("subjects.json")?;
        store.delete(format!("subject_{}", subject_id));
        self.subjects.delete_subject(subject_id)?;
        self.save_subject_ids()?;
        Ok(())
    }
}


#[tauri::command]
fn create_subject(app: AppHandle, state: State<'_, Mutex<SubjectState>>) -> Result<Uuid, Error> {
    // create a new subject with a root topic and add it to subject state
    // then emit an event to notify the frontend of the change
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let new_subject = &*subjects.create_subject();
    app.emit("subject-created", new_subject)?;
    let new_subject_id = new_subject.get_id().clone();
    app.emit("subject-list-changed", subjects.get_ids())?;
    state.save_subject(new_subject_id)?;
    state.save_subject_ids()?;
    Ok(new_subject_id)
}

#[tauri::command]
fn delete_subject(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    state.delete_subject(subject_uuid)?;
    app.emit("subject-list-changed", state.subjects.get_ids())?;
    Ok(())
}

#[tauri::command]
fn get_subject_ids(state: State<'_, Mutex<SubjectState>>) -> Result<Vec<Uuid>, Error> {
    // return all subject ids of non-deleted subjects
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    Ok(subjects.get_ids())
}

#[tauri::command]
fn get_subject(state: State<'_, Mutex<SubjectState>>, subject_id: &str) -> Result<Subject, Error> {

    let subjects = &mut state.lock()?.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let subject = subjects.get_subject(subject_uuid)?;
    Ok(subject.clone())
}


#[tauri::command]
fn get_topic_id(state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str) -> Result<Uuid, Error> {
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid: Uuid = Uuid::parse_str(id)?;
    Ok(subjects.get_topic(subject_uuid, topic_uuid)?.id)
}

#[tauri::command]
fn get_ancestors(state: State<'_, Mutex<SubjectState>>, subject_id: &str, id: &str) -> Result<Vec<Uuid>, Error> {
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid: Uuid = Uuid::parse_str(id)?;
    Ok(subjects.get_ancestors(subject_uuid, topic_uuid)?)
}

#[tauri::command]
fn get_subject_name(state: State<'_, Mutex<SubjectState>>, subject_id: &str) -> Result<String, Error> {
    let subjects = &mut state.lock()?.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let name = subjects.get_subject_name(subject_uuid)?;
    
    Ok(name)
}

#[tauri::command]
fn set_difficulty(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
    difficulty: usize,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    subjects.set_difficulty(
        subject_uuid,
        topic_uuid,
        difficulty
    )?;
    let subject = subjects.get_subject(subject_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())
}

#[tauri::command]
fn set_understanding(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
    understanding: usize,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    subjects.set_understanding(subject_uuid, topic_uuid, understanding)?;
    let subject = subjects.get_subject(subject_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())
}

#[tauri::command]
fn set_name(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
    name: String,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    subjects.set_name(subject_uuid, topic_uuid, name)?;
    let subject = subjects.get_subject(subject_uuid)?;
    app.emit("subject-list-changed", subjects.get_ids())?;
    app.emit("subject-changed", subject.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())
}

#[tauri::command]
fn add_subtopic(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
    name: String,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let topic = subjects.get_topic(subject_uuid, topic_uuid)?.clone();
    let subtopic_uuid = subjects.add_subtopic(
        subject_uuid,
        Topic::new(topic.difficulty, topic.understanding, name.clone()),
        topic_uuid,
    )?;
    let subject = subjects.get_subject_mut(subject_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    app.emit("topic-added", subtopic_uuid.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())
}

#[tauri::command]
fn add_parent_topic(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
    name: String,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let topic = subjects.get_topic(subject_uuid, topic_uuid)?.clone();
    let parent_topic_uuid = subjects.add_parent_topic(
        subject_uuid,
        Topic::new(topic.difficulty, topic.understanding, name.clone()),
        topic_uuid,
    )?;
    let subject = subjects.get_subject_mut(subject_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    app.emit("subject-list-changed", subjects.get_ids())?;
    app.emit("topic-added", parent_topic_uuid.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())

}

#[tauri::command]
fn remove_topic(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    subjects.remove_topic(subject_uuid, topic_uuid)?;
    let subject = subjects.get_subject(subject_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())
}

#[tauri::command]
fn move_topic(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
    subject_id: &str,
    id: &str,
    new_parent_id: &str,
) -> Result<(), Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let subject_uuid: Uuid = Uuid::parse_str(subject_id)?;
    let topic_uuid = Uuid::parse_str(id)?;
    let new_parent_uuid = Uuid::parse_str(new_parent_id)?;

    // let subject = subjects.get_subject_mut(subject_uuid)?;
    // subject.move_topic(topic_uuid, new_parent_uuid)?;
    subjects.move_topic(subject_uuid, topic_uuid, new_parent_uuid)?;
    let subject = subjects.get_subject(subject_uuid)?;
    app.emit("subject-changed", subject.clone())?;
    state.save_subject(subject_uuid)?;
    Ok(())
}

#[tauri::command]
fn undo(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
) -> Result<Option<Uuid>, Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let action = subjects.undo()?;
    let subject_id = match action {
        Some(SubjectsAction::CreateSubject(subject_id)) => {
            app.emit("subject-list-changed", subjects.get_ids())?;
            state.save_subject(subject_id)?;
            state.save_subject_ids()?;
            Some(subject_id)
        },
        Some(SubjectsAction::DeleteSubject(subject_id)) => {
            app.emit("subject-list-changed", subjects.get_ids())?;
            state.save_subject(subject_id)?;
            state.save_subject_ids()?;
            Some(subject_id)
        },
        Some(SubjectsAction::SubjectAction(subject_action)) => {
            app.emit("subject-changed", subjects.get_subject(subject_action.subject_id)?)?;
            state.save_subject(subject_action.subject_id)?;
            Some(subject_action.subject_id)
        },
        None => None
        
    };
    Ok(subject_id)
}

#[tauri::command]
fn redo(
    app: AppHandle,
    state: State<'_, Mutex<SubjectState>>,
) -> Result<Option<Uuid>, Error> {
    let state = &mut state.lock()?;
    let subjects = &mut state.subjects;
    let action = subjects.redo()?;

    let subject_id = match action {
        Some(SubjectsAction::CreateSubject(subject_id)) => {
            app.emit("subject-list-changed", subjects.get_ids())?;
            state.save_subject(subject_id)?;
            state.save_subject_ids()?;
            Some(subject_id)
        },
        Some(SubjectsAction::DeleteSubject(subject_id)) => {
            app.emit("subject-list-changed", subjects.get_ids())?;
            state.delete_subject(subject_id)?;
            state.save_subject_ids()?;
            Some(subject_id)
        },
        Some(SubjectsAction::SubjectAction(subject_action)) => {
            app.emit("subject-changed", subjects.get_subject(subject_action.subject_id)?)?;
            state.save_subject(subject_action.subject_id)?;
            Some(subject_action.subject_id)
        },
        None => None
        
    };

    Ok(subject_id)
}



pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let state = Mutex::new(SubjectState::new(app.handle().clone()));
            state.lock().expect("failed to lock state").load_subjects()?;
            app.manage(state);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_subject,
            get_subject_ids,
            get_subject,
            get_topic_id,
            add_subtopic,
            add_parent_topic,
            remove_topic,
            move_topic,
            set_difficulty,
            set_understanding,
            set_name,
            undo,
            redo,
            get_subject_name,
            get_ancestors,
            delete_subject
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
