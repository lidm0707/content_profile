use content_backend::domain::{Content, generate_slug};
use content_backend::{Backend, UpsertContent, UpsertTag};
use rmcp::{
    Json, ServerHandler,
    handler::server::wrapper::Parameters,
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};

use crate::types::{
    ContentList, ContentOut, ContentSummary, CreateContentParams, CreateTagParams,
    GetContentParams, ListContentParams, SetContentTagsParams, TagList, TagOut,
    UpdateContentParams,
};

const DEFAULT_PAGE_SIZE: usize = 20;
const MAX_PAGE_SIZE: usize = 100;

const INSTRUCTIONS: &str = "Read and edit the content CMS. Bodies are markdown. \
    list_content returns summaries only; use get_content for the body. \
    New content is a draft unless status is set to published, which makes it live.";

const ERR_NOT_FOUND: &str = "content not found";
const ERR_ID_OR_SLUG: &str = "give either id or slug";
const ERR_EMPTY_TITLE: &str = "title must not be empty";
const ERR_EMPTY_NAME: &str = "name must not be empty";
const ERR_EMPTY_SLUG: &str = "slug would be empty; use letters or digits";
const ERR_NOTHING_TO_UPDATE: &str = "nothing to update; give title, body, slug or status";

#[derive(Clone)]
pub struct ContentMcp {
    backend: Backend,
}

impl ContentMcp {
    pub fn new(backend: Backend) -> Self {
        Self { backend }
    }

    async fn require_content(&self, id: i32) -> Result<Content, String> {
        self.backend
            .content
            .get(id)
            .await?
            .ok_or_else(|| ERR_NOT_FOUND.to_string())
    }

    /// Fails before any write when a tag id does not exist.
    async fn require_tags(&self, ids: &[i32]) -> Result<(), String> {
        if ids.is_empty() {
            return Ok(());
        }
        let found = self.backend.tags_by_ids(ids).await?;
        let missing: Vec<i32> = ids
            .iter()
            .copied()
            .filter(|id| !found.iter().any(|tag| tag.id == Some(*id)))
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!("unknown tag ids: {missing:?}"))
        }
    }

    async fn with_tags(&self, content: Content) -> Result<ContentOut, String> {
        let tags = match content.id {
            Some(id) => self.backend.tags_for_content(id).await?,
            None => Vec::new(),
        };
        Ok(ContentOut {
            body: content.body.clone(),
            tags: tags.into_iter().map(TagOut::from).collect(),
            summary: content.into(),
        })
    }
}

#[tool_router]
impl ContentMcp {
    #[tool(
        description = "List or search content, newest first. Returns summaries without the body.",
        annotations(read_only_hint = true)
    )]
    async fn list_content(
        &self,
        Parameters(params): Parameters<ListContentParams>,
    ) -> Result<Json<ContentList>, String> {
        let tagged = match params.tag_id {
            Some(id) => Some(self.backend.content_tags.content_ids_for_tag(id).await?),
            None => None,
        };
        let items = self.backend.content.list().await?;
        Ok(Json(select_page(items, &params, tagged.as_deref())))
    }

    #[tool(
        description = "Get one content item by id or slug, with its markdown body and tags.",
        annotations(read_only_hint = true)
    )]
    async fn get_content(
        &self,
        Parameters(params): Parameters<GetContentParams>,
    ) -> Result<Json<ContentOut>, String> {
        let content = match (params.id, params.slug) {
            (Some(id), None) => self.require_content(id).await?,
            (None, Some(slug)) => self
                .backend
                .content
                .get_by_slug(&slug)
                .await?
                .ok_or_else(|| ERR_NOT_FOUND.to_string())?,
            _ => return Err(ERR_ID_OR_SLUG.to_string()),
        };
        self.with_tags(content).await.map(Json)
    }

    #[tool(
        description = "Create a content item. It is a draft unless status is published.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn create_content(
        &self,
        Parameters(params): Parameters<CreateContentParams>,
    ) -> Result<Json<ContentOut>, String> {
        let title = non_blank(params.title, ERR_EMPTY_TITLE)?;
        let slug = resolve_slug(params.slug, &title)?;
        self.require_tags(&params.tag_ids).await?;

        let status = params.status.unwrap_or(crate::types::Status::Draft);
        let created = self
            .backend
            .content
            .create(UpsertContent {
                title,
                slug,
                body: params.body,
                status: status.as_str().to_string(),
            })
            .await?;
        if let Some(id) = created.id
            && !params.tag_ids.is_empty()
        {
            // Say that the row exists, so a retry does not create it twice.
            self.backend
                .content_tags
                .set_tags(id, params.tag_ids)
                .await
                .map_err(|e| {
                    format!("content {id} was created, but tagging failed: {e}. Retry with set_content_tags.")
                })?;
        }
        self.with_tags(created).await.map(Json)
    }

    #[tool(
        description = "Update a content item. Omitted fields keep their value; body is replaced whole.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn update_content(
        &self,
        Parameters(params): Parameters<UpdateContentParams>,
    ) -> Result<Json<ContentOut>, String> {
        let current = self.require_content(params.id).await?;
        let data = merge_update(current, &params)?;
        let updated = self.backend.content.update(params.id, data).await?;
        self.with_tags(updated).await.map(Json)
    }

    #[tool(
        description = "Replace the whole tag set of a content item.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true
        )
    )]
    async fn set_content_tags(
        &self,
        Parameters(params): Parameters<SetContentTagsParams>,
    ) -> Result<Json<ContentOut>, String> {
        let content = self.require_content(params.content_id).await?;
        self.require_tags(&params.tag_ids).await?;
        self.backend
            .content_tags
            .set_tags(params.content_id, params.tag_ids)
            .await?;
        self.with_tags(content).await.map(Json)
    }

    #[tool(description = "List all tags.", annotations(read_only_hint = true))]
    async fn list_tags(&self) -> Result<Json<TagList>, String> {
        let tags = self.backend.tag.list().await?;
        Ok(Json(TagList {
            tags: tags.into_iter().map(TagOut::from).collect(),
        }))
    }

    #[tool(
        description = "Create a tag. Returns the existing tag unchanged when the slug is taken.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true
        )
    )]
    async fn create_tag(
        &self,
        Parameters(params): Parameters<CreateTagParams>,
    ) -> Result<Json<TagOut>, String> {
        let name = non_blank(params.name, ERR_EMPTY_NAME)?;
        let slug = resolve_slug(params.slug, &name)?;
        if let Some(parent) = params.parent_id {
            self.require_tags(&[parent]).await?;
        }
        let tag = self
            .backend
            .tag
            .create(UpsertTag {
                name,
                slug,
                parent_id: params.parent_id,
            })
            .await?;
        Ok(Json(tag.into()))
    }
}

