use async_trait::async_trait;

use crate::app::dto::ContentTagDto;

#[cfg_attr(target_arch = "wasm32", async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait)]
pub trait ContentTagRepo: crate::port::NativeSend {
    async fn list_for_content(&self, content_id: i32) -> Result<Vec<ContentTagDto>, String>;
    async fn list_for_tag(&self, tag_id: i32) -> Result<Vec<ContentTagDto>, String>;
    async fn add(&self, content_id: i32, tag_id: i32) -> Result<ContentTagDto, String>;
    async fn remove(&self, id: i32) -> Result<(), String>;

    /// Replaces the full tag set of a content. Default: diff via list/add/remove.
    /// Implementations may override with a single transaction.
    async fn set_tags(&self, content_id: i32, tag_ids: Vec<i32>) -> Result<(), String> {
        let current = self.list_for_content(content_id).await?;
        let existing: Vec<i32> = current.iter().map(|row| row.tag_id).collect();

        for row in current.iter() {
            if !tag_ids.contains(&row.tag_id)
                && let Some(id) = row.id
            {
                self.remove(id).await?;
            }
        }

        for tag_id in tag_ids.iter().filter(|id| !existing.contains(id)) {
            self.add(content_id, *tag_id).await?;
        }
        Ok(())
    }
}
