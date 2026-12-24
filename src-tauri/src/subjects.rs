use crate::subjects::subject::SubjectError::ActionNotPermitted;
use crate::subjects::subject::{Subject, SubjectError, SubjectActionKind, SubjectAction};
use crate::topic::{Topic};
use uuid::Uuid;

pub mod subject;


pub struct Subjects {
    subjects: Vec<Subject>,
    actions: Vec<SubjectsAction>,
    undos: Vec<SubjectsAction>,
}

#[derive(Debug, Clone)]
pub enum SubjectsAction {
    SubjectAction(SubjectAction),
    DeleteSubject(Uuid),
    CreateSubject(Uuid),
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

    pub fn create_subject(&mut self) -> &mut Subject {
        let id = self.next_id();
        let new_subject = Subject::new(id);
        self.subjects.push(new_subject.clone());
        self.record_action(SubjectsAction::CreateSubject(id));
        let _set_name = self.set_name(id, new_subject.get_root().id, new_subject.get_root().name.clone());
        self.get_subject_mut(id).unwrap()
    }

    pub fn load_subject(&mut self, subject:Subject) -> &mut Subject {
        let id = subject.get_id().clone();
        self.subjects.push(subject);
        self.get_subject_mut(id).unwrap()
    }

    pub fn delete_subject(&mut self, subject_id: Uuid) -> Result<(), SubjectsError>{
        self._delete_subject(subject_id)?;
        self.record_action(SubjectsAction::DeleteSubject(subject_id));
        Ok(())
    }

    fn _delete_subject(&mut self, subject_id: Uuid)-> Result<(), SubjectsError>{
        let subject = self.get_subject_mut(subject_id)?;
        subject.delete();
        Ok(())
    }


    pub fn undelete_subject(&mut self, subject_id: Uuid) -> Result<(), SubjectsError>{
        let subject = self.get_subject_mut(subject_id)?;
        subject.undelete();
        Ok(())
    }

    pub fn get_subject_mut(&mut self, id: Uuid) -> Result<&mut Subject, SubjectsError> {
        self.subjects.iter_mut().find(|s| s.get_id() == id).ok_or(SubjectsError::NoSubjectFound(id))
    }

    
    pub fn get_subject(&self, id: Uuid) -> Result<&Subject, SubjectsError> {
        self.subjects.iter().find(|s| s.get_id() == id).ok_or(SubjectsError::NoSubjectFound(id))
    }

    pub fn get_ids(&self) -> Vec<Uuid> {
        self.subjects.iter()
            .filter(|s| !s.is_deleted())
            .map(|s| s.get_id())
            .collect()
    }

    pub fn undo(&mut self) -> Result<Option<SubjectsAction>, SubjectsError> {
        // undo the last action made
        // returns the action that was taken
        // returns None if no action has been taken this session or if all actions have been undone

        let action = self.actions.pop();
        match action.clone() {
            Some(action) => self.undos.push(action),
            None => (),
        }
        match action.clone() {
            None => {},
            Some(SubjectsAction::CreateSubject(subject_id)) => {
                self._delete_subject(subject_id)?;
            },
            Some(SubjectsAction::DeleteSubject(subject_id)) => {
                self.undelete_subject(subject_id)?;
            }
            Some(SubjectsAction::SubjectAction(subject_action)) => {
                let subject_id = subject_action.subject_id;
                match subject_action.kind.clone() {
                    SubjectActionKind::RemoveTopic {
                        topic_id: _,
                        topic_dto,
                        parent_id,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        let _ = subject.add_topic_dto(topic_dto, parent_id);
                    },
                    SubjectActionKind::AddSubtopic {
                        topic: _,
                        parent_id: _,
                        topic_id,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.remove_topic(topic_id)?;
                    }
                    SubjectActionKind::SetDifficulty {
                        topic_id,
                        difficulty: _,
                        original_difficulty,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.set_difficulty(topic_id, original_difficulty)?;
                    }
                    SubjectActionKind::SetUnderstanding {
                        topic_id,
                        understanding: _,
                        original_understanding,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.set_understanding(topic_id, original_understanding)?;
                    }
                    SubjectActionKind::SetName {
                        topic_id,
                        name: _,
                        original_name,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.set_name(topic_id, original_name)?;
                    }
                    SubjectActionKind::MoveTopic {
                        topic_id,
                        parent_id: _,
                        original_parent_id,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        let _ = subject.move_topic(topic_id, original_parent_id)?;
                    }
                    SubjectActionKind::AddParentTopic { 
                        child_id, 
                        topic:_, 
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        let parent_topic = subject.get_parent_topic_mut(child_id)?.cloned().expect("no parent was added");
                        let grandparent_topic = subject.get_parent_topic_mut(parent_topic.id)?;
                        match grandparent_topic {
                            Some(grandparent_topic) => {
                                let grandparent_topic_id = grandparent_topic.id;
                                subject.move_topic(child_id, grandparent_topic_id)?;
                            subject.remove_topic(parent_topic.id)?;
                            },
                            None => {
                                subject.remove_root()?;
                            }
                        } 
                    }

                }
            },
        };

        Ok(action)
    }

