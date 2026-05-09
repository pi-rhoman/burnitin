use serde::{Serialize, Deserialize};
use thiserror::Error;
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Topic {
    pub id: i32,
    pub difficulty: i32,
    pub understanding: i32,
    pub name: String,
    pub subtopics: Vec<Topic>
}
impl Topic {
    // new
    pub fn new(id: i32, difficulty: i32, understanding: i32, name: String) -> Topic {
        let topic = Topic{
            id,
            difficulty,
            understanding,
            name,
            subtopics: Vec::new()
        };
        topic
    }
    
    pub fn set_difficulty(&mut self, difficulty: i32) {
        self.difficulty = difficulty;
    }
    pub fn set_understanding(&mut self, understanding: i32) {
        self.understanding= understanding;
    }
    pub fn set_name(&mut self, name: String) {
        self.name= name;
    }
    pub fn add_subtopic(&mut self, subtopic:Topic){
        self.subtopics.push(subtopic);
    }

    pub fn remove_subtopic(&mut self, id:i32) -> Result<(), TopicError> {
        let previous_child_count = self.subtopics.len();
        self.subtopics.retain(|x| x.id != id);
        if self.subtopics.len() == previous_child_count {
            panic!("{}", TopicError::NoTopicFound(id));
        }
        Ok(())
    }

    pub fn get_subtopic(&mut self, id: i32) -> Option<&mut Topic>{
        if self.id == id {
            return Some(self)
        } else {
            for subtopic in &mut self.subtopics {
                match subtopic.get_subtopic(id){
                    Some(subtopic) => return Some(subtopic),
                    None => continue
                };
            }
            None
        }
    }    
    pub fn get_parent(root:&mut Topic, id:i32) -> Option<&mut Topic>{
        if id == 0 {
            return None
        } else if root.subtopics.clone().into_iter().find(|t| t.id == id).is_some(){
            return Some(root)
        } else{
            for subtopic in &mut root.subtopics {
                match Topic::get_parent(subtopic, id){
                    Some(root) => return Some(root),
                    None => continue
                };
            }
            None
        }
    }    
}
#[derive(Error, Debug)]
pub enum TopicError {
    #[error("there is no topic by the id: {0}")]
    NoTopicFound(i32),
}
