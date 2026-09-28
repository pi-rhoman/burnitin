use petgraph::{graph::NodeIndex, stable_graph::StableGraph, Directed};
use uuid::Uuid;
#[derive(Debug, Clone)]
pub struct Topic {
    pub id: Uuid,
    pub difficulty: usize,
    pub understanding: usize,
    pub name: String,
}

impl Default for Topic {
    fn default() -> Self {
        let id = Uuid::new_v4();
        Self {
            id: id,
            difficulty: 50,
            understanding: 1,
            name: "new subject".to_string(),
        }
    }
}

impl Topic {
    pub fn new(difficulty: usize, understanding: usize, name: String) -> Topic {
        Self {
            id: Uuid::new_v4(),
            difficulty: difficulty,
            understanding: understanding,
            name: name,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct TopicDTO {
    id: Uuid,
    difficulty: usize,
    understanding: usize,
    name: String,
    subtopics: Vec<TopicDTO>,
}

impl TopicDTO {
    pub fn from(topic_index: NodeIndex, topics: &StableGraph<Topic, (), Directed>) -> TopicDTO {
        let topic = topics.node_weight(topic_index).expect(format!("Node not found in tree {:?}", topic_index).as_str());
        let mut topic_dto = TopicDTO {
            difficulty: topic.difficulty,
            understanding: topic.understanding,
            name: topic.name.clone(),
            subtopics: Vec::new(),
            id: topic.id,
        };
        for child_index in topics.neighbors_directed(topic_index, petgraph::Direction::Outgoing) {
            
            topic_dto
                .subtopics
                .push(TopicDTO::from(child_index, topics));
        }
        topic_dto
    }

    pub fn get_difficulty(&self) -> usize {
        self.difficulty
    }
    pub fn get_understanding(&self) -> usize {
        self.understanding
    }
    pub fn get_name(&self) -> String {
        self.name.clone()
    }
    pub fn get_subtopics(&self) -> Vec<TopicDTO> {
        self.subtopics.clone()
    }
    pub fn get_id(&self) -> Uuid {
        self.id
    }
}
