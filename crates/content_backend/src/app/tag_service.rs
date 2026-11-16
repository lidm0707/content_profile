use crate::app::dto::UpsertTag;
use crate::domain::Tag;
use crate::domain::generate_slug;
use crate::port::TagRepo;

const ERR_SLUG_TAKEN: &str = "tag with this name already exists";

#[derive(Clone)]
pub struct TagService<R: TagRepo> {
    repo: R,
}

impl<R: TagRepo> TagService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> Result<Vec<Tag>, String> {
        let items = self.repo.list().await?;
        Ok(items.into_iter().map(Tag::from).collect())
    }

    pub async fn get(&self, id: i32) -> Result<Option<Tag>, String> {
        Ok(self.repo.get(id).await?.map(Tag::from))
    }

    pub async fn create(&self, mut data: UpsertTag) -> Result<Tag, String> {
        if data.slug.trim().is_empty() {
            data.slug = generate_slug(&data.name);
        }
        if let Some(existing) = self.repo.get_by_slug(&data.slug).await? {
            return Ok(Tag::from(existing));
        }
        Ok(Tag::from(self.repo.create(data).await?))
    }

    pub async fn update(&self, id: i32, mut data: UpsertTag) -> Result<Tag, String> {
        if data.slug.trim().is_empty() {
            data.slug = generate_slug(&data.name);
        }
        if let Some(existing) = self.repo.get_by_slug(&data.slug).await?
            && existing.id != Some(id)
        {
            return Err(ERR_SLUG_TAKEN.to_string());
        }
        Ok(Tag::from(self.repo.update(id, data).await?))
    }

    pub async fn delete(&self, id: i32) -> Result<(), String> {
        self.repo.delete(id).await
    }
}
