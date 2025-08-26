use crate::types::Triggers;
use html::text_content::{ListItem, UnorderedList};

impl Triggers {
    pub fn to_list_html(&self) -> (UnorderedList, Vec<Vec<String>>) {
        let mut full_list = UnorderedList::builder();
        let mut trigger_data = Vec::new();
        for trigger in self.0.clone() {
            let mut data = Vec::new();
            let mut item_builder = ListItem::builder();

            // Default text is the question field
            item_builder.data("question", trigger.trigger.clone());
            item_builder.text(trigger.trigger.clone());

            data.push(trigger.trigger);

            if let Some(ctx) = trigger.context {
                data.push(ctx);
            }

            // Build and assign ratio
            item_builder.data("ratio", format!("{}/{}", 6, 7));

            full_list.push(item_builder.build());
            trigger_data.push(data);
        }

        (full_list.build(), trigger_data)
    }
}
