use chrono::{DateTime, Utc};
use content_backend::TagDto;
use content_backend::domain::{Content, STATUS_DRAFT, STATUS_PUBLISHED, Tag};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Draft,
    Published,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => STATUS_DRAFT,
            Self::Published => STATUS_PUBLISHED,
        }
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct ListContentParams {
    /// Case-insensitive text to look for in the title, slug and body.
    pub query: Option<String>,
    pub status: Option<Status>,
    /// Only content carrying this tag id.
    pub tag_id: Option<i32>,
    /// 1-based page number. Default 1.
    pub page: Option<usize>,
    /// Items per page, 1 to 100. Default 20.
    pub page_size: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetContentParams {
    /// Content id. Give either this or `slug`.
    pub id: Option<i32>,
    /// Content slug. Give either this or `id`.
    pub slug: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateContentParams {
    pub title: String,
    /// Markdown body.
    pub body: String,
    /// Generated from the title when omitted.
    pub slug: Option<String>,
    /// Default draft. Published content is live on the site.
    pub status: Option<Status>,
    /// Ids of existing tags to attach.
    #[serde(default)]
    pub tag_ids: Vec<i32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpdateContentParams {
    pub id: i32,
    pub title: Option<String>,
    /// Full replacement markdown body.
    pub body: Option<String>,
    pub slug: Option<String>,
    pub status: Option<Status>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetContentTagsParams {
    pub content_id: i32,
    /// The complete new tag set; tags not listed are detached. Empty clears all.
    pub tag_ids: Vec<i32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateTagParams {
    pub name: String,
    /// Generated from the name when omitted.
    pub slug: Option<String>,
    /// Id of an existing parent tag.
    pub parent_id: Option<i32>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TagOut {
    pub id: Option<i32>,
    pub name: String,
    pub slug: String,
    pub parent_id: Option<i32>,
}

impl From<Tag> for TagOut {
    fn from(t: Tag) -> Self {
        Self {
            id: t.id,
            name: t.name,
            slug: t.slug,
            parent_id: t.parent_id,
        }
    }
}

impl From<TagDto> for TagOut {
    fn from(t: TagDto) -> Self {
        Tag::from(t).into()
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TagList {
    pub tags: Vec<TagOut>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ContentSummary {
    pub id: Option<i32>,
    pub title: String,
    pub slug: String,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<Content> for ContentSummary {
    fn from(c: Content) -> Self {
        Self {
            id: c.id,
            title: c.title,
            slug: c.slug,
            status: c.status,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ContentList {
    pub items: Vec<ContentSummary>,
    pub page: usize,
    pub total_items: usize,
    pub total_pages: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ContentOut {
    #[serde(flatten)]
    pub summary: ContentSummary,
    pub body: String,
    pub tags: Vec<TagOut>,
}
