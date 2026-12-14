use std::collections::HashMap;
use std::marker::PhantomData;

use self::SubjectError::ActionNotPermitted;
use crate::topic::{Topic, TopicDTO};
use petgraph::graph::{NodeIndex};
use petgraph::stable_graph::{Neighbors, StableGraph};
use petgraph::visit::EdgeRef;
use petgraph::Directed;
use petgraph::Direction::{Incoming, Outgoing};
use serde::de::{MapAccess, Visitor, Error};
use serde::{Deserialize};
use serde::ser::SerializeStruct;
use uuid::{Uuid};
use std::fmt;

const GRAPH_SCHEMA_VERSION:u32 = 1;

#[derive(Debug, Clone)]
pub struct SubjectAction{
    pub subject_id: Uuid,
    pub kind: SubjectActionKind
}

#[derive(Debug, Clone)]
pub enum SubjectActionKind {
    AddSubtopic {
        topic: Topic,
        parent_id: Uuid,
        topic_id: Uuid,
    },
    RemoveTopic {
        topic_id: Uuid,
        topic_dto: TopicDTO,
        parent_id: Uuid,
    },
    SetDifficulty {
        topic_id: Uuid,
        difficulty: usize,
        original_difficulty: usize,
    },
    SetUnderstanding {
        topic_id: Uuid,
        understanding: usize,
        original_understanding: usize,
    },
    SetName {
        topic_id: Uuid,
        name: String,
        original_name: String,
    },
    MoveTopic {
        topic_id: Uuid,
        parent_id: Uuid,
        original_parent_id: Uuid,
    
    },
    AddParentTopic {
        child_id: Uuid,
        topic: Topic
    }
}
#[derive(Clone)]
pub struct Subject {
    schema_version: u32,
    topics: StableGraph<Topic, (), Directed>,
    topic_indices: HashMap<Uuid, NodeIndex>,
    root_index: NodeIndex,
    id: Uuid,
    is_deleted: bool
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SubjectDTO {
    root: TopicDTO,
    id: Uuid,
    schema_version:u32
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
        let mut schema_version = None;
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
                "schema_version" => {
                    schema_version = Some(access.next_value::<u32>()?);
                }
                other => {
                    return Err(M::Error::custom(format!("non standard key {}", other)))?
                }
            };
        }
        Ok(Subject::from(uuid.unwrap(), root.unwrap(), schema_version.unwrap()))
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
            schema_version: subject.schema_version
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
        s.serialize_field("schema_version", &subject_dto.schema_version)?;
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
            schema_version: GRAPH_SCHEMA_VERSION,
            topics: new_graph,
            topic_indices: topic_indices,
            id: id,
            root_index: root_index,
            is_deleted:false
        }
    }

    fn from(id:Uuid, topic_dto: TopicDTO, schema_version:u32) -> Subject{
        let mut new_graph: StableGraph<Topic, _, Directed> = StableGraph::new();
        let mut topic_indices: HashMap<Uuid, NodeIndex> = HashMap::new();
        let mut root = Topic::new(topic_dto.get_difficulty(), topic_dto.get_understanding(), topic_dto.get_name());
        root.id = topic_dto.get_id();
        let root_index = new_graph.add_node(root.clone());
        topic_indices.insert(root.id, root_index);
        let mut res = Subject {
            schema_version: schema_version,
            topics: new_graph,
            topic_indices: topic_indices,
            id: id,
            root_index: root_index,
            is_deleted:false
        };
        for child in topic_dto.get_subtopics() {
            res._add_topic_dto(child, root_index);
        }
        res

    }


    fn get_topic_index(&self, topic_id: &Uuid) -> Result<NodeIndex, SubjectError> {
        self.topic_indices
            .get(topic_id)
            .copied()
            .ok_or(SubjectError::NoNodeFound(*topic_id))
    }


    pub(super) fn get_topic_mut(&mut self, topic_id: Uuid) -> Result<&mut Topic, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        Ok(self
            .topics
            .node_weight_mut(topic_index)
            .expect("failed to maintain topic_indices correctly"))
    }

    pub(super) fn get_topic(&self, topic_id: Uuid) -> Result<&Topic, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        Ok(self
            .topics
            .node_weight(topic_index)
            .expect("failed to maintain topic_indices correctly"))
    }

    pub(super) fn get_root(&self) -> &Topic {
        self
            .topics
            .node_weight(self.root_index)
            .expect("no root index in graph")
    }

    pub (super) fn remove_root(&mut self) -> Result<(), SubjectError> {
        let mut root_children = self.get_children(self.root_index);
        let new_root_index = root_children.next().ok_or(
            SubjectError::ActionNotPermitted("Can't remove root node with no children'".to_string()))?;
        if root_children.next().is_some() {
            return Err(SubjectError::ActionNotPermitted("Can't remove root node with more than one child".to_string()))
        } else {
            let root_id = self.get_root().id;
            self.topics.remove_node(self.root_index);
            self.topic_indices.remove(&root_id);
            self.root_index = new_root_index;
            Ok(())
        }
    }

    pub (super) fn add_parent_topic(&mut self, topic: Topic, child_id: Uuid) -> Result<(Uuid, SubjectActionKind), SubjectError> {
        let parent_topic = self.get_parent_topic_mut(child_id)?.cloned();
        let new_topic_id = match parent_topic {
            Some(parent_topic) => {
                let (new_topic_id, _) = self.add_subtopic(topic.clone(), parent_topic.id)?;
                self.move_topic(child_id, new_topic_id)?;
                new_topic_id
            },
            None => {
                let new_root_index = self.topics.add_node(topic.clone());
                self.topic_indices.insert(topic.id, new_root_index);
                self.topics.add_edge(new_root_index, self.root_index, ());
                self.root_index = new_root_index;
                topic.id
            }
        };
        let action = SubjectActionKind::AddParentTopic { child_id, topic };
        Ok((new_topic_id, action))


    }

    fn get_parent_index(&self, topic: NodeIndex) -> Option<NodeIndex> {
        self.topics.neighbors_directed(topic, Incoming).next()
    }

    pub(super) fn get_parent_topic_mut(&mut self, topic_id: Uuid) -> Result<Option<&mut Topic>, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        let parent_index = self.get_parent_index(topic_index);
        match parent_index {
            None => Ok(None),
            Some(parent_index) => {
                Ok(Some(self.topics
                        .node_weight_mut(parent_index)
                    .expect("failed to maintain topic indicies correctly")
                ))

            }
            
        }
    }

    fn get_children(&self, topic: NodeIndex) -> Neighbors<'_, ()> {
        self.topics.neighbors_directed(topic, Outgoing)
    }

    fn get_descendants_by_index(&self, topic_index: NodeIndex) -> Box<dyn Iterator<Item = NodeIndex> + '_> {
        Box::new(
            self.get_children(topic_index)
                .flat_map(move |c| std::iter::once(c).chain(self.get_descendants_by_index(c))),
        )
    }

    pub(super) fn get_ancestors(&self, topic_id: Uuid) ->  Result<impl Iterator<Item = Uuid> + '_, SubjectError> {
        let ret = self.get_ancestors_by_index(self.get_topic_index(&topic_id)?)
            .map(|ind| {
                self.topics.node_weight(ind).unwrap().id
            });
        return Ok(ret)
    }
    fn get_ancestors_by_index(&self, topic_index: NodeIndex) -> Box<dyn Iterator<Item = NodeIndex> + '_> {
        let mut ancestors = self._get_ancestors_by_index(topic_index);
        ancestors.next();
        ancestors
    }
    fn _get_ancestors_by_index(&self, topic_index: NodeIndex) -> Box<dyn Iterator<Item = NodeIndex> + '_> {
        if self.get_parent_index(topic_index).is_none() {
            return Box::new(std::iter::once(topic_index));
        }

        Box::new(
            std::iter::once(topic_index).chain(self._get_ancestors_by_index(self.get_parent_index(topic_index).unwrap()))
        )
    }

    pub fn get_id(&self) -> Uuid {
        self.id
    }

    pub(super) fn add_subtopic(
        &mut self,
        topic: Topic,
        parent_id: Uuid,
    ) -> Result<(Uuid, SubjectActionKind), SubjectError> {
        let parent_index = self.get_topic_index(&parent_id)?;
        let subtopic_index = self.topics.add_node(topic.clone());
        self.topic_indices.insert(topic.id, subtopic_index);
        let action = SubjectActionKind::AddSubtopic {
                topic: topic.clone(),
                parent_id,
                topic_id: topic.id,
            };
        self.topics.add_edge(parent_index, subtopic_index, ());
        self.update_attributes(parent_index);
        Ok((topic.id, action))
    }

    pub(super) fn add_topic_dto(&mut self, topic_dto: TopicDTO, parent_id: Uuid) -> Result<(), SubjectError>{
        let parent_index = self.get_topic_index(&parent_id)?;
        self._add_topic_dto(topic_dto, parent_index);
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

   
    pub(super) fn remove_topic(&mut self, topic_id: Uuid) -> Result<SubjectActionKind, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        let parent_index = self
            .get_parent_index(topic_index)
            .ok_or(ActionNotPermitted("remove root node".to_string()))?;
        let action = SubjectActionKind::RemoveTopic { 
            topic_id, 
            topic_dto: TopicDTO::from(topic_index, &self.topics), 
            parent_id: self.topics.node_weight(parent_index).unwrap().id,
        };
        self._remove_topic_rec(topic_index);
        self.update_attributes(parent_index);
        Ok(action)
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

    pub(super) fn move_topic(&mut self, topic_id: Uuid, new_parent_id: Uuid) -> Result<Option<SubjectActionKind>, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
        let new_parent_index = self.get_topic_index(&new_parent_id)?;
        
        // check if parent is subtopic of node
        if topic_index == new_parent_index {
            return Err(ActionNotPermitted("move topic to itself".to_string()));
        } else if self
            .get_descendants_by_index(topic_index)
            .find(|x| *x == new_parent_index)
            .is_some()
        {
            return Err(ActionNotPermitted(
                "move topic to it's descendant".to_string(),
            ));
        }
        // we can safely unwrap here because we've already checked new_parent is not a descendant of topic
        let parent_index = self.get_parent_index(topic_index).unwrap();
        let original_parent_id = self.topics.node_weight(parent_index).unwrap().id;
        let action = SubjectActionKind::MoveTopic {
                topic_id,
                parent_id: new_parent_id,
                original_parent_id,
            };
        let parent_edge = self
            .topics
            .edges_connecting(parent_index, topic_index)
            .next()
            .unwrap();
        self.topics.remove_edge(parent_edge.id());
        self.topics.add_edge(new_parent_index, topic_index, ());
        if new_parent_id == original_parent_id {Ok(None)} else {Ok(Some(action))}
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


    pub(super) fn set_difficulty(
        &mut self,
        topic_id: Uuid,
        difficulty: usize,
    ) -> Result<Option<SubjectActionKind>, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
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
            let original_difficulty = self.get_topic_mut(topic_id)?.difficulty;
            let action = SubjectActionKind::SetDifficulty { 
                topic_id,
                difficulty,
                original_difficulty 
            };
            self._set_difficulty_inner(topic_index, difficulty);
            if difficulty == original_difficulty {Ok(None)} else {Ok(Some(action))}
        }
    }

    fn _set_difficulty_inner(&mut self, topic_index: NodeIndex, difficulty: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.difficulty = difficulty;
        let parent = self.get_parent_index(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }

    pub(super) fn set_understanding(
        &mut self,
        topic_id: Uuid,
        understanding: usize,
    ) -> Result<Option<SubjectActionKind>, SubjectError> {
        let topic_index = self.get_topic_index(&topic_id)?;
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
            let original_understanding = self.get_topic_mut(topic_id).unwrap().understanding;
            let action = SubjectActionKind::SetUnderstanding { 
                topic_id, 
                understanding, 
                original_understanding
            };
            self._set_understanding_inner(topic_index, understanding);
            if understanding == original_understanding {Ok(None)} else {Ok(Some(action))}
        }
    }
    fn _set_understanding_inner(&mut self, topic_index: NodeIndex, understanding: usize) {
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.understanding = understanding;
        let parent = self.get_parent_index(topic_index);
        if parent.is_some() {
            self.update_attributes(parent.unwrap());
        }
    }

    pub(super) fn set_name(&mut self, topic_id: Uuid, name: String) -> Result<Option<SubjectActionKind>, SubjectError> {
        if name == String::new() {
            return Err(SubjectError::ActionNotPermitted("Cannot set name to empty string".to_string()))
        }
        let topic_index = self.get_topic_index(&topic_id)?;
        let original_name =  self.get_topic(topic_id)?.name.clone();
        let action = SubjectActionKind::SetName { 
            topic_id, 
            name: name.clone(), 
            original_name:original_name.clone()
        };
        let topic = self.topics.node_weight_mut(topic_index).unwrap();
        topic.name = name.clone();
        if name == original_name {Ok(None)} else {Ok(Some(action))}
    }

    pub (super) fn delete(&mut self) {
        self.is_deleted = true;
    }

    pub (super) fn undelete(&mut self) {
        self.is_deleted = false;
    }

    pub (super) fn is_deleted(& self) -> bool {
        self.is_deleted
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SubjectError {
    #[error("action not permitted: {0}")]
    ActionNotPermitted(String),
    #[error("no node by id: {0}")]
    NoNodeFound(Uuid),
}
