use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::content::PgContentRepo;
use crate::app::dto::ContentTagDto;
use crate::port::ContentTagRepo;

const SQL_LIST_FOR_CONTENT: &str =
    "SELECT id, content_id, tag_id, created_at FROM content_tags WHERE content_id = $1 ORDER BY id";
const SQL_LIST_FOR_TAG: &str =
    "SELECT id, content_id, tag_id, created_at FROM content_tags WHERE tag_id = $1 ORDER BY id";
const SQL_INSERT: &str = "INSERT INTO content_tags (content_id, tag_id) VALUES ($1, $2) ON CONFLICT (content_id, tag_id) DO UPDATE SET content_id = EXCLUDED.content_id RETURNING id, content_id, tag_id, created_at";
const SQL_SET_TAGS_DELETE: &str = "DELETE FROM content_tags WHERE content_id = $1 AND NOT (tag_id = ANY($2)) RETURNING id, content_id, tag_id, created_at";
const SQL_SET_TAGS_INSERT: &str = "INSERT INTO content_tags (content_id, tag_id) SELECT $1, tag_id FROM UNNEST($2::int4[]) AS t(tag_id) ON CONFLICT (content_id, tag_id) DO NOTHING RETURNING id, content_id, tag_id, created_at";
const SQL_DELETE: &str = "DELETE FROM content_tags WHERE id = $1";
const SQL_GET: &str = "SELECT id, content_id, tag_id, created_at FROM content_tags WHERE id = $1";

const ERR_NOT_FOUND: &str = "not found";

#[derive(sqlx::FromRow)]
struct ContentTagRow {
    id: i32,
    content_id: i32,
    tag_id: i32,
    created_at: DateTime<Utc>,
}

impl From<ContentTagRow> for ContentTagDto {
    fn from(r: ContentTagRow) -> Self {
        Self {
            id: Some(r.id),
            content_id: r.content_id,
            tag_id: r.tag_id,
            created_at: Some(r.created_at),
        }
    }
}

/// Links actually changed by [`PgContentTagRepo::replace_tags`].
pub struct TagChanges {
    pub removed: Vec<ContentTagDto>,
    pub added: Vec<ContentTagDto>,
}

#[derive(Clone)]
pub struct PgContentTagRepo {
    pool: PgPool,
}

impl PgContentTagRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn from_env() -> Self {
        Self::new(PgContentRepo::from_env().pool)
    }

    pub async fn get(&self, id: i32) -> Result<Option<ContentTagDto>, String> {
        sqlx::query_as::<_, ContentTagRow>(SQL_GET)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| e.to_string())
            .map(|opt| opt.map(ContentTagDto::from))
    }

    /// Replaces the tag set in one transaction: all of it applies or none.
    pub async fn replace_tags(
        &self,
        content_id: i32,
        tag_ids: &[i32],
    ) -> Result<TagChanges, String> {
        let mut tx = self.pool.begin().await.map_err(|e| e.to_string())?;

        let removed: Vec<ContentTagRow> = sqlx::query_as(SQL_SET_TAGS_DELETE)
            .bind(content_id)
            .bind(tag_ids)
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        let added: Vec<ContentTagRow> = sqlx::query_as(SQL_SET_TAGS_INSERT)
            .bind(content_id)
            .bind(tag_ids)
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(TagChanges {
            removed: removed.into_iter().map(ContentTagDto::from).collect(),
            added: added.into_iter().map(ContentTagDto::from).collect(),
        })
    }
}

#[async_trait]
impl ContentTagRepo for PgContentTagRepo {
    async fn list_for_content(&self, content_id: i32) -> Result<Vec<ContentTagDto>, String> {
        let rows: Vec<ContentTagRow> = sqlx::query_as(SQL_LIST_FOR_CONTENT)
            .bind(content_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        Ok(rows.into_iter().map(ContentTagDto::from).collect())
    }

    async fn list_for_tag(&self, tag_id: i32) -> Result<Vec<ContentTagDto>, String> {
        let rows: Vec<ContentTagRow> = sqlx::query_as(SQL_LIST_FOR_TAG)
            .bind(tag_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        Ok(rows.into_iter().map(ContentTagDto::from).collect())
    }

    async fn add(&self, content_id: i32, tag_id: i32) -> Result<ContentTagDto, String> {
        sqlx::query_as::<_, ContentTagRow>(SQL_INSERT)
            .bind(content_id)
            .bind(tag_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| e.to_string())
            .map(ContentTagDto::from)
    }

    async fn remove(&self, id: i32) -> Result<(), String> {
        let result = sqlx::query(SQL_DELETE)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        if result.rows_affected() == 0 {
            return Err(ERR_NOT_FOUND.to_string());
        }
        Ok(())
    }

    async fn set_tags(&self, content_id: i32, tag_ids: Vec<i32>) -> Result<(), String> {
        self.replace_tags(content_id, &tag_ids).await.map(|_| ())
    }
}
