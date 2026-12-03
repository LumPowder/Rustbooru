/// Image object definition

use crate::interface::tag::{Tag, TagCommon};

pub struct Image{
    tags: Vec<Tag>,
    author: String,
    source: String,
    image_type: String,
    date_added: String,
    resolution: String,
    name: String,
    id: String,
    score: f32,
}

pub trait ImageCommon {
    fn new() -> Self;

    fn get_tags(&self) -> &Vec<Tag>;
    fn get_author(&self) -> &String;
    fn get_source(&self) -> &String;
    fn get_image_type(&self) -> &String;
    fn get_date_added(&self) -> &String;
    fn get_resolution(&self) -> &String;
    fn get_name(&self) -> &String;
    fn get_id(&self) -> &String;
    fn get_score(&self) -> f32;

    fn set_tags(&mut self, tags: Vec<Tag>);
    fn set_author(&mut self, author: String);
    fn set_source(&mut self, source: String);
    fn set_image_type(&mut self, image_type: String);
    fn set_date_added(&mut self, date_added: String);
    fn set_resolution(&mut self, resolution: String);
    fn set_name(&mut self, name: String);
    fn set_id(&mut self, id: String);
    fn set_score(&mut self, score: f32);

    fn remove_tag(&mut self, tag_id: u32);
    fn add_tag(&mut self, tag: Tag);
}

impl ImageCommon for Image {
    fn new() -> Self {
        Image {
            tags: Vec::new(),
            author: String::new(),
            source: String::new(),
            image_type: String::new(),
            date_added: String::new(),
            resolution: String::new(),
            name: String::new(),
            id: String::new(),
            score: 0.0,
        }
    }

    fn get_tags(&self) -> &Vec<Tag> {
        &self.tags
    }

    fn get_author(&self) -> &String {
        &self.author
    }

    fn get_source(&self) -> &String {
        &self.source
    }

    fn get_image_type(&self) -> &String {
        &self.image_type
    }

    fn get_date_added(&self) -> &String {
        &self.date_added
    }

    fn get_resolution(&self) -> &String {
        &self.resolution
    }

    fn get_name(&self) -> &String {
        &self.name
    }

    fn get_id(&self) -> &String {
        &self.id
    }

    fn get_score(&self) -> f32 {
        self.score
    }

    fn set_tags(&mut self, tags: Vec<Tag>) {
        self.tags = tags;
    }

    fn set_author(&mut self, author: String) {
        self.author = author;
    }

    fn set_source(&mut self, source: String) {
        self.source = source;
    }

    fn set_image_type(&mut self, image_type: String) {
        self.image_type = image_type;
    }

    fn set_date_added(&mut self, date_added: String) {
        self.date_added = date_added;
    }

    fn set_resolution(&mut self, resolution: String) {
        self.resolution = resolution;
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }

    fn set_id(&mut self, id: String) {
        self.id = id;
    }

    fn set_score(&mut self, score: f32) {
        self.score = score;
    }

    fn remove_tag(&mut self, tag_id: u32) {
        self.tags.retain(|tag| *&tag.get_id() != tag_id);
    }

    fn add_tag(&mut self, tag: Tag) {
        self.tags.push(tag);
    }
}