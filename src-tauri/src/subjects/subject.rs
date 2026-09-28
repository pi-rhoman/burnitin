use std::collections::HashMap;
use std::marker::PhantomData;

use self::SubjectError::ActionNotPermitted;
use crate::topic::{Topic, TopicDTO};
use petgraph::graph::NodeIndex;
use petgraph::stable_graph::{Neighbors, StableGraph};
use petgraph::visit::EdgeRef;
use petgraph::Directed;
use petgraph::Direction::{Incoming, Outgoing};
use serde::de::{MapAccess, Visitor, Error};
use serde::{Deserialize};
use serde::ser::SerializeStruct;
use uuid::{Uuid};
use std::fmt;


#[derive(Debug, Clone)]
enum Action {
    AddSubtopic {
        topic: Topic,
        parent_index: NodeIndex,
        topic_index: NodeIndex,
    },
    RemoveTopic {
        topic_index: NodeIndex,
        topic_dto: TopicDTO,
        parent_index: NodeIndex,
    },
    SetDifficulty {
        topic_index: NodeIndex,
        difficulty: usize,
        original_difficulty: usize,
    },
    SetUnderstanding {
        topic_index: NodeIndex,
        understanding: usize,
        original_understanding: usize,
    },
    SetName {
        topic_index: NodeIndex,
        name: String,
        original_name: String,
    },
    MoveTopic {
        topic_index: NodeIndex,
        parent_index: NodeIndex,
        original_parent_index: NodeIndex,
    },
}

#[derive(Clone)]
pub struct Subject {
    topics: StableGraph<Topic, (), Directed>,
    topic_indices: HashMap<Uuid, NodeIndex>,
    root_index: NodeIndex,
    id: Uuid,
    actions: Vec<Action>,
    undos: Vec<Action>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SubjectDTO {
    root: TopicDTO,
    id: Uuid,
}

struct SubjectVisitor {
    marker:PhantomData<fn() -> Subject>
}

impl SubjectVisitor {
    fn new() -> Self {
        SubjectVisitor {
            marker: PhantomData
        }
    }
}


impl<'de> Visitor<'de> for SubjectVisitor {
    type Value = Subject;
    

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a map with root and id fields")
    }
    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let mut uuid = None;
        let mut root = None;
        while let Some(key) = access.next_key::<String>()? {
            match key.as_str() {
                "id" => {
                    let id = access.next_value::<String>()?;
                    let possible_uuid = Uuid::parse_str(&id.as_str());
                    match possible_uuid {
                        Ok(possible_uuid) => uuid = Some(possible_uuid),
                        Err(_) => return Err(M::Error::custom(format!("failed to convert to uuid {:?}", uuid)))?
                    }
                }
                "root" => {
                    root = Some(access.next_value::<TopicDTO>()?);
                }
                other => {
                    return Err(M::Error::custom(format!("non standard key {}", other)))?
                }
            };
        }
        Ok(Subject::from(uuid.unwrap(), root.unwrap()))
    }

}

impl<'de> Deserialize<'de> for Subject {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::de::Deserializer<'de>
    {
        deserializer.deserialize_map(SubjectVisitor::new())
    }
}

impl SubjectDTO {
    fn from(subject: Subject) -> SubjectDTO {
        // get the root node
        let topics = subject.topics;
        SubjectDTO {
            root: TopicDTO::from(subject.root_index, &topics),
            id: subject.id,
        }
    }
}

impl serde::Serialize for Subject {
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
    pub(super) fn new(id: Uuid) -> Subject {
        let mut new_graph: StableGraph<Topic, _, Directed> = StableGraph::new();
        let root = Topic::default();
        let root_index = new_graph.add_node(root.clone());
        let mut topic_indices: HashMap<Uuid, NodeIndex> = HashMap::new();
        topic_indices.insert(root.id, root_index);
        Subject {
            topics: new_graph,
            topic_indices: topic_indices,
            id: id,
            root_index: root_index,
            actions: Vec::new(),
            undos: Vec::new(),
        }
    }

