use async_trait::async_trait;

use crate::app::dto::ContentTagDto;

#[cfg_attr(target_arch = "wasm32", async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait)]
pub trait ContentTagRepo: crate::port::NativeSend {
    async fn list_for_content(&self, content_id: i32) -> Result<Vec<ContentTagDto>, String>;
    async fn list_for_tag(&self, tag_id: i32) -> Result<Vec<ContentTagDto>, String>;
    async fn add(&self, content_id: i32, tag_id: i32) -> Result<ContentTagDto, String>;
    async fn remove(&self, id: i32) -> Result<(), String>;

    /// Replaces the full tag set of a content. The default is not atomic, so
    /// it adds before removing: a failure midway leaves extra tags, never
    /// lost ones. Wrappers must forward this to reach a transactional override.
    async fn set_tags(&self, content_id: i32, tag_ids: Vec<i32>) -> Result<(), String> {
        let current = self.list_for_content(content_id).await?;

        let mut linked: Vec<i32> = current.iter().map(|row| row.tag_id).collect();
        for tag_id in &tag_ids {
            if !linked.contains(tag_id) {
                self.add(content_id, *tag_id).await?;
                linked.push(*tag_id);
            }
        }

        for row in current.iter().filter(|row| !tag_ids.contains(&row.tag_id)) {
            if let Some(id) = row.id {
                self.remove(id).await?;
            }
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const BROKEN_TAG: i32 = 99;

    /// In-memory repo where a link's id equals its tag id.
    struct FakeRepo(Mutex<Vec<i32>>);

    #[async_trait]
    impl ContentTagRepo for FakeRepo {
        async fn list_for_content(&self, content_id: i32) -> Result<Vec<ContentTagDto>, String> {
            let tags = self.0.lock().unwrap().clone();
            Ok(tags.into_iter().map(|t| link(content_id, t)).collect())
        }
        async fn list_for_tag(&self, _tag_id: i32) -> Result<Vec<ContentTagDto>, String> {
            unimplemented!()
        }
        async fn add(&self, content_id: i32, tag_id: i32) -> Result<ContentTagDto, String> {
            let mut tags = self.0.lock().unwrap();
            if tag_id == BROKEN_TAG || tags.contains(&tag_id) {
                return Err("add failed".into());
            }
            tags.push(tag_id);
            Ok(link(content_id, tag_id))
        }
        async fn remove(&self, id: i32) -> Result<(), String> {
            self.0.lock().unwrap().retain(|t| *t != id);
            Ok(())
        }
    }

    fn link(content_id: i32, tag_id: i32) -> ContentTagDto {
        ContentTagDto {
            id: Some(tag_id),
            content_id,
            tag_id,
            created_at: None,
        }
    }

    #[tokio::test]
    async fn default_set_tags_replaces_and_ignores_duplicates() {
        let repo = FakeRepo(Mutex::new(vec![1, 2]));
        repo.set_tags(7, vec![2, 3, 3]).await.unwrap();
        assert_eq!(*repo.0.lock().unwrap(), [2, 3]);
    }

    #[tokio::test]
    async fn default_set_tags_keeps_old_tags_when_an_add_fails() {
        let repo = FakeRepo(Mutex::new(vec![1, 2]));
        assert!(repo.set_tags(7, vec![BROKEN_TAG]).await.is_err());
        assert_eq!(*repo.0.lock().unwrap(), [1, 2]);
    }
}
