use crate::types::Triggers;
use html::text_content::{ListItem, UnorderedList};

impl Triggers {
    pub fn to_list_html(&self) -> UnorderedList {
        let mut full_list = UnorderedList::builder();
        for trigger in self.0.clone() {
            let mut item_builder = ListItem::builder();

            item_builder.data("question", trigger.trigger.clone());
            item_builder.text(trigger.trigger);

            if let Some(ctx) = trigger.context {
                item_builder.data("context", ctx);
            }

            // Build and assign ratio
            item_builder.data("ratio", format!("{}/{}", 6, 7));

            full_list.push(item_builder.build());
        }

        full_list.build()
    }
}
