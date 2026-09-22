
use std::thread::sleep;

use petgraph::Direction::{Incoming, Outgoing};
use petgraph::stable_graph::{StableGraph, Neighbors};
use petgraph::{Directed};
use petgraph::visit::EdgeRef;
use petgraph::graph::{NodeIndex};
use tauri::plugin::BuilderError::ReservedName;
use crate::subject::SubjectError::{ActionNotPermitted, NoNodeFound};
use crate::topic;
use crate::{topic::Topic};
use serde::ser::SerializeStruct;

#[derive(Debug, Clone)]
enum Action{
    AddSubtopic{
        topic: Topic,
        parent: NodeIndex,
        topic_index: NodeIndex
    },
    RemoveTopic {
        topic: NodeIndex,
        topic_dto: TopicDTO,
        parent: NodeIndex
    },
    SetDifficulty {
        topic: NodeIndex,
        difficulty: usize,
        original_difficulty: usize
    },
    SetUnderstanding {
        topic: NodeIndex,
        understanding: usize,
        original_understanding: usize
    },
    SetName {
        topic: NodeIndex,
        name: String,
        original_name: String
    },
    MoveTopic {
        topic: NodeIndex,
        parent: NodeIndex,
        original_parent: NodeIndex
    }
} 




#[derive(Debug, Clone)]
pub struct Subject {
    topics: StableGraph<Topic, (), Directed>,
    root_index: NodeIndex,
    id: usize,
    actions: Vec<Action>,
    undos: Vec<Action>
}

pub struct Subjects {
    subjects: Vec<Subject>
}

#[derive(serde::Serialize)]
struct SubjectDTO {
    root: TopicDTO,
    id: usize
}

impl SubjectDTO {
    fn from(subject: Subject) -> SubjectDTO{
        // get the root node
        let topics = subject.topics;
        SubjectDTO {
            root: TopicDTO::from(subject.root_index, &topics),
            id: subject.id
        }

    }
}

#[derive(serde::Serialize, Debug, Clone)]
struct TopicDTO {
    id: usize,
    difficulty: usize,
    understanding: usize,
    name: String,
    subtopics: Vec<TopicDTO>
}

impl TopicDTO {
    fn from(topic_index: NodeIndex, topics: &StableGraph<Topic, ()>) -> TopicDTO{
            let topic = topics.node_weight(topic_index).unwrap();
            let mut topic_dto = TopicDTO {
                difficulty: topic.difficulty,
                understanding: topic.understanding,
                name: topic.name.clone(),
                subtopics: Vec::new(),
                id: topic_index.index()
            };
            for child_index in topics.neighbors_directed(topic_index, petgraph::Direction::Outgoing) {
                topic_dto.subtopics.push(TopicDTO::from(child_index, topics));
            }
            topic_dto
    }
}

impl serde::Serialize for Subject{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::ser::Serializer,
        {

            let subject_dto = SubjectDTO::from(self.clone());
            let mut s = serializer.serialize_struct("subjectdto", 2)?;
            s.serialize_field("root", &subject_dto.root)?;
            s.serialize_field("id", &subject_dto.id)?;
            s.end()

        }
}


impl Subject {

    fn new(id: usize) -> Subject{
        let mut new_graph = StableGraph::new();
        let root = Topic::new();
        let root_index = new_graph.add_node(root);
        Subject {
            topics: new_graph,
            id: id,
            root_index: root_index,
            actions: Vec::new(),
            undos: Vec::new()
        }
    }

    pub fn undo(&mut self){
        let action = self.actions.pop();
        match action.clone() {
            Some(action) => self.undos.push(action),
            None => ()
        }
        match action {
            Some(Action::RemoveTopic { topic:_, topic_dto, parent }) => {let _ = self._add_topic_dto(topic_dto, parent);},
            Some(Action::AddSubtopic { topic:_, parent:_, topic_index }) => {let _ = self._remove_topic(topic_index);},
            Some(Action::SetDifficulty { topic, difficulty:_, original_difficulty }) => {let _ = self._set_difficulty(topic, original_difficulty);},
            Some(Action::SetUnderstanding { topic, understanding:_, original_understanding}) => {let _ = self._set_understanding(topic, original_understanding);},
            Some(Action::SetName { topic, name:_, original_name }) => {let _ = self._set_name(topic, original_name);},
            Some(Action::MoveTopic { topic, parent:_, original_parent }) => {let _ = self._move_topic(topic, original_parent, false);}
            None => ()
        };
        println!("actions {:#?}", self.actions);
        println!("undos {:#?}", self.undos);
    }

