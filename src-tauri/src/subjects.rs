use crate::subjects::subject::Subject;
use uuid::Uuid;
pub mod subject;
pub struct Subjects {
    subjects: Vec<Subject>,
}

impl Default for Subjects {
    fn default() -> Self {
        Self {
            subjects: Vec::new(),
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
        self.get_subject_mut(id)
    }

    pub fn load_subject(&mut self, subject:Subject) -> &mut Subject {
        let id = subject.get_id().clone();
        self.subjects.push(subject);
        self.get_subject_mut(id)
    }

    pub fn get_subject_mut(&mut self, id: Uuid) -> &mut Subject {
        self.subjects.iter_mut().find(|s| s.get_id() == id).unwrap()
    }

    
    pub fn get_subject(&self, id: Uuid) -> &Subject {
        self.subjects.iter().find(|s| s.get_id() == id).unwrap()
    }

    pub fn get_ids(&self) -> Vec<Uuid> {
        self.subjects.iter()
            .map(|s| s.get_id())
            .collect()
    }
}
