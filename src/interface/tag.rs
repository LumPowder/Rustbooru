/// Tag object definition

pub struct Tag{
    id: u32,
    name: String,
    category: String,
    description: String
}

pub trait TagCommon {
    fn new() -> Self;

    fn get_id(&self) -> u32;
    fn get_name(&self) -> &String;
    fn get_category(&self) -> &String;
    fn get_description(&self) -> &String;

    fn set_id(&mut self, id: u32);
    fn set_name(&mut self, name: String);
    fn set_category(&mut self, category: String);
    fn set_description(&mut self, description: String);
}

impl TagCommon for Tag {
    fn new() -> Self {
        Tag {
            id: 0,
            name: String::new(),
            category: String::new(),
            description: String::new()
        }
    }

    fn get_id(&self) -> u32 {
        self.id
    }

    fn get_name(&self) -> &String {
        &self.name
    }

    fn get_category(&self) -> &String {
        &self.category
    }

    fn get_description(&self) -> &String {
        &self.description
    }

    fn set_id(&mut self, id: u32) {
        self.id = id;
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }

    fn set_category(&mut self, category: String) {
        self.category = category;
    }

    fn set_description(&mut self, description: String) {
        self.description = description;
    }
}