    pub fn redo(&mut self) {
        let action = self.undos.pop();
        match action {
            Some(Action::RemoveTopic { ref topic, topic_dto:_, parent:_  }) => {self._remove_topic(*topic).unwrap();},
            Some(Action::AddSubtopic { ref topic, parent, topic_index:_ }) => {let _ = self._add_topic(topic.clone(), parent, false);},
            Some(Action::SetDifficulty { topic, difficulty, original_difficulty:_ }) => {let _ = self._set_difficulty(topic, difficulty);},
            Some(Action::SetUnderstanding{ topic, understanding, original_understanding:_}) => {let _ = self._set_understanding(topic, understanding);},
            Some(Action::SetName { topic, ref name, original_name:_ }) => {let _ = self._set_name(topic, name.clone());},
            Some(Action::MoveTopic { topic, parent, original_parent:_}) => {let _ = self._move_topic(topic, parent, false);}
            None => ()
        };
        match action.clone() {
            Some(action) => self.actions.push(action),
            None => ()
        }
        println!("actions {:#?}", self.actions);
        println!("undos {:#?}", self.undos);
    }

    fn record_action(&mut self, action: Action){
        self.actions.push(action);
        println!("cleared undos {:#?}", self.undos);
        self.undos.clear();
        println!("actions {:#?}", self.actions);
        println!("undos {:#?}", self.undos);
    }

    pub fn get_topic(&mut self, topic_index: NodeIndex) -> Result<&mut Topic, SubjectError> {
        self.topics.node_weight_mut(topic_index).ok_or(SubjectError::NoNodeFound(topic_index.index()))
    }

    fn get_parent(&self, topic: NodeIndex) -> Option<NodeIndex> {
        self.topics.neighbors_directed(topic, Incoming).next()
    }

