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
    //
    // save
    pub fn save(&self) -> Result<(),io::Error>{
        // Save graph data to a file for later use
        
        // set the path we want to save to 
        let path = Path::new("res/graph");
        // open the file
        let mut file = match OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(path) {
                Err(why) => panic!("Error saving file {}", why),
                Ok(file) => file };
        // get json from the graph
        let graph_json = serde_json::to_string(&self).unwrap();
        // write to the file
        file.write_all(&graph_json.as_bytes())?; 
        file.flush()?;
        Ok(())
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
