# Content Management System - Dioxus + Supabase

A modern, responsive content management system built with Rust's Dioxus framework and Supabase's powerful backend. This project demonstrates a full-stack application with real-time data management, clean architecture, and modern UI components.

## 🚀 Features

- **Content Management**: Create, read, update, and delete content items
- **Tag System**: Organize content with flexible tags and filter by tag
- **Rich User Interface**: Modern, responsive design built with Tailwind CSS
- **Real-time Data**: Seamless integration with Supabase database
- **Status Tracking**: Manage content with draft, published, and archived statuses
- **Automatic Slug Generation**: URL-friendly slugs generated from titles
- **Form Validation**: Client-side validation for all content inputs
- **Loading States**: Smooth loading indicators for async operations
- **Error Handling**: Comprehensive error handling and user feedback
- **Responsive Design**: Works seamlessly on desktop, tablet, and mobile devices
- **Modular Architecture**: Clean separation between SDK and UI layers
- **Google Drive Image Upload**: Upload images directly from the editor to your Google Drive and embed via public URL
- **Markdown Rendering**: GFM-aware markdown → HTML (tables, strikethrough, task lists) with code blocks that preserve indentation, per-image sizing via a `#img=WxH` fragment, and a self-contained styling pipeline
- **Markdown Editor Toolbar**: One-click formatting inserted at the cursor (bold, italic, heading, link, inline code, fenced code block, lists, blockquote, table) with Google Drive image upload and a live preview pane

## 🛠 Technology Stack

- **Frontend**: Dioxus 0.7 (Rust-based reactive UI framework)
- **Backend**: Supabase (PostgreSQL + REST API + Real-time)
- **SDK**: Custom Rust SDK with business logic and models
- **Styling**: Tailwind CSS v4 (Utility-first CSS framework)
- **HTTP Client**: Reqwest (Async HTTP client for Rust)
- **Serialization**: Serde (Serialization/deserialization framework)
- **Date/Time**: Chrono (Date and time library)
- **Authentication**: Supabase Auth with JWT tokens

## 📁 Project Structure