#[tool_handler]
impl ServerHandler for ContentMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}

fn non_blank(value: String, err: &str) -> Result<String, String> {
    if value.trim().is_empty() {
        Err(err.to_string())
    } else {
        Ok(value)
    }
}

/// Normalizes the given slug, or derives one from `fallback`.
fn resolve_slug(slug: Option<String>, fallback: &str) -> Result<String, String> {
    let slug = generate_slug(slug.as_deref().unwrap_or(fallback));
    non_blank(slug, ERR_EMPTY_SLUG)
}

fn merge_update(current: Content, params: &UpdateContentParams) -> Result<UpsertContent, String> {
    if params.title.is_none()
        && params.body.is_none()
        && params.slug.is_none()
        && params.status.is_none()
    {
        return Err(ERR_NOTHING_TO_UPDATE.to_string());
    }
    Ok(UpsertContent {
        title: match &params.title {
            Some(title) => non_blank(title.clone(), ERR_EMPTY_TITLE)?,
            None => current.title,
        },
        // Kept on a title change so published links do not break.
        slug: match &params.slug {
            Some(slug) => resolve_slug(Some(slug.clone()), "")?,
            None => current.slug,
        },
        body: params.body.clone().unwrap_or(current.body),
        status: params
            .status
            .map_or(current.status, |s| s.as_str().to_string()),
    })
}

fn select_page(
    items: Vec<Content>,
    params: &ListContentParams,
    tagged: Option<&[i32]>,
) -> ContentList {
    let query = params.query.as_deref().unwrap_or("").trim().to_lowercase();
    let matches: Vec<Content> = items
        .into_iter()
        .filter(|c| params.status.is_none_or(|s| c.status == s.as_str()))
        .filter(|c| tagged.is_none_or(|ids| c.id.is_some_and(|id| ids.contains(&id))))
        .filter(|c| {
            query.is_empty()
                || [&c.title, &c.slug, &c.body]
                    .iter()
                    .any(|text| text.to_lowercase().contains(&query))
        })
        .collect();

    let page = params.page.unwrap_or(1).max(1);
    let page_size = params
        .page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let total_items = matches.len();
    ContentList {
        items: matches
            .into_iter()
            .skip((page - 1).saturating_mul(page_size))
            .take(page_size)
            .map(ContentSummary::from)
            .collect(),
        page,
        total_items,
        total_pages: total_items.div_ceil(page_size),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Status;

    fn content(id: i32, title: &str, status: Status) -> Content {
        let mut c = Content::new(title.into(), String::new(), format!("body of {title}"));
        c.id = Some(id);
        c.status = status.as_str().into();
        c
    }

    fn ids(list: &ContentList) -> Vec<i32> {
        list.items.iter().filter_map(|c| c.id).collect()
    }

    fn sample() -> Vec<Content> {
        vec![
            content(1, "Rust Intro", Status::Published),
            content(2, "Dioxus", Status::Draft),
            content(3, "More rust", Status::Draft),
        ]
    }

    #[test]
    fn filters_combine() {
        let params = ListContentParams {
            query: Some("RUST".into()),
            status: Some(Status::Draft),
            ..Default::default()
        };
        assert_eq!(ids(&select_page(sample(), &params, None)), [3]);
        assert!(ids(&select_page(sample(), &params, Some(&[1, 2]))).is_empty());
    }

    #[test]
    fn pages_and_out_of_range() {
        let mut params = ListContentParams {
            page: Some(2),
            page_size: Some(2),
            ..Default::default()
        };
        let list = select_page(sample(), &params, None);
        assert_eq!((ids(&list), list.total_pages), (vec![3], 2));
        params.page = Some(usize::MAX);
        assert!(select_page(sample(), &params, None).items.is_empty());
    }

    #[test]
    fn update_keeps_omitted_fields() {
        let params = UpdateContentParams {
            id: 1,
            title: Some("New title".into()),
            body: None,
            slug: None,
            status: None,
        };
        let data = merge_update(content(1, "Old", Status::Published), &params).unwrap();
        assert_eq!(data.title, "New title");
        assert_eq!(data.slug, "old");
        assert_eq!(data.body, "body of Old");
        assert_eq!(data.status, "published");
    }

    #[test]
    fn rejects_empty_slug() {
        assert!(resolve_slug(None, "!!!").is_err());
        assert_eq!(resolve_slug(None, "Hello World").unwrap(), "hello-world");
    }
}