    pub fn redo(&mut self) -> Result<Option<SubjectsAction>, SubjectsError>{
        // redo the last action that was undone on the graph
        // returns None if no action has been undone since the last action was taken
        // returns the id of the subject that action was taken on

        let action = self.undos.pop();
        match action.clone() {
            None => {},
            Some(SubjectsAction::CreateSubject(subject_id)) => {
                self.undelete_subject(subject_id)?;
            }
            Some(SubjectsAction::DeleteSubject(subject_id)) => {
                self.delete_subject(subject_id)?;
            }
            Some(SubjectsAction::SubjectAction(subject_action)) => {
                let subject_id = subject_action.subject_id;
                match subject_action.kind {
                    SubjectActionKind::RemoveTopic {
                        ref topic_id,
                        topic_dto: _,
                        parent_id: _,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.remove_topic(*topic_id)?;
                    }
                    SubjectActionKind::AddSubtopic {
                        ref topic,
                        parent_id: parent_index,
                        topic_id: _,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.add_subtopic(topic.clone(), parent_index)?;
                    }
                    SubjectActionKind::SetDifficulty {
                        topic_id: topic_index,
                        difficulty,
                        original_difficulty: _,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.set_difficulty(topic_index, difficulty)?;
                    }
                    SubjectActionKind::SetUnderstanding {
                        topic_id,
                        understanding,
                        original_understanding: _,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.set_understanding(topic_id, understanding)?;
                    }
                    SubjectActionKind::SetName {
                        topic_id,
                        ref name,
                        original_name: _,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        subject.set_name(topic_id, name.clone())?;
                    }
                    SubjectActionKind::MoveTopic {
                        topic_id,
                        parent_id,
                        original_parent_id: _,
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        let _ = subject.move_topic(topic_id, parent_id)?;
                    }
                    SubjectActionKind::AddParentTopic { 
                        child_id, 
                        topic 
                    } => {
                        let subject = self.get_subject_mut(subject_id)?;
                        let _ = subject.add_parent_topic(topic, child_id)?;
                    }
                    
                }

            }
        };
        match action.clone() {
            Some(action) => self.actions.push(action),
            None => (),
        };
        Ok(action)
        
    }

    fn record_action(&mut self, action: SubjectsAction) {
        self.actions.push(action);
        self.undos.clear();

    }

    fn record_subject_action(&mut self, subject_id: Uuid, kind: SubjectActionKind) {
        let action = SubjectAction {
            subject_id,
            kind
        };
        self.record_action(SubjectsAction::SubjectAction(action));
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
        self.record_subject_action(subject_id, action);
        Ok(topic_id)
    }

    pub fn add_parent_topic(
        &mut self,
        subject_id: Uuid,
        topic: Topic,
        child_id: Uuid
    ) -> Result<Uuid, SubjectsError> {
        let subject= self.get_subject_mut(subject_id)?;
        let (topic_id, action) = subject.add_parent_topic(topic.clone(), child_id)?;
        if topic_id == subject.get_root().id {
            let _ = self.set_name(subject_id, topic_id, topic.name);
        }
        self.record_subject_action(subject_id, action);
        Ok(topic_id)
    }

    pub fn remove_topic(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid
    ) -> Result<Uuid, SubjectsError>{
        let subject= self.get_subject_mut(subject_id)?;
        let action = subject.remove_topic(topic_id)?;
        self.record_subject_action(subject_id, action);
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
        self.record_subject_action(subject_id, action);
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
        self.record_subject_action(subject_id, action);
        Ok(())
    }

    pub fn set_name(
        &mut self,
        subject_id: Uuid,
        topic_id: Uuid,
        name: String
    ) -> Result<(), SubjectsError> {

        let mut dissallowed_names = self.get_ids().iter().map(|subject_id| self.get_subject_name(*subject_id).unwrap()).collect::<Vec<String>>();
        let subject = self.get_subject_mut(subject_id)?;

        let mut new_name = name.clone();
        if topic_id == subject.get_root().id {
            if let Some(index) = dissallowed_names.iter().position(|name| *name == subject.get_root().name){
                dissallowed_names.swap_remove(index);
            }
            let mut count: i32 = 1;
            while dissallowed_names.contains(&new_name) {
                new_name = name.clone() + " " + &count.to_string()[..];
                count += 1;
            }
        }

        let topic = match subject.get_topic(topic_id) {
            Err(err) => return Err(SubjectsError::SubjectError(err)),
            Ok(topic) => topic
        };
        
        if topic.name == new_name {
            return Err(SubjectsError::SubjectError(ActionNotPermitted("The topic is already named that".to_string())))
        }

        let Some(action) = subject.set_name(topic_id, new_name)? else {return Ok(())};
        self.record_subject_action(subject_id, action);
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
        self.record_subject_action(subject_id, action);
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