```
content_profile/
├─ content_sdk/                # SDK library (reusable business logic)
│  ├─ src/
│  │  ├─ models/              # Data models and requests
│  │  │  ├─ mod.rs           # Models module
│  │  │  ├─ content.rs       # Content model and requests
│  │  │  ├─ tag.rs           # Tag model and requests
│  │  │  ├─ content_tag.rs   # Content-tag relationship model
│  │  │  └─ auth.rs          # Authentication models
│  │  ├─ services/            # Business logic services
│  │  │  ├─ mod.rs           # Services module
│  │  │  ├─ auth.rs          # Authentication service
│  │  │  ├─ content.rs       # Content service
│  │  │  ├─ tag.rs           # Tag service
│  │  │  ├─ supabase.rs      # Supabase client
│  │  │  ├─ local_storage.rs # Local storage service
│  │  │  └─ session.rs       # Session storage service
│  │  ├─ utils/               # Utilities
│  │  │  ├─ mod.rs           # Utils module
│  │  │  ├─ config.rs        # Configuration management
│  │  │  └─ markdown.rs      # Markdown processing utilities
│  │  ├─ hooks/              # Custom React-like hooks
│  │  │  ├─ mod.rs           # Hooks module
│  │  │  ├─ use_content.rs   # Content management hook
│  │  │  └─ use_tags.rs      # Tags management hook
│  │  └─ lib.rs              # SDK library entry point
│  └─ Cargo.toml              # SDK dependencies
├─ ui_core/                # UI library (Dioxus frontend, lib-only)
│  ├─ assets/               # Static assets (images, CSS, etc.)
│  │  ├─ favicon.ico         # Application favicon
│  │  ├─ tailwind.css       # Tailwind CSS v4
│  │  └─ main.css           # Custom styles
│  ├─ src/
│  │  ├─ app.rs              # `Ui` trait + UiApp shell + root App component
│  │  ├─ routes.rs           # Route definitions
│  │  ├─ components/          # Reusable components
│  │  │  ├─ mod.rs           # Components module
│  │  │  ├─ navbar.rs        # Navigation bar
│  │  │  ├─ content_form.rs  # Content creation/editing form
│  │  │  ├─ content_list.rs  # List of content items
│  │  │  ├─ content_detail.rs # Detailed content view
│  │  │  ├─ stat_card.rs      # Statistics card component
│  │  │  └─ notification_card.rs # Notification component
│  │  ├─ pages/              # Page components
│  │  │  ├─ mod.rs           # Pages module
│  │  │  ├─ dashboard.rs      # Content management dashboard
│  │  │  ├─ content_edit.rs   # Content edit/create page
│  │  │  ├─ content_list.rs   # Content list page with tag filtering
│  │  │  ├─ login.rs          # Login page
│  │  │  ├─ tags_edit.rs     # Tag creation/editing page
│  │  │  └─ tags_list.rs     # Tags list page
│  │  ├─ contexts/            # Reactive state contexts
│  │  │  ├─ mod.rs           # Contexts module
│  │  │  ├─ user_context.rs  # User authentication context
│  │  │  ├─ content_context.rs # Content management context
│  │  │  └─ tag_context.rs  # Tag management context
│  │  └─ routes.rs           # Route definitions
│  ├─ Cargo.toml              # UI dependencies
│  ├─ build.rs                # Build script for environment variables
│  └─ Dioxus.toml            # Dioxus configuration
├─ docker/                     # Docker assets (compose, Dockerfiles, nginx config)
├─ supabase_client/            # Supabase client library
│  └─ Cargo.toml              # Supabase dependencies
├─ playwright_cli/             # Playwright smoke tests (Dockerised)
│  ├─ tests/                  # Page specs + fixtures
│  │  ├─ home.spec.ts        # Public-page smoke tests
│  │  ├─ dashboard.spec.ts   # Authenticated-page tests (session seed + Supabase mock)
│  │  └─ fixtures/           # `seedFakeSession` + `mockSupabaseRest` helpers
│  ├─ docker-compose.test.yml # Test container on `content_profile_content_net`
│  ├─ Dockerfile              # Node 20 + Playwright + Chromium
│  └─ package.json            # Yarn-managed deps
├─ ui_wasm/                    # WASM app binary implementing ui_core's Ui trait
├─ build.sh                    # Host build + Docker compose script
├─ docker/                     # Docker assets (compose, Dockerfiles, nginx config)
├─ .dockerignore               # Docker build exclusions
├─ .env.example                # Environment variables template
├─ supabase_schema.sql         # Database schema for Supabase
└─ README.md                  # This file
```

## 📋 Prerequisites

Before you begin, ensure you have the following installed:

- **Rust**: Latest stable version (1.70+)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Node.js**: For Tailwind CSS (v16+)
  ```bash
  # Download from https://nodejs.org/
  ```
- **Dioxus CLI**: For serving the application
  ```bash
  curl -sSL http://dioxus.dev/install.sh | sh
  ```
- **Supabase Account**: Free account at https://supabase.com

## 🔧 Setup and Installation

### 1. Clone the Repository

```bash
git clone <your-repo-url>
cd content_profile
```

### 2. Install Dependencies

```bash
cargo check
```

This will automatically download and compile all required dependencies.

### 3. Configure Supabase

#### Create a Supabase Project

