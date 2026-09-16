pub mod topic;
use serde::{Serialize, Deserialize};
use thiserror::Error;
use crate::subject::topic::Topic;
use std::io::{Write, Read};
use std::io;
use std::path::Path;
use std::fs::OpenOptions;
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Subject {
    pub root: Option<Topic>,
    mutations: Vec<Topic>, 
    next_id: i32,
}

impl Default for Subject {
    fn default() -> Self {

        Self {
            root:None,
            mutations:[].to_vec(),
            next_id:0
        }
    }
}

impl Subject {
    pub fn new() -> Subject{
        Subject::default()
    }
    // load
    pub fn load() -> Result<Subject, io::Error>{
        let path = Path::new("res/graph");
        let mut file = match OpenOptions::new()
            .read(true)
            .open(path) {
                Err(why) => panic!("Error loading file {}", why),
                Ok(file) => file };
        let mut s = String::new();

        file.read_to_string(&mut s)?;

        let subject: Subject = serde_json::from_str(&s).unwrap();

        Ok(subject)
    }


    pub fn next_id(&mut self) -> i32 {
        let this_id = self.next_id;
        self.next_id += 1;
        this_id
    }

}

#[derive(Error, Debug)]
pub enum SubjectError {
    #[error("there is no topic by the name: {0}")]
    NoTopicFound(String),
    #[error("The topic {0} already exists in the graph")]
    DuplicateTopic(String),
}
