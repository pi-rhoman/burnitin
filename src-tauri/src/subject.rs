
use petgraph::Direction::{Incoming, Outgoing};
use petgraph::stable_graph::{StableGraph, Neighbors};
use petgraph::{Directed};
use petgraph::visit::EdgeRef;
use petgraph::graph::{NodeIndex};
use crate::subject::SubjectError::{ActionNotPermitted, NoNodeFound};
use crate::{topic::Topic};
use serde::ser::SerializeStruct;
use std::iter::{self, Chain};

#[derive(Debug, Clone)]
pub struct Subject {
    topics: StableGraph<Topic, (), Directed>,
    root_index: NodeIndex,
    id: usize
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

#[derive(serde::Serialize)]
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
            root_index: root_index
        }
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

    pub fn add_topic(&mut self, topic: Topic, parent: NodeIndex) {
        let subtopic_index = self.topics.add_node(topic);
        self.topics.add_edge(parent, subtopic_index, ());
        self.update_attributes(parent);
    }

    pub fn remove_topic(&mut self, topic: NodeIndex) -> Result<Topic, SubjectError>{
        if topic == self.root_index {
            return Err(ActionNotPermitted("remove root node".to_string()));
        }
        let parent = self.get_parent(topic).unwrap();
        let removed_topic = self._remove_topic(topic);
        self.update_attributes(parent);
        removed_topic
    }

    fn _remove_topic(&mut self, topic: NodeIndex) -> Result<Topic, SubjectError>{
        // remove all the child topics
        let children: Vec<NodeIndex> = self.get_children(topic).collect();
        for child_index in children {
            self._remove_topic(child_index).unwrap();
        }
        return self.topics.remove_node(topic).ok_or(NoNodeFound(topic.index()))
    }

    pub fn move_topic(&mut self, topic: NodeIndex, new_parent: NodeIndex) -> Result<(), SubjectError>{
        // check if parent is subtopic of node
        if topic == new_parent {
            return Err(ActionNotPermitted("move topic to itself".to_string()))
        } else if self.get_descendants(topic).find(|x| *x == new_parent).is_some(){
            return Err(ActionNotPermitted("move topic to it's descendant".to_string()))
        }
        // we can safely unwrap here because we've already checked new_parent is not a descendant of topic
        let parent = self.get_parent(topic).unwrap();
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
        let mut avg_difficulty = 50;
        if count_children != 0 {
            avg_difficulty = sum_difficulties / count_children;
        }
        // set understanding based on formula with more difficult topics contibuting more to the understanding of their parent
        let sum_understandings= children
            .clone()
            .map(|c| self.topics.node_weight(c).unwrap().understanding * self.topics.node_weight(c).unwrap().difficulty)
            .sum::<usize>();
        let mut avg_understanding = 1;
        if sum_difficulties != 0 {
            avg_understanding = sum_understandings / sum_difficulties
        }

        self._set_difficulty(topic_index, avg_difficulty);
        self._set_understanding(topic_index, avg_understanding);
    }

    pub fn set_difficulty(&mut self, topic_index: NodeIndex, difficulty: usize) -> Result<(), SubjectError> {
        if self.get_children(topic_index).count() == 0 {
            self._set_difficulty(topic_index, difficulty);
            Ok(())
        } else {
            return Err(SubjectError::ActionNotPermitted("set difficulty of an inner node".to_string()))
        }

    }

    pub fn _set_difficulty(&mut self, topic_index: NodeIndex, difficulty: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.difficulty = difficulty;
        let parent = self.get_parent(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }

    pub fn set_understanding(&mut self, topic_index: NodeIndex, understanding: usize) -> Result<(), SubjectError> {
        if self.get_children(topic_index).count() == 0 {
            self._set_understanding(topic_index, understanding);
            Ok(())
        } else {
            return Err(SubjectError::ActionNotPermitted("set understanding of an inner node".to_string()))
        }

    }
    pub fn _set_understanding(&mut self, topic_index: NodeIndex, understanding: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.understanding= understanding;
        let parent = self.get_parent(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }

    pub fn set_name(&mut self, topic_index: NodeIndex, name: String) {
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

