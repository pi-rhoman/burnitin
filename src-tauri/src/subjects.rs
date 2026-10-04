use core::error;

use crate::subjects::subject::{Subject, SubjectError, Action};
use crate::topic::{Topic};
use uuid::Uuid;

pub mod subject;


pub struct Subjects {
    subjects: Vec<Subject>,
    actions: Vec<Action>,
    undos: Vec<Action>,
}

impl Default for Subjects {
    fn default() -> Self {
        Self {
            subjects: Vec::new(),
            actions: Vec::new(),
            undos: Vec::new(),
        }
    }
}

impl Subjects {
    pub fn new() -> Subjects {
        Subjects::default()
    }

    pub fn next_id(&self) -> Uuid {
        Uuid::new_v4()
    }

    pub fn new_subject(&mut self) -> &mut Subject {
        let id = self.next_id();
        let new_subject = Subject::new(id);
        self.subjects.push(new_subject);
        self.get_subject_mut(id).unwrap()
    }

    pub fn load_subject(&mut self, subject:Subject) -> &mut Subject {
        let id = subject.get_id().clone();
        self.subjects.push(subject);
        self.get_subject_mut(id).unwrap()
    }

    pub fn get_subject_mut(&mut self, id: Uuid) -> Result<&mut Subject, SubjectsError> {
        self.subjects.iter_mut().find(|s| s.get_id() == id).ok_or(SubjectsError::NoSubjectFound(id))
    }

    
    pub fn get_subject(&self, id: Uuid) -> Result<&Subject, SubjectsError> {
        self.subjects.iter().find(|s| s.get_id() == id).ok_or(SubjectsError::NoSubjectFound(id))
    }

    pub fn get_ids(&self) -> Vec<Uuid> {
        self.subjects.iter()
            .map(|s| s.get_id())
            .collect()
    }