    fn get_children(&self, topic: NodeIndex) -> Neighbors<'_, ()>{
        self.topics.neighbors_directed(topic, Outgoing)
    }

    fn get_descendants(&self, topic: NodeIndex) -> Box< dyn Iterator<Item=NodeIndex> + '_>{
        Box::new(self.get_children(topic)
            .flat_map(move |c| std::iter::once(c).chain(self.get_descendants(c))))
    }

    pub fn add_topic(&mut self, topic: Topic, parent: NodeIndex) -> Result<(), SubjectError>{
        self._add_topic(topic, parent, true)
    }

    fn _add_topic(&mut self, topic: Topic, parent: NodeIndex, record: bool) -> Result<(), SubjectError>{
        if self.topics.contains_node(parent) == false {
            return Err(SubjectError::NoNodeFound(parent.index()))
        }
        let subtopic_index = self.topics.add_node(topic.clone());
        if record {
            self.record_action(Action::AddSubtopic { topic, parent, topic_index: subtopic_index });
        }
        self.topics.add_edge(parent, subtopic_index, ());
        self.update_attributes(parent);
        Ok(())
    }

    fn _add_topic_dto(&mut self, topic_dto: TopicDTO, parent: NodeIndex) {
        let topic = Topic { 
                difficulty: topic_dto.difficulty, 
                understanding: topic_dto.understanding, 
                name: topic_dto.name.clone() 
            };
        let subtopic_index = self.topics.add_node(topic);
        self.topics.add_edge(parent, subtopic_index, ());
        self.update_attributes(parent);
        for child in topic_dto.subtopics.clone() {
            self._add_topic_dto(child, subtopic_index);
        }
    } 

    
    pub fn remove_topic(&mut self, topic: NodeIndex) -> Result<(), SubjectError>{
        if topic == self.root_index {
            return Err(ActionNotPermitted("remove root node".to_string()));
        }
        self.record_action(Action::RemoveTopic { topic, topic_dto: TopicDTO::from(topic, &self.topics), parent: self.get_parent(topic).unwrap() });
        self._remove_topic(topic)
    }
    fn _remove_topic(&mut self, topic: NodeIndex) -> Result<(), SubjectError>{
        if topic == self.root_index {
            return Err(ActionNotPermitted("remove root node".to_string()));
        }
        let parent = self.get_parent(topic).unwrap();
        let removed_topic = self._remove_topic_rec(topic);
        self.update_attributes(parent);
        Ok(())
    }

    fn _remove_topic_rec(&mut self, topic: NodeIndex) -> Result<Topic, SubjectError>{
        // remove all the child topics
        let children: Vec<NodeIndex> = self.get_children(topic).collect();
        for child_index in children {
            self._remove_topic_rec(child_index).unwrap();
        }
        return self.topics.remove_node(topic).ok_or(NoNodeFound(topic.index()))
    }

    pub fn move_topic(&mut self, topic: NodeIndex, new_parent: NodeIndex) -> Result<(), SubjectError>{
        self._move_topic(topic, new_parent, true)
    }

    fn _move_topic(&mut self, topic: NodeIndex, new_parent: NodeIndex, record: bool) -> Result<(), SubjectError>{
        // check if parent is subtopic of node
        if topic == new_parent {
            return Err(ActionNotPermitted("move topic to itself".to_string()))
        } else if self.get_descendants(topic).find(|x| *x == new_parent).is_some(){
            return Err(ActionNotPermitted("move topic to it's descendant".to_string()))
        }
        // we can safely unwrap here because we've already checked new_parent is not a descendant of topic
        let parent = self.get_parent(topic).unwrap();
        if record {
            self.record_action(Action::MoveTopic { topic, parent: new_parent, original_parent: parent });
        }
        let parent_edge = self.topics.edges_connecting(parent, topic).next().unwrap();
        self.topics.remove_edge(parent_edge.id());
        self.topics.add_edge(new_parent, topic, ());
        Ok(())
    }

    fn update_attributes(&mut self, topic_index: NodeIndex) {
        let children = self.get_children(topic_index);
        let count_children = children.clone().collect::<Vec<NodeIndex>>().len();
        // set difficulty to average of childrens difficulty
        let sum_difficulties = children
            .clone()
            .map(|c| self.topics.node_weight(c).unwrap().difficulty)
            .sum::<usize>();
        if count_children != 0 {
            let mut avg_difficulty = sum_difficulties / count_children;
            // set understanding based on formula with more difficult topics contibuting more to the understanding of their parent
            let sum_understandings= children
                .clone()
                .map(|c| self.topics.node_weight(c).unwrap().understanding * self.topics.node_weight(c).unwrap().difficulty)
                .sum::<usize>();
            let mut avg_understanding = 1;
            if sum_difficulties != 0 {
                avg_understanding = sum_understandings / sum_difficulties
            }

            self._set_difficulty_inner(topic_index, avg_difficulty);
            self._set_understanding_inner(topic_index, avg_understanding);
        }
    }


    pub fn set_difficulty(&mut self, topic_index: NodeIndex, difficulty: usize) -> Result<(), SubjectError> {
        let oringinal_difficulty = self.get_topic(topic_index).unwrap().difficulty;
        self.record_action(Action::SetDifficulty { topic: topic_index, difficulty, original_difficulty: oringinal_difficulty});
        self._set_difficulty(topic_index, difficulty)
    }

    fn _set_difficulty(&mut self, topic_index: NodeIndex, difficulty: usize) -> Result<(), SubjectError> {
        if self.get_children(topic_index).count() == 0 {
            self._set_difficulty_inner(topic_index, difficulty);
            return Ok(())
        } else {
            return Err(SubjectError::ActionNotPermitted("set difficulty of an inner node".to_string()))
        }

    }

    pub fn _set_difficulty_inner(&mut self, topic_index: NodeIndex, difficulty: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.difficulty = difficulty;
        let parent = self.get_parent(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }

    pub fn set_understanding(&mut self, topic_index: NodeIndex, understanding: usize) -> Result<(), SubjectError> {
        let oringinal_understanding= self.get_topic(topic_index).unwrap().understanding;
        self.record_action(Action::SetUnderstanding { topic: topic_index, understanding, original_understanding: oringinal_understanding});
        self._set_understanding(topic_index, understanding)
    }

    fn _set_understanding(&mut self, topic_index: NodeIndex, understanding: usize) -> Result<(), SubjectError> {
        if self.get_children(topic_index).count() == 0 {
            self._set_understanding_inner(topic_index, understanding);
            Ok(())
        } else {
            return Err(SubjectError::ActionNotPermitted("set understanding of an inner node".to_string()))
        }

    }
    pub fn _set_understanding_inner(&mut self, topic_index: NodeIndex, understanding: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.understanding= understanding;
        let parent = self.get_parent(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }
    pub fn set_name(&mut self, topic_index: NodeIndex, name: String) {
        let oringinal_name= self.get_topic(topic_index).unwrap().name.clone();
        self.record_action(Action::SetName{ topic: topic_index, name:name.clone(), original_name: oringinal_name});
        self._set_name(topic_index, name)
    } 

    fn _set_name(&mut self, topic_index: NodeIndex, name: String) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.name = name 
    }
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
            .map(|s| s.id)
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
        self.subjects.iter_mut().find(|s| s.id == id).unwrap()
    }
}


#[derive(Debug, thiserror::Error)]
pub enum SubjectError {
    #[error("action not permitted: {0}")]
    ActionNotPermitted(String),
    #[error("no node by id: {0}")]
    NoNodeFound(usize)
}

