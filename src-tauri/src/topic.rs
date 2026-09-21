#[derive(Debug, Clone)]
pub struct Topic {
    pub difficulty: usize,
    pub understanding: usize,
    pub name: String,
}

impl Default for Topic{
    fn default() -> Self {
        Self {
            difficulty: 50,
            understanding: 1,
            name: String::new()
        }
    }
}

impl Topic {
    pub fn new() -> Topic{
        Topic::default()
    }

}