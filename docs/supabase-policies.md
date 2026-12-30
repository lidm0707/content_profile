# Supabase RLS Policies — Required Setup

The backend (`BACKEND_MODE=pg_sync` or `supabase`) talks to Supabase with the
**anon key**, which authenticates as the unauthenticated `anon` role. If Row
Level Security (RLS) is enabled on a table without policies for `anon`, every
write fails with Postgres error `42501` ("new row violates row-level security
policy") — or, worse, succeeds silently but returns no rows when
`Prefer: return=representation` is used and the new row is not readable by
`anon` (surfaced as `no row returned` in the backend logs).

Run **all** of the statements below in the Supabase SQL Editor
(Dashboard → SQL Editor) once per project.

## 1. `content` table

```sql
create policy "anon select content"
on content for select to anon using (true);

create policy "anon insert content"
on content for insert to anon with check (true);

create policy "anon update content"
on content for update to anon using (true) with check (true);
```

## 2. `tags` table

The tag sync flow needs all three: it reads the existing row by slug before
upserting (`select`), inserts new tags (`insert`), and updates matched rows
(`update`). **Update is easy to miss** — without it, PostgREST returns an
empty array instead of an error, and the sync logs `no row returned`.

```sql
create policy "anon select tags"
on tags for select to anon using (true);

create policy "allow anon insert tags"
on tags for insert to anon with check (true);

create policy "anon update tags"
on tags for update to anon using (true) with check (true);
```

## 3. `content_tags` table

Content-tag links are written by the tag-replacement flow
(`update_content_tags`), which does select + insert + delete:

```sql
create policy "anon select content_tags"
on content_tags for select to anon using (true);

create policy "anon insert content_tags"
on content_tags for insert to anon with check (true);

create policy "anon delete content_tags"
on content_tags for delete to anon using (true);
```

## Checklist

- [ ] `content`: select, insert, update for `anon`
- [ ] `tags`: select, insert, **update** for `anon`
- [ ] `content_tags`: select, insert, delete for `anon`

## Verify

Check what actually exists (policy names can be misleading — inspect the
expressions):

```sql
select tablename, policyname, cmd, roles, qual, with_check
from pg_policies
where tablename in ('content', 'tags', 'content_tags');
```

Test what `anon` really sees (this is exactly what PostgREST does with the
anon key):

```sql
begin;
set local role anon;
select id, slug from tags where slug = 'your-tag-slug';
commit;
```

## Security note

These policies let **anyone holding your anon key** read and write these
tables. That is acceptable for local development and personal tools. For
production, the backend should use the **service_role** key (which bypasses
RLS) for server-side sync, so these permissive anon policies can be removed.

## Related

- `sync_queue` deferred rows: after fixing policies, queued writes are pushed
  on the next `POST /api/sync/flush` call (or the next save in the editor).
- See `README.md` → Troubleshooting for the symptom → cause mapping.

## Why Publish can feel slow

Publishing is **synchronous for the remote push**. When you press Publish
(`status != draft`), the save path in
`crates/content_backend/src/infra/supabase/sync/content.rs`
(`after_local_save`) does all of this inside the HTTP request:

1. Write the row to local pg.
2. `SupabaseContentRepo::get_by_slug` — check if the slug exists remotely.
3. `create` or `update` on Supabase (PostgREST, `return=representation`).
4. `mark_synced` on local pg.

Steps 2–4 are up to three sequential round-trips to Supabase from the
backend, and the UI additionally does a separate content-tags sync call
afterwards (`update_content_tags` → one `PUT /api/content/{id}/tags`, saved in
a single local pg transaction). In `pg_sync` mode the backend then pushes each
changed link to Supabase, several round-trips per link.

So a Publish is only as fast as the Supabase round-trips allow. Things that
make it slower or appear to fail:

- **RLS policies missing/mismatched** — a blocked write becomes a 401/42501,
  the push is deferred to `sync_queue`, and the change only lands after a
  later flush. See the checklist above.
- **Stale queue** — rows already sitting in `sync_queue` are *not* drained by
  a Publish; only `POST /api/sync/flush` drains them. A publish can succeed
  while old queue rows still look "unsynced".
- **Drafts are local-only by design** — a draft never pushes (unless the slug
  already exists remotely); only published content pushes immediately.
- **content_tags sync deferral** — a content-tag link whose content/tag slug
  is not yet on the remote (e.g. local draft) stays queued until the content
  is published and a flush runs.

Debugging aid: the local queue is inspectable at any time:

```sql
SELECT id, entity, op, slug, created_at FROM sync_queue ORDER BY id;
```