1. Go to [https://supabase.com](https://supabase.com)
2. Create a new project
3. Wait for the project to be ready (~2 minutes)
4. Navigate to Settings → API

#### Get Your Credentials

Copy the following values from your Supabase project:
- **Project URL**: From Settings → API → Project URL
- **anon/public key**: From Settings → API → anon/public key

#### Set Up Environment Variables

Copy the example environment file and add your credentials:

```bash
cp .env.example .env
```

Edit `.env` and add your Supabase credentials:

```env
SUPABASE_URL=https://your-project.supabase.co
SUPABASE_ANON_KEY=your-anon-key-here
APP_MODE=supabase
GOOGLE_OAUTH_CLIENT_ID=your-google-oauth-client-id-here
```

⚠️ **Important**: Never commit `.env` to version control!

### 4. Configure Google Drive (Image Upload)

Image uploads in the content editor go directly to your Google Drive and return a public URL (format: `https://drive.google.com/thumbnail?id={fileId}&sz=w1000`). This is a client-side OAuth flow — no backend needed.

#### Enable the Drive API

1. Go to [Google Cloud Console](https://console.cloud.google.com/)
2. Create or select a project
3. Navigate to **APIs & Services → Library**
4. Search for **Google Drive API** → click **Enable**

#### Configure OAuth Consent Screen

1. Navigate to **APIs & Services → OAuth consent screen**
2. User type: **External** → Create
3. Fill in app name, support email, developer email
4. Add your own Google email under **Test users**
5. Save through the remaining steps (scopes can be skipped)

#### Create OAuth Client ID

1. Navigate to **APIs & Services → Credentials → Create Credentials → OAuth client ID**
2. Application type: **Web application**
3. Add **Authorized JavaScript origins**:
   - `http://localhost:8080` (dx serve dev server)
   - `http://localhost:6191` (nginx proxy)
   - Your production URL (e.g. `https://your-domain.com`)
4. Click **Create** and copy the **Client ID** (format: `xxxxx.apps.googleusercontent.com`)

#### Set Environment Variable

Add the Client ID to your `.env`:

```env
GOOGLE_OAUTH_CLIENT_ID=123456789-abcdefg.apps.googleusercontent.com
```

If empty, the image upload feature silently disables — no crash.

#### Set the Target Folder

The Drive folder is configured **per user in the app** (Settings → Google →
"Google Drive Folder ID"), not via env. Paste the folder ID from the Drive
folder URL (`https://drive.google.com/drive/folders/<ID>`). Leave it empty to
upload to My Drive root.

#### Troubleshooting

| Problem | Fix |
|---|---|
| `origin_mismatch` in popup | Add the exact origin to authorized JavaScript origins |
| `access_blocked` | Add your email to consent screen → Test users |
| `403 drive_api_used` | Enable the Drive API (step above) |

For more detail, see `.plans/10_image_upload_google_drive.md`.

### 5. Create Database Schema

Run the SQL schema in your Supabase SQL Editor:

```bash
# Copy the contents of supabase_schema.sql
# Go to your Supabase dashboard
# Navigate to SQL Editor
# Paste and execute the schema
```

Or use the Supabase CLI:

```bash
supabase db reset --db-url "postgresql://postgres:[YOUR-PASSWORD]@db.[your-project].supabase.co:5432/postgres"
```

### 6. Set Up Row Level Security (RLS)

The schema includes RLS policies to protect your data. Ensure they're enabled:

```sql
-- In Supabase SQL Editor
ALTER TABLE content ENABLE ROW LEVEL SECURITY;
```

## 🩺 Troubleshooting: "Content saved but failed to sync tags: premature end of input"

### Symptoms

- Saving content in the editor shows `Content saved but failed to sync tags: premature end of input`.
- Backend logs fill with `500 Internal Server Error` on every save:
  ```
  ERROR tower_http::trace::on_failure: response failed classification=Status code: 500
  WARN tag sync deferred: HTTP 401 from Supabase: {"code":"42501",..."message":"new row violates
  row-level security policy for table \"tags\""}
  ```

### Root cause

In `BACKEND_MODE=pg_sync` there are **two different sync paths**:

| Data | Path in pg_sync mode | When Supabase RLS blocks it |
|------|----------------------|------------------------------|
| `contents` / `tags` | Write to local pg, then push to Supabase via a **deferred queue** (`sync_queue`) | Save still succeeds; push is retried on flush |
| `content_tags` | **No local table** — written **directly** to Supabase (`Backend.content_tags` is a `SupabaseContentTagRepo`) | Endpoint returns **500 immediately** |

The backend authenticates to Supabase with the **anon key**, which is the unauthenticated
`anon` role. If RLS is enabled on `tags` / `content_tags` without policies for `anon`, every
write fails with Postgres error `42501` (row-level security violation). The UI surfaces this
as a vague `premature end of input` because the WASM client fails to parse the error response.

The tag-sync flow also needs **SELECT** (`get_by_slug` before upsert) and **DELETE**
(`update_content_tags` replaces links), so insert-only policies are not enough.

### Fix

Run in the Supabase SQL Editor:

```sql
-- tags: sync flow reads the existing row before upserting
create policy "anon select tags"
on tags for select to anon using (true);

create policy "allow anon insert tags"
on tags for insert to anon with check (true);

-- content_tags: written directly from the backend (select + insert + delete)
create policy "anon select content_tags"
on content_tags for select to anon using (true);

create policy "anon insert content_tags"
on content_tags for insert to anon with check (true);

create policy "anon delete content_tags"
on content_tags for delete to anon using (true);
```

After applying the policies, save again — deferred rows still sitting in the local
`sync_queue` are pushed to Supabase on the next flush.

### Security note

These policies let **anyone holding your anon key** write to `tags` / `content_tags`.
That is acceptable for local development or a personal tool. For production, the backend
should use the **service_role** key (bypasses RLS) for server-side sync instead, so these
policies can stay closed.

> Full policy checklist for all synced tables (`content`, `tags`, `content_tags`):
> see [`docs/supabase-policies.md`](docs/supabase-policies.md).

## 🐳 Docker Compose (Quick Start)

Run the entire stack with a single command: nginx serves the `ui_wasm` UI and proxies API calls to the `content_backend` axum server + Postgres.

### Prerequisites

- Docker & Docker Compose
- Rust + Dioxus CLI (for host build step)
- `.env` configured (`DATABASE_URL`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`, …)

### Build & Run

```bash
make rebuild
```

Open **http://localhost:6191** in your browser.

### Architecture

```
Browser → nginx (:6191)
              ├── /api/*            → content_backend (axum)
              └── /*                → ui_wasm (nginx + WASM)
```

### What `make rebuild` Does

| Step | Command | Purpose |
|------|---------|----------|
| 1 | `npx @tailwindcss/cli` | Build tailwind CSS |
| 2 | `dx build --release --platform web --package ui_wasm` | Build WASM app |
| 3 | `docker compose build` | Package artifacts into images |
| 4 | `docker compose up -d` | Start the stack |

### Stop

```bash
make down
```

---

## 🤖 MCP Server

`crates/content_mcp` is a Rust ([`rmcp`](https://crates.io/crates/rmcp)) MCP server over stdio. It lets an AI client read and edit content through the same services as `content_backend`.

| Tool | Purpose |
|------|---------|
| `list_content` | List or search by text, status or tag (summaries only) |
| `get_content` | One item by id or slug, with body and tags |
| `create_content` | Create an item (draft by default) |
| `update_content` | Change only the given fields |
| `set_content_tags` | Replace an item's tag set |
| `list_tags` / `create_tag` | Read and add tags |

There is no delete tool.

The binary ships in the backend image. With the stack running (`make rebuild`), Claude Code picks it up from `.mcp.json` when started in the repo root. To run it outside Docker, set `DATABASE_URL` and `BACKEND_MODE`, then use `cargo run -p content_mcp`.

The server has no login of its own: anyone who can start it can edit content. In `pg_sync` mode, published edits are pushed to Supabase as they are from the UI.

---

## 🚀 Running the Application

### Development Mode

Start the development server:

```bash
dx serve --package ui_wasm
```

This will:
- Compile your Rust code
- Start the Tailwind CSS compiler
- Launch a local web server (typically on http://localhost:8080)
- Enable hot reload for rapid development

### Build for Production

To build for web deployment:

```bash
dx build --release --platform web --package ui_wasm
```

Note: `ui_core` is a library-only crate (no binary). The deployable web app is `ui_wasm`, which implements `ui_core`'s `Ui` trait.

## 📊 Database Schema

The application uses three tables to manage content, tags, and their relationships:

### Content Table

```sql
CREATE TABLE content (
    id INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    title TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    body TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
```

#### Fields Description

- **id**: Auto-incrementing primary key
- **title**: Content title (required)
- **slug**: URL-friendly identifier (required, unique)
- **body**: Content body text (required)
- **status**: Content status ('draft', 'published', 'archived')
- **created_at**: Timestamp of content creation
- **updated_at**: Timestamp of last update

#### Status Values

- `draft`: Content is in draft mode (not publicly visible)
- `published`: Content is published and publicly visible
- `archived`: Content is archived (hidden from public view)

### Tags Table

```sql
CREATE TABLE tags (
    id INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    parent_id INTEGER REFERENCES tags(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    synced_at TIMESTAMPTZ DEFAULT NOW()
);
```

#### Fields Description

- **id**: Auto-incrementing primary key
- **name**: Tag display name (required)
- **slug**: URL-friendly tag identifier (required, unique)
- **parent_id**: Optional parent tag ID for hierarchical tags
- **created_at**: Timestamp of tag creation
- **updated_at**: Timestamp of last update
- **synced_at**: Timestamp of last sync with remote

### Content Tags Junction Table

```sql
CREATE TABLE content_tags (
    id INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    content_id INTEGER NOT NULL REFERENCES content(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    UNIQUE(content_id, tag_id),
    created_at TIMESTAMPTZ DEFAULT NOW()
);
```

#### Fields Description

- **id**: Auto-incrementing primary key
- **content_id**: Foreign key to content table (required, cascades on delete)
- **tag_id**: Foreign key to tags table (required, cascades on delete)
- **UNIQUE**: Ensures same tag can't be assigned to same content multiple times
- **created_at**: Timestamp of relationship creation

## 🔷 Data Models (Rust Structs)

### Content Models

#### Content Struct

Represents a CMS content item with all database fields.

```rust
pub struct Content {
    pub id: Option<i32>,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub synced_at: Option<DateTime<Utc>>,
}
```

#### ContentRequest Struct

Request structure for creating/updating content via API.

```rust
pub struct ContentRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub status: String,
}
```

### Tag Models

#### Tag Struct

Represents a hierarchical tag with optional parent.

```rust
pub struct Tag {
    pub id: Option<i32>,
    pub name: String,
    pub slug: String,
    pub parent_id: Option<i32>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub synced_at: Option<DateTime<Utc>>,
}
```

#### TagRequest Struct

Request structure for creating/updating tags via API.

```rust
pub struct TagRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    pub name: String,
    pub slug: String,
    pub parent_id: Option<i32>,
}
```

### Content Tag Models

#### ContentTag Struct

Represents the many-to-many relationship between content and tags.

```rust
pub struct ContentTag {
    pub id: Option<i32>,
    pub content_id: i32,
    pub tag_id: i32,
    pub created_at: Option<DateTime<Utc>>,
}
```

#### ContentTagRequest Struct

Request structure for creating content-tag relationships via API.

```rust
pub struct ContentTagRequest {
    pub content_id: i32,
    pub tag_id: i32,
}
```

### Authentication Models

#### User Struct

User information from Supabase Auth.

```rust
pub struct User {
    pub id: String,
    pub email: String,
    pub email_confirmed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub last_sign_in_at: Option<String>,
}
```

#### Session Struct

Session information including tokens and user data.

```rust
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub token_type: String,
    pub user: User,
}
```

#### LoginRequest Struct

Login request payload for authentication.

```rust
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}
```

#### AuthResponse Struct

Supabase Auth API response for login/signup operations.

```rust
pub struct AuthResponse {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
    pub token_type: Option<String>,
    pub user: User,
}
```

#### AuthError Struct

Error response from Supabase Auth operations.

```rust
pub struct AuthError {
    pub error: String,
    pub error_description: String,
}
```

## 🎯 Usage Guide

### 1. Home Page

The landing page provides an overview of the CMS and navigation to the dashboard.

### 2. Dashboard

The main content management interface displays:
- **Statistics**: Total content, published items, drafts, local only, and synced items
- **Tags**: Display all available tags as clickable badges
- **Content List**: Grid view of all content items with status indicators
- **Actions**: Create new content, refresh list, sync with server, edit existing content

#### Using Tags

- Click on any tag in the dashboard to filter content by that tag
- The content list page will display only content tagged with the selected tag
- Click "Dashboard" button to return to full content list
- Navigate to Tags List to create or manage tags

### 3. Creating Content

1. Navigate to Dashboard
2. Click "Create Content" button
3. Fill in the form:
   - **Title**: Content title (slug is auto-generated)
   - **Slug**: URL-friendly identifier (can be manually edited)
   - **Status**: Choose between Draft or Published
   - **Body**: Content text
   - **Tags**: Add tags to organize your content
4. Click "Create Content"

#### Using the Markdown Editor

The **Body** field is a markdown editor with a toolbar above it. Buttons insert formatting at the cursor (or append when no cursor is recorded):

| Button | Inserts | Notes |
| --- | --- | --- |
| `B` | `**bold text**` | |
| `I` | `*italic text*` | |
| `H2` | `## Heading` | |
| 🔗 | `[Link text](https://)` | |
| 🖼️ | `![alt](drive-url)` | Uploads the picked image to Google Drive (see [Configure Google Drive](#4-configure-google-drive-image-upload)) |
| `Img↔` | — | Opens the image-size editor for the image under the caret (see [Image sizing](#image-sizing)) |
| `</>` | `` `code` `` | Inline code |
| `Code` | Fenced block | Pads the fence onto its own line(s) and lands the caret **inside** the block with the placeholder selected — type or paste to replace it |
| `•` / `1.` | List items | Bullet / numbered |
| `Quote` | `> Quote text` | Blockquote |
| `Table` | GFM table | 3×3 starter with header row |

Switch the editor to **Preview** to see the rendered HTML (uses the same pipeline as the detail page).

##### Code block tips

- Click `Code` anywhere — the opening and closing ` ``` ` fences are placed on their own lines so the block always parses, even if your cursor was mid-line.
- The `code` placeholder is pre-selected; start typing to replace it, or paste a snippet to drop it straight between the fences.
- Indentation and blank lines inside the block are preserved verbatim in the rendered output.

##### Image sizing

Set a display size on any image by appending a `#img=...` fragment to its URL. The renderer strips the fragment (so the image still loads from the clean URL) and emits explicit `width`/`height` inline styles.

| Markdown | Result |
| --- | --- |
| `![logo](photo.png#img=200x100)` | `<img src="photo.png" ... style="width:200px;height:100px">` |
| `![logo](photo.png#img=200)` | width `200px`, height follows aspect ratio |
| `![logo](photo.png#img=x100)` | height `100px`, width follows aspect ratio |

Notes:
- The marker is `#img=` (not a query param) so it never reaches the image host.
- A plain `![logo](photo.png)` renders responsively (`max-width: 100%`, height auto) — no size fragment needed.
- You don't have to hand-edit URLs: click `Img↔` with the caret on an image to set width/height via a dialog (or pick **Reset to auto** to remove the size). The fragment is rewritten for you; **Preview** reflects the new size immediately.

### 4. Editing Content

1. Navigate to Dashboard
2. Click "Edit" on any content card
3. Modify the content as needed
4. Click "Update Content"

### 5. Managing Tags

1. Navigate to Dashboard
2. Click on a tag to view content filtered by that tag
3. Navigate to Tags List from the navigation
4. Create new tags or edit existing tags
5. Add or remove tags from content items

### 6. Deleting Content

Currently, deletion is handled through the Supabase dashboard. Future versions will include in-app deletion.

## 🔌 API Reference

### Content Operations

All operations use the Supabase REST API with the following base URL:
```
https://your-project.supabase.co/rest/v1
```

#### Get All Content

```http
GET /content?order=created_at.desc
```

#### Get Content by ID

```http
GET /content?id=1
```

#### Get Content by Slug

```http
GET /content?slug=my-content-slug
```

#### Get Content by IDs

Batch fetch content items using the IN filter for efficient querying:

```http
GET /content?id=in.(1,2,3)
```

Use this when you need to fetch multiple content items by their IDs in a single request, which prevents N+1 query problems.

#### Get Content by Tags

Fetch all content items that have specific tags:

```http
# Step 1: Get content-tag junction records for a tag
GET /content_tags?tag_id=eq.5

# Step 2: Extract content_ids from response
# Example response: [{"id": 1, "content_id": 10, "tag_id": 5}, ...]
content_ids = [10, 20, 30]

# Step 3: Batch fetch content items
GET /content?id=in.(10,20,30)
```

This approach efficiently fetches all content for a specific tag using batch operations instead of N+1 queries.

#### Create Content

```http
POST /content
Content-Type: application/json

{
  "title": "My Content",
  "slug": "my-content",
  "body": "Content body text",
  "status": "draft"
}
```

#### Update Content

```http
PATCH /content?id=1
Content-Type: application/json

{
  "title": "Updated Title",
  "status": "published"
}
```

#### Delete Content

```http
DELETE /content?id=1
```

## 🧪 Testing

### Unit / Integration Tests (Rust)

```bash
cargo test
```

### Check Code Quality

```bash
cargo clippy
cargo fmt --check
```

### Playwright Smoke Tests (`playwright_cli/`)

Dockerised Playwright (Chromium) tests that verify the Dioxus WASM app renders correctly, including authenticated pages. The test container joins the app's Docker network and reaches nginx at `http://nginx:80` (host port 6191).

#### Prerequisites

The app must be running first:

```bash
# from the project root
make up
make ps   # nginx + ui_wasm + backend + db must be Up
```

#### Run the tests

```bash
make test
```

Rebuild the image after editing tests or fixtures:

```bash
make test  # (or rebuild the test image: docker compose -f docker/ui_have_backend/docker-compose.test.yml build)
```

Point at a different URL (e.g. when running the app on localhost):

```bash
APP_URL=http://localhost:6191 make test
```

#### Testing authenticated pages

Protected routes (`/dashboard`, `/content/edit/:id`, `/tags`, `/tags/edit/:id`) require a session. The client-side check is only `now < session.expires_at` (`ui_core/src/app.rs`), with no JWT signature validation, so tests bypass login by seeding `localStorage`.

Two reusable fixtures live under `playwright_cli/tests/fixtures/`:

- **`auth.ts` — `seedFakeSession(page, opts?)`**: injects a fake, non-expiring session into `localStorage["cms_auth_session"]` via `page.addInitScript`, so it's in place before the app boots on every navigation. Suitable for UI rendering / navigation / form-display tests.
- **`supabaseMock.ts` — `mockSupabaseRest(page, handler?)`**: intercepts `**/rest/v1/**` requests (including the app's cross-origin calls to Supabase Cloud) and returns canned rows for `content`, `tags`, and `content_tags`. Automatically sets `content-range` for paginated calls and `Access-Control-Expose-Headers: content-range` so the WASM `fetch` caller can read the header.

Example:

```ts
import { test, expect } from "@playwright/test";
import { seedFakeSession } from "./fixtures/auth";
import { mockSupabaseRest, DEFAULT_MOCK_CONTENT } from "./fixtures/supabaseMock";

test("dashboard shows mocked content", async ({ page }) => {
  await seedFakeSession(page);
  await mockSupabaseRest(page);
  await page.goto("/dashboard");
  await expect(page.getByText(DEFAULT_MOCK_CONTENT[0].title)).toBeVisible({ timeout: 15_000 });
});
```

Run locally without Docker (the app must still be running):

```bash
cd playwright_cli
yarn install
yarn playwright install chromium
APP_URL=http://localhost:6191 yarn test
```

After a run, HTML report and failure artefacts are written to:

- `playwright_cli/playwright-report/`
- `playwright_cli/test-results/` — screenshots / videos on failure

## 🐛 Troubleshooting

### Common Issues

#### "Environment variable not set"

Ensure your `.env` file is properly configured with valid Supabase credentials.

#### "Failed to fetch content"

- Check your Supabase project status
- Verify the API key is correct
- Ensure Row Level Security allows public access (or adjust policies)
- Check the Supabase logs for errors

#### "Tailwind styles not loading"

- Ensure `tailwind.css` exists in the `assets` directory
- Restart the development server
- Check the browser console for CSS-related errors

#### "Build errors"

- Ensure you're using Rust 1.70 or later
- Run `cargo clean` then try building again
- Update dependencies with `cargo update`

### Debug Mode

Enable debug logging by setting the `RUST_LOG` environment variable:

```bash
RUST_LOG=debug dx serve
```

## 🔐 Security Considerations

1. **API Keys**: Never commit your Supabase API keys to version control
2. **Row Level Security**: Enable and configure RLS policies in Supabase
3. **Input Validation**: All user inputs are validated on the client side
4. **HTTPS**: Always use HTTPS in production
5. **Error Messages**: Don't expose sensitive information in error messages

## 🚦 Development Guidelines

### Code Style

- Use meaningful variable and function names
- Keep functions small and focused
- Document public APIs with comments
- Follow Rust naming conventions
- Use `cargo fmt` for consistent formatting
- Run `cargo clippy` to catch common issues

### Component Guidelines

- Components should be reusable and self-contained
- Use props for data passing
- Use signals for local state management
- Keep components focused on a single responsibility

### Adding New Features

1. Update the model in `src/models/`
2. Add service methods in `src/services/supabase.rs`
3. Create components in `src/components/`
4. Add routes in `src/routes.rs`
5. Create pages in `src/pages/`
6. Update the navigation in `src/components/navbar.rs`

## 🎨 Customization

### Styling

- Modify `assets/main.css` for custom styles
- Edit `assets/tailwind.css` for Tailwind configuration
- Customize colors, fonts, and spacing in components
- **Markdown content**: edit `ui_wasm/assets/markdown.css` to restyle rendered markdown (headings, lists, tables, blockquotes, code blocks, etc.). All selectors are scoped under `.md-render`. To use the styles, wrap rendered HTML in a container with `content_sdk::utils::MARKDOWN_CONTAINER_CLASS` (see `AGENTS.md` → "Markdown Rendering").

### Database

- Modify `supabase_schema.sql` to add new tables or columns
- Update `src/models/` to reflect database changes
- Add corresponding service methods

### Routes

- Add new routes in `src/routes.rs`
- Create corresponding page components
- Update navigation as needed

## 📚 Additional Resources

- [Dioxus Documentation](https://dioxuslabs.com/learn/0.7/)
- [Supabase Documentation](https://supabase.com/docs)
- [Tailwind CSS Documentation](https://tailwindcss.com/docs)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Serde Documentation](https://serde.rs/)

## 🤝 Contributing

Contributions are welcome! Please follow these guidelines:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests if applicable
5. Ensure code passes `cargo clippy` and `cargo fmt`
6. Commit your changes (`git commit -m 'Add amazing feature'`)
7. Push to the branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

## 📄 License

This project is open source and available under the MIT License.

## 🙏 Acknowledgments

- Dioxus team for the amazing framework
- Supabase for the excellent backend services
- Tailwind CSS for the utility-first CSS framework
- The Rust community for valuable tools and libraries

## 📞 Support

For issues, questions, or contributions:

- Open an issue on GitHub
- Join the Dioxus Discord community
- Check the Supabase documentation

## 🗺 Roadmap

### Recently Completed ✅

- [x] User authentication and authorization
- [x] Content categories/tags
- [x] Tag-based content filtering
- [x] Dashboard with statistics
- [x] Sync functionality (local/offline mode)
- [x] Content CRUD operations
- [x] Tag CRUD operations
- [x] Reactive state management with contexts
- [x] Pagination for content lists
- [x] Image upload to Google Drive
- [x] Markdown rendering with indentation-preserving code blocks
- [x] Markdown editor toolbar with cursor-aware insertion (code block lands the caret inside the fence)
- [x] Per-image sizing in rendered markdown (`#img=WxH` URL fragment)

### Planned Features

- [ ] Rich text editor integration
- [ ] Search functionality
- [ ] Content versioning
- [ ] Dark mode support
- [ ] Multi-language support
- [ ] Content scheduling
- [ ] SEO optimization features
- [ ] Offline mode support
- [ ] Data synchronization with remote server

### Performance Improvements

- [ ] Implement caching strategy
- [ ] Optimize database queries
- [ ] Implement lazy loading for images
- [ ] Optimize WASM bundle size

### Developer Experience

- [ ] Add comprehensive unit tests
- [ ] Add integration tests
- [ ] Set up CI/CD pipeline
- [ ] Add API documentation
- [ ] Create example templates
- [ ] Add storybook for components
- [ ] Improve error messages

---

**Built with ❤️ using Rust, Dioxus, and Supabase**