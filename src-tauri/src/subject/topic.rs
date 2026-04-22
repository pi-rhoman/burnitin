use serde::{Serialize, Deserialize};
use std::sync::atomic::{AtomicUsize, Ordering};
use thiserror::Error;

static TOPIC_COUNTER: AtomicUsize = AtomicUsize::new(0);
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Topic {
    pub id: usize,
    difficulty: i32,
    understanding: i32,
    name: String,
    subtopics: Vec<Topic>
}
impl Topic {
    // new
    pub fn new(difficulty: i32, understanding: i32, name: String) -> Topic {
        let id = TOPIC_COUNTER.fetch_add(1, Ordering::SeqCst);
        let topic = Topic{
            id,
            difficulty,
            understanding,
            name,
            subtopics: Vec::new()
        };
        topic
    }
    
    pub fn add_subtopic(&mut self, subtopic:Topic){
        self.subtopics.push(subtopic);
        println!("{:?}", self.subtopics);
    }

    pub fn remove_subtopic(&mut self, id:usize) -> Result<(), TopicError> {
        let previous_child_count = self.subtopics.len();
        self.subtopics.retain(|x| x.id != id);
        if self.subtopics.len() == previous_child_count {
            panic!("{}", TopicError::NoTopicFound(id));
        }
        Ok(())
    }
}
#[derive(Error, Debug)]
pub enum TopicError {
    #[error("there is no topic by the id: {0}")]
    NoTopicFound(usize),
}
