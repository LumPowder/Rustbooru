mod interface;

use crate::interface::{Image, ImageCommon, Tag, TagCommon};

fn main() {
    return
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_tag() {
        let mut tag1 = Tag::new();
        assert_eq!(tag1.get_id(), 0);
        tag1.set_id(1);
        assert_eq!(tag1.get_id(), 1);
        assert_eq!(tag1.get_name(), "");
        tag1.set_name("tag1".to_string());
        assert_eq!(tag1.get_name(), "tag1");
        assert_eq!(tag1.get_category(), "");
        tag1.set_category("category1".to_string());
        assert_eq!(tag1.get_category(), "category1");
        assert_eq!(tag1.get_description(), "");
        tag1.set_description("description1".to_string());
        assert_eq!(tag1.get_description(), "description1");
    }
    #[test]
    fn create_image() {
        let mut image1 = Image::new();
        assert_eq!(image1.get_tags().len(), 0);
        image1.set_tags(vec![Tag::new()]);
        assert_eq!(image1.get_tags().len(), 1);
        assert_eq!(image1.get_author(), "");
        image1.set_author("John Doe".to_string());
        assert_eq!(image1.get_author(), "John Doe");
        assert_eq!(image1.get_source(), "");
        image1.set_source("https://example.com/image.jpg".to_string());
        assert_eq!(image1.get_source(), "https://example.com/image.jpg");
        assert_eq!(image1.get_image_type(), "");
        image1.set_image_type("JPEG".to_string());
        assert_eq!(image1.get_image_type(), "JPEG");
        assert_eq!(image1.get_date_added(), "");
        image1.set_date_added("2023-01-01".to_string());
        assert_eq!(image1.get_date_added(), "2023-01-01");
        assert_eq!(image1.get_resolution(), "");
        image1.set_resolution("2048x1536".to_string());
        assert_eq!(image1.get_resolution(), "2048x1536");
        assert_eq!(image1.get_name(), "");
        image1.set_name("My Image".to_string());
        assert_eq!(image1.get_name(), "My Image");
        assert_eq!(image1.get_id(), "");
        image1.set_id("abc123".to_string());
        assert_eq!(image1.get_id(), "abc123");
        assert_eq!(image1.get_score(), 0.0);
        image1.set_score(4.5);
        assert_eq!(image1.get_score(), 4.5);
    }
    #[test]
    fn tags_in_image() {
        let mut image1 = Image::new();
        let mut tag1 = Tag::new();
        tag1.set_id(1);
        assert_eq!(image1.get_tags().len(), 0);
        image1.add_tag(tag1);
        assert_eq!(image1.get_tags().len(), 1);
        assert_eq!(image1.get_tags()[0].get_id(), 1);
        image1.remove_tag(1);
        assert_eq!(image1.get_tags().len(), 0);
    }
}