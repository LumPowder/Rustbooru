mod interface;

use crate::interface::{Image, ImageCommon, Tag, TagCommon};

fn main() {
    return
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_in_image() {
        let mut image1 = Image::new();
        let mut tag1 = Tag::new();
        tag1.set_id(1);
        assert_eq!(image1.get_tags().len(), 0);
        image1.add_tag(tag1);
        assert_eq!(image1.get_tags().len(), 1);
        assert_eq!(image1.get_tags()[0].get_id(), 1);
    }
}