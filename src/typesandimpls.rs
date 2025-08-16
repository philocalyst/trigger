use crate::types::Triggers;
use html::text_content::{ListItem, UnorderedList};

impl Triggers {
    pub fn to_list_html(&self) -> UnorderedList {
        let mut full_list = UnorderedList::builder();
        for trigger in self.0.clone() {
            let mut item_builder = ListItem::builder();
            item_builder.text(trigger.trigger);

            full_list.push(item_builder.build());
        }

        full_list.build()
    }
}