    pub fn from(id:Uuid, topic_dto: TopicDTO) -> Subject{
        let mut new_graph: StableGraph<Topic, _, Directed> = StableGraph::new();
        let mut topic_indices: HashMap<Uuid, NodeIndex> = HashMap::new();
        let mut root = Topic::new(topic_dto.get_difficulty(), topic_dto.get_understanding(), topic_dto.get_name());
        root.id = topic_dto.get_id();
        let root_index = new_graph.add_node(root.clone());
        topic_indices.insert(root.id, root_index);
        let mut res = Subject {
            topics: new_graph,
            topic_indices: topic_indices,
            id: id,
            root_index: root_index,
            actions: Vec::new(),
            undos: Vec::new()
        };
        for child in topic_dto.get_subtopics() {
            res._add_topic_dto(child, root_index);
        }
        res

    }

    pub fn undo(&mut self) {
        let action = self.actions.pop();
        match action.clone() {
            Some(action) => self.undos.push(action),
            None => (),
        }
        match action {
            Some(Action::RemoveTopic {
                topic_index: _,
                topic_dto,
                parent_index,
            }) => {
                let _ = self._add_topic_dto(topic_dto, parent_index);
            }
            Some(Action::AddSubtopic {
                topic: _,
                parent_index: _,
                topic_index,
            }) => {
                let _ = self._remove_topic(topic_index);
            }
            Some(Action::SetDifficulty {
                topic_index,
                difficulty: _,
                original_difficulty,
            }) => {
                let _ = self._set_difficulty(topic_index, original_difficulty);
            }
            Some(Action::SetUnderstanding {
                topic_index,
                understanding: _,
                original_understanding,
            }) => {
                let _ = self._set_understanding(topic_index, original_understanding);
            }
            Some(Action::SetName {
                topic_index,
                name: _,
                original_name,
            }) => {
                let _ = self._set_name(topic_index, original_name);
            }
            Some(Action::MoveTopic {
                topic_index,
                parent_index: _,
                original_parent_index,
            }) => {
                let _ = self._move_topic(topic_index, original_parent_index, false);
            }
            None => (),
        };
    }

    pub fn redo(&mut self) {
        let action = self.undos.pop();
        match action {
            Some(Action::RemoveTopic {
                ref topic_index,
                topic_dto: _,
                parent_index: _,
            }) => {
                self._remove_topic(*topic_index).unwrap();
            }
            Some(Action::AddSubtopic {
                ref topic,
                parent_index,
                topic_index: _,
            }) => {
                let _ = self._add_topic(topic.clone(), parent_index, false);
            }
            Some(Action::SetDifficulty {
                topic_index,
                difficulty,
                original_difficulty: _,
            }) => {
                let _ = self._set_difficulty(topic_index, difficulty);
            }
            Some(Action::SetUnderstanding {
                topic_index,
                understanding,
                original_understanding: _,
            }) => {
                let _ = self._set_understanding(topic_index, understanding);
            }
            Some(Action::SetName {
                topic_index,
                ref name,
                original_name: _,
            }) => {
                let _ = self._set_name(topic_index, name.clone());
            }
            Some(Action::MoveTopic {
                topic_index,
                parent_index,
                original_parent_index: _,
            }) => {
                let _ = self._move_topic(topic_index, parent_index, false);
            }
            None => (),
        };
        match action.clone() {
            Some(action) => self.actions.push(action),
            None => (),
        }
    }

    fn record_action(&mut self, action: Action) {
        
        self.actions.push(action);
        self.undos.clear();
    }

    fn get_topic_index(&mut self, topic_id: &Uuid) -> Result<NodeIndex, SubjectError> {
        self.topic_indices
            .get(topic_id)
            .copied()
            .ok_or(SubjectError::NoNodeFound(*topic_id))
    }

    pub fn get_topic_mut(&mut self, topic_id: Uuid) -> Result<&mut Topic, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        Ok(self
            .topics
            .node_weight_mut(topic_index)
            .expect("failed to maintain topic_indices correctly"))
    }

    pub fn get_root(&self) -> &Topic {
        self
            .topics
            .node_weight(self.root_index)
            .expect("no root index in graph")
    }
    fn get_parent(&self, topic: NodeIndex) -> Option<NodeIndex> {
        self.topics.neighbors_directed(topic, Incoming).next()
    }

    fn get_children(&self, topic: NodeIndex) -> Neighbors<'_, ()> {
        self.topics.neighbors_directed(topic, Outgoing)
    }

    fn get_descendants(&self, topic: NodeIndex) -> Box<dyn Iterator<Item = NodeIndex> + '_> {
        Box::new(
            self.get_children(topic)
                .flat_map(move |c| std::iter::once(c).chain(self.get_descendants(c))),
        )
    }

    pub fn get_id(&self) -> Uuid {
        self.id
    }

    pub fn add_topic(&mut self, topic: Topic, parent_id: Uuid) -> Result<Uuid, SubjectError> {
        let parent_index = self.get_topic_index(&parent_id)?;
        if !self.topics.contains_node(parent_index) {
            return Err(SubjectError::NoNodeFound(parent_id));
        }
        self._add_topic(topic.clone(), parent_index, true)?;
        Ok(topic.id)
    }

    fn _add_topic(
        &mut self,
        topic: Topic,
        parent_index: NodeIndex,
        record: bool,
    ) -> Result<(), SubjectError> {
        let subtopic_index = self.topics.add_node(topic.clone());
        self.topic_indices.insert(topic.id, subtopic_index);
        if record {
            self.record_action(Action::AddSubtopic {
                topic,
                parent_index,
                topic_index: subtopic_index,
            });
        }
        self.topics.add_edge(parent_index, subtopic_index, ());
        self.update_attributes(parent_index);
        Ok(())
    }

    fn _add_topic_dto(&mut self, topic_dto: TopicDTO, parent: NodeIndex) {
        let topic = Topic {
            id: topic_dto.get_id(),
            difficulty: topic_dto.get_difficulty(),
            understanding: topic_dto.get_understanding(),
            name: topic_dto.get_name(),
        };
        let subtopic_index = self.topics.add_node(topic);
        self.topic_indices
            .insert(topic_dto.get_id(), subtopic_index);
        self.topics.add_edge(parent, subtopic_index, ());
        self.update_attributes(parent);
        for child in topic_dto.get_subtopics() {
            self._add_topic_dto(child, subtopic_index);
        }
    }

    pub fn remove_topic(&mut self, topic_id: Uuid) -> Result<(), SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        if topic_index == self.root_index {
            return Err(ActionNotPermitted("remove root node".to_string()));
        }
        self.record_action(Action::RemoveTopic {
            topic_index,
            topic_dto: TopicDTO::from(topic_index, &self.topics),
            parent_index: self.get_parent(topic_index).unwrap(),
        });
        self._remove_topic(topic_index)
    }
    fn _remove_topic(&mut self, topic: NodeIndex) -> Result<(), SubjectError> {
        let parent = self
            .get_parent(topic)
            .ok_or(ActionNotPermitted("remove root node".to_string()))?;
        self._remove_topic_rec(topic);
        
        self.update_attributes(parent);
        Ok(())
    }

    fn _remove_topic_rec(&mut self, topic_index: NodeIndex) -> Topic {
        // remove all the child topics
        let children: Vec<NodeIndex> = self.get_children(topic_index).collect();
        for child_index in children {
            self._remove_topic_rec(child_index);
        }
        self.topic_indices.retain(|_, v| v != &topic_index);
        return self.topics.remove_node(topic_index).unwrap();
    }

    pub fn move_topic(&mut self, topic_id: Uuid, new_parent_id: Uuid) -> Result<(), SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        let new_parent_index = self.get_topic_index(&new_parent_id)?;
        self._move_topic(topic_index, new_parent_index, true)
    }

    fn _move_topic(
        &mut self,
        topic_index: NodeIndex,
        new_parent_index: NodeIndex,
        record: bool,
    ) -> Result<(), SubjectError> {
        // check if parent is subtopic of node
        if topic_index == new_parent_index {
            return Err(ActionNotPermitted("move topic to itself".to_string()));
        } else if self
            .get_descendants(topic_index)
            .find(|x| *x == new_parent_index)
            .is_some()
        {
            return Err(ActionNotPermitted(
                "move topic to it's descendant".to_string(),
            ));
        }
        // we can safely unwrap here because we've already checked new_parent is not a descendant of topic
        let parent_index = self.get_parent(topic_index).unwrap();
        if record {
            self.record_action(Action::MoveTopic {
                topic_index,
                parent_index: new_parent_index,
                original_parent_index: parent_index,
            });
        }
        let parent_edge = self
            .topics
            .edges_connecting(parent_index, topic_index)
            .next()
            .unwrap();
        self.topics.remove_edge(parent_edge.id());
        self.topics.add_edge(new_parent_index, topic_index, ());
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
            let avg_difficulty = sum_difficulties / count_children;
            // set understanding based on formula with more difficult topics contibuting more to the understanding of their parent
            let sum_understandings = children
                .clone()
                .map(|c| {
                    self.topics.node_weight(c).unwrap().understanding
                        * self.topics.node_weight(c).unwrap().difficulty
                })
                .sum::<usize>();
            let mut avg_understanding = 1;
            if sum_difficulties != 0 {
                avg_understanding = sum_understandings / sum_difficulties
            }

            self._set_difficulty_inner(topic_index, avg_difficulty);
            self._set_understanding_inner(topic_index, avg_understanding);
        }
    }

    pub fn set_difficulty(
        &mut self,
        topic_id: Uuid,
        difficulty: usize,
    ) -> Result<(), SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        let original_difficulty = self.get_topic_mut(topic_id).unwrap().difficulty;
        self.record_action(Action::SetDifficulty {
            topic_index,
            difficulty,
            original_difficulty,
        });
        self._set_difficulty(topic_index, difficulty)
    }

    fn _set_difficulty(
        &mut self,
        topic_index: NodeIndex,
        difficulty: usize,
    ) -> Result<(), SubjectError> {
        if self.get_children(topic_index).count() != 0 {
            return Err(SubjectError::ActionNotPermitted(
                "set difficulty of an inner node".to_string(),
            ));
        } else if difficulty > 99 || difficulty < 1 {
            return Err(SubjectError::ActionNotPermitted(
                format!("set difficulty out of bounds {}", difficulty).to_string(),
            ));
        }
        else  {
            self._set_difficulty_inner(topic_index, difficulty);
            return Ok(());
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

    pub fn set_understanding(
        &mut self,
        topic_id: Uuid,
        understanding: usize,
    ) -> Result<(), SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        let oringinal_understanding = self.get_topic_mut(topic_id).unwrap().understanding;
        self.record_action(Action::SetUnderstanding {
            topic_index,
            understanding,
            original_understanding: oringinal_understanding,
        });
        self._set_understanding(topic_index, understanding)
    }

    fn _set_understanding(
        &mut self,
        topic_index: NodeIndex,
        understanding: usize,
    ) -> Result<(), SubjectError> {
        if self.get_children(topic_index).count() != 0 {
            return Err(SubjectError::ActionNotPermitted(
                "set understanding of an inner node".to_string(),
            ));
        } else if understanding > 99 || understanding < 1 {
            return Err(SubjectError::ActionNotPermitted(
                "set understanding out of bounds".to_string(),
            ));
        }
        else  {
            self._set_understanding_inner(topic_index, understanding);
            return Ok(());
        }
    }
    pub fn _set_understanding_inner(&mut self, topic_index: NodeIndex, understanding: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.understanding = understanding;
        let parent = self.get_parent(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }
    pub fn set_name(&mut self, topic_id: Uuid, name: String) -> Result<(), SubjectError> {
        if name == String::new() {
            return Err(SubjectError::ActionNotPermitted("set name to empty string".to_string()))
        }
        let topic_index = self.get_topic_index(&topic_id)?;
        let oringinal_name = self.get_topic_mut(topic_id).unwrap().name.clone();
        self.record_action(Action::SetName {
            topic_index,
            name: name.clone(),
            original_name: oringinal_name,
        });
        self._set_name(topic_index, name);
        Ok(())
    }

    fn _set_name(&mut self, topic_index: NodeIndex, name: String) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.name = name
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SubjectError {
    #[error("action not permitted: {0}")]
    ActionNotPermitted(String),
    #[error("no node by id: {0}")]
    NoNodeFound(Uuid),
}