    pub fn undo(&mut self) -> Result<Option<Uuid>, SubjectsError> {
        // undo the last action made
        // returns the ID of the subject on which that action was taken
        // returns None if no action has been taken this session or if all actions have been undone

        let action = self.actions.pop();
        match action.clone() {
            Some(action) => self.undos.push(action),
            None => (),
        }
        match action {
            Some(Action::RemoveTopic {
                subject_id,
                topic_id: _,
                topic_dto,
                parent_id,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                let _ = subject.add_topic_dto(topic_dto, parent_id);
                Ok(Some(subject.get_id()))
            }
            Some(Action::AddSubtopic {
                subject_id,
                topic: _,
                parent_id: _,
                topic_id,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.remove_topic(topic_id)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::SetDifficulty {
                subject_id,
                topic_id,
                difficulty: _,
                original_difficulty,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.set_difficulty(topic_id, original_difficulty)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::SetUnderstanding {
                subject_id,
                topic_id,
                understanding: _,
                original_understanding,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.set_understanding(topic_id, original_understanding)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::SetName {
                subject_id,
                topic_id,
                name: _,
                original_name,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.set_name(topic_id, original_name)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::MoveTopic {
                subject_id,
                topic_id,
                parent_id: _,
                original_parent_id,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                let _ = subject.move_topic(topic_id, original_parent_id)?;
                Ok(Some(subject.get_id()))
            }
            None => Ok(None),
        }
    }

    pub fn redo(&mut self) -> Result<Option<Uuid>, SubjectsError>{
        // redo the last action that was undone on the graph
        // returns None if no action has been undone since the last action was taken
        // returns the id of the subject that action was taken on

        let action = self.undos.pop();
        let subject_option = match action {
            Some(Action::RemoveTopic {
                subject_id,
                ref topic_id,
                topic_dto: _,
                parent_id: _,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.remove_topic(*topic_id)?;
                Ok::<Option<Uuid>, SubjectsError>(Some(subject.get_id()))
            }
            Some(Action::AddSubtopic {
                subject_id,
                ref topic,
                parent_id: parent_index,
                topic_id: _,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.add_subtopic(topic.clone(), parent_index)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::SetDifficulty {
                subject_id,
                topic_id: topic_index,
                difficulty,
                original_difficulty: _,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.set_difficulty(topic_index, difficulty)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::SetUnderstanding {
                subject_id,
                topic_id,
                understanding,
                original_understanding: _,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.set_understanding(topic_id, understanding)?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::SetName {
                subject_id,
                topic_id,
                ref name,
                original_name: _,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                subject.set_name(topic_id, name.clone())?;
                Ok(Some(subject.get_id()))
            }
            Some(Action::MoveTopic {
                subject_id,
                topic_id,
                parent_id,
                original_parent_id: _,
            }) => {
                let subject = self.get_subject_mut(subject_id)?;
                let _ = subject.move_topic(topic_id, parent_id)?;
                Ok(Some(subject.get_id()))
            }
            None => Ok(None),
        }?;
        match action.clone() {
            Some(action) => self.actions.push(action),
            None => (),
        };
        Ok(subject_option)
        
    }

    fn record_action(&mut self, action: Action) {
        
        self.actions.push(action);
        self.undos.clear();
    }

    pub fn get_topic(
        &self,
        subject_id: Uuid,
        topic_id: Uuid,
    ) -> Result<&Topic, SubjectsError> {
        let subject= self.get_subject(subject_id)?;
        Ok(subject.get_topic(topic_id)?)

    }

    pub fn get_ancestors(
        &self,
        subject_id: Uuid,
        topic_id: Uuid,
    ) -> Result<Vec<Uuid>, SubjectsError> {
        let subject= self.get_subject(subject_id)?;
        Ok(subject.get_ancestors(topic_id)?.collect())
    }


    pub fn get_subject_name(
        &self,
        subject_id: Uuid
    ) -> Result<String, SubjectsError> {
        let subject = self.get_subject(subject_id)?;
        Ok(subject.get_root().name.clone())
    }

    pub fn add_subtopic(
        &mut self,
        subject_id: Uuid,
        topic: Topic,
        parent_id: Uuid,
    ) -> Result<Uuid, SubjectsError> {
        // add a subtopic topic to parent in subject by id subject_id
        // record the action taken
        let subject= self.get_subject_mut(subject_id)?;
        let (topic_id, action) = subject.add_subtopic(topic.clone(), parent_id)?; 
        self.record_action(action);
        Ok(topic_id)
    }

    pub fn remove_topic(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid
    ) -> Result<Uuid, SubjectsError>{
        let subject= self.get_subject_mut(subject_id)?;
        let action = subject.remove_topic(topic_id)?;
        self.record_action(action);
        Ok(topic_id)
    }

    pub fn set_difficulty(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid,
        difficulty: usize
    ) -> Result<(), SubjectsError>{
        let subject = self.get_subject_mut(subject_id)?;
        let Some(action) = subject.set_difficulty(topic_id, difficulty)? else {return Ok(())};
        self.record_action(action);
        Ok(())
    }

    pub fn set_understanding(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid,
        understanding: usize
    ) -> Result<(), SubjectsError> {
        let subject = self.get_subject_mut(subject_id)?;
        let Some(action )= subject.set_understanding(topic_id, understanding)? else {return Ok(())};
        self.record_action(action);
        Ok(())
    }

    pub fn set_name(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid,
        name: String
    ) -> Result<(), SubjectsError> {
        let subject = self.get_subject_mut(subject_id)?;
        let Some(action) = subject.set_name(topic_id, name)? else {return Ok(())};
        self.record_action(action);
        Ok(())
    }

    pub fn move_topic(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid,
        new_parent_id: Uuid
    ) -> Result<(), SubjectsError> {
        let subject = self.get_subject_mut(subject_id)?;
        let Some(action) = subject.move_topic(topic_id, new_parent_id)? else {return Ok(())};
        self.record_action(action);
        Ok(())
    }
}



#[derive(Debug, thiserror::Error)]
pub enum SubjectsError {
    #[error("no subject by id: {0}")]
    NoSubjectFound(Uuid),
    #[error(transparent)]
    SubjectError(#[from] SubjectError),
}