use crate::subjects::subject::{Subject};
pub mod subject;
pub struct Subjects {
    subjects: Vec<Subject>
}


impl Default for Subjects {
    fn default() -> Self {
        Self {
            subjects: Vec::new()
        }
    }
}

impl Subjects {
    pub fn new() -> Subjects{
        Subjects::default()
    }

    pub fn next_id(&self) -> usize{
        let mut ids = self.subjects
            .iter()
            .map(|s| s.get_id())
            .clone()
            .collect::<Vec<usize>>();
        ids.sort();
        ids.clone().into_iter().enumerate()
            .position(|(index, id)| id != index)
            .map_or(ids.len(), |i| i)
    }

    pub fn new_subject(&mut self) -> &mut Subject{
        let id = self.next_id();
        let new_subject = Subject::new(id);
        self.subjects.push(new_subject);
        self.get_subject(id)
    }

    pub fn get_subject(&mut self, id: usize) -> &mut Subject{
        self.subjects.iter_mut().find(|s| s.get_id() == id).unwrap()
    }
}

