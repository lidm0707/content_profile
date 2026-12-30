use async_trait::async_trait;
use serde_json::json;
use sqlx::PgPool;

use super::queue::{self, ENTITY_CONTENT_TAG, OP_DELETE, OP_UPSERT};
use crate::app::dto::ContentTagDto;
use crate::infra::pg::content::PgContentRepo;
use crate::infra::pg::content_tag::PgContentTagRepo;
use crate::infra::pg::pool_from_env;
use crate::infra::supabase::content::SupabaseContentRepo;
use crate::infra::supabase::content_tag::SupabaseContentTagRepo;
use crate::infra::supabase::tag::SupabaseTagRepo;
use crate::port::ContentTagRepo;

use crate::port::ContentRepo;
use crate::port::TagRepo;

const ERR_NOT_REMOTE: &str = "content/tag not on remote yet (draft or unsynced)";

#[derive(Clone)]
pub struct PgSyncContentTagRepo {
    local: PgContentTagRepo,
    local_content: PgContentRepo,
    local_tag: crate::infra::pg::tag::PgTagRepo,
    remote_links: SupabaseContentTagRepo,
    remote_content: SupabaseContentRepo,
    remote_tag: SupabaseTagRepo,
    pool: PgPool,
}

/// Payload stored in sync_queue: slugs only — ids differ on each side.
#[derive(serde::Deserialize)]
struct LinkPayload {
    content_slug: String,
    tag_slug: String,
}

impl PgSyncContentTagRepo {
    pub fn new(supabase: Option<crate::infra::supabase::SupabaseConfig>) -> Self {
        Self {
            local: PgContentTagRepo::from_env(),
            local_content: PgContentRepo::from_env(),
            local_tag: crate::infra::pg::tag::PgTagRepo::from_env(),
            remote_links: SupabaseContentTagRepo::new(supabase.clone()),
            remote_content: SupabaseContentRepo::new(supabase.clone()),
            remote_tag: SupabaseTagRepo::new(supabase.clone()),
            pool: pool_from_env(),
        }
    }

    /// Resolves remote ids for a slug pair. `Err` keeps the row queued.
    async fn resolve(&self, content_slug: &str, tag_slug: &str) -> Result<(i32, i32), String> {
        let content = self
            .remote_content
            .get_by_slug(content_slug)
            .await?
            .ok_or_else(|| ERR_NOT_REMOTE.to_string())?;
        let content_id = content
            .id
            .ok_or_else(|| queue::ERR_REMOTE_ROW.to_string())?;
        let tag = self
            .remote_tag
            .get_by_slug(tag_slug)
            .await?
            .ok_or_else(|| ERR_NOT_REMOTE.to_string())?;
        let tag_id = tag.id.ok_or_else(|| queue::ERR_REMOTE_ROW.to_string())?;
        Ok((content_id, tag_id))
    }

    async fn push_add(&self, content_slug: &str, tag_slug: &str) -> Result<(), String> {
        let (content_id, tag_id) = self.resolve(content_slug, tag_slug).await?;
        let linked = self
            .remote_links
            .list_for_content(content_id)
            .await?
            .iter()
            .any(|row| row.tag_id == tag_id);
        if !linked {
            self.remote_links.add(content_id, tag_id).await?;
        }
        Ok(())
    }

    async fn push_remove(&self, content_slug: &str, tag_slug: &str) -> Result<(), String> {
        let (content_id, tag_id) = self.resolve(content_slug, tag_slug).await?;
        let link = self
            .remote_links
            .list_for_content(content_id)
            .await?
            .into_iter()
            .find(|row| row.tag_id == tag_id);
        if let Some(id) = link.and_then(|row| row.id) {
            self.remote_links.remove(id).await?;
        }
        Ok(())
    }

    pub async fn flush_pending(&self) -> Result<usize, String> {
        let rows = queue::pending(&self.pool, ENTITY_CONTENT_TAG).await?;

        let mut pushed = 0;
        for row in rows {
            let result = match serde_json::from_value::<LinkPayload>(row.payload.clone()) {
                Ok(data) => match row.op.as_str() {
                    OP_UPSERT => self.push_add(&data.content_slug, &data.tag_slug).await,
                    OP_DELETE => self.push_remove(&data.content_slug, &data.tag_slug).await,
                    _ => Ok(()),
                },
                Err(e) => Err(e.to_string()),
            };
            if let Err(e) = result {
                tracing::warn!("content-tag sync retry deferred: {e}");
                continue;
            }
            queue::dequeue(&self.pool, row.id).await?;
            pushed += 1;
        }
        Ok(pushed)
    }

    /// Slugs for a local link row. `None` means a local side row vanished.
    async fn link_slugs(&self, link: &ContentTagDto) -> Result<Option<(String, String)>, String> {
        let Some(content) = self.local_content.get(link.content_id).await? else {
            return Ok(None);
        };
        let Some(tag) = self.local_tag.get(link.tag_id).await? else {
            return Ok(None);
        };
        Ok(Some((content.slug, tag.slug)))
    }

    /// Local write done; best-effort remote push, else queue by slugs.
    async fn after_local_change(&self, op: &str, link: &ContentTagDto) -> Result<(), String> {
        let Some((content_slug, tag_slug)) = self.link_slugs(link).await? else {
            return Ok(());
        };
        let payload = json!({
            "content_slug": content_slug,
            "tag_slug": tag_slug,
        });
        let result = match op {
            OP_DELETE => self.push_remove(&content_slug, &tag_slug).await,
            _ => self.push_add(&content_slug, &tag_slug).await,
        };
        if let Err(e) = result {
            queue::enqueue(&self.pool, ENTITY_CONTENT_TAG, op, &content_slug, payload).await;
            tracing::warn!("content-tag sync deferred: {e}");
        }
        Ok(())
    }
}

#[async_trait]
impl ContentTagRepo for PgSyncContentTagRepo {
    async fn list_for_content(&self, content_id: i32) -> Result<Vec<ContentTagDto>, String> {
        self.local.list_for_content(content_id).await
    }

    async fn list_for_tag(&self, tag_id: i32) -> Result<Vec<ContentTagDto>, String> {
        self.local.list_for_tag(tag_id).await
    }

    async fn add(&self, content_id: i32, tag_id: i32) -> Result<ContentTagDto, String> {
        let dto = self.local.add(content_id, tag_id).await?;
        self.after_local_change(OP_UPSERT, &dto).await?;
        Ok(dto)
    }

    async fn remove(&self, id: i32) -> Result<(), String> {
        let Some(link) = self.local.get(id).await? else {
            return Ok(());
        };
        self.local.remove(id).await?;
        self.after_local_change(OP_DELETE, &link).await
    }

    async fn set_tags(&self, content_id: i32, tag_ids: Vec<i32>) -> Result<(), String> {
        let changes = self.local.replace_tags(content_id, &tag_ids).await?;
        let removed = changes.removed.iter().map(|link| (OP_DELETE, link));
        let added = changes.added.iter().map(|link| (OP_UPSERT, link));

        // Already committed locally: one failure must not skip the other pushes.
        let mut result = Ok(());
        for (op, link) in removed.chain(added) {
            if let Err(e) = self.after_local_change(op, link).await {
                tracing::warn!("content-tag {op} not synced: {e}");
                result = Err(e);
            }
        }
        result
    }
}
