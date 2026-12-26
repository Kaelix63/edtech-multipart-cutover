# Multipart course media with a learner deadline

Large lesson videos move in parts while the service keeps the course, learner, and due date together. The executable prints the delivery key and the cutover sequence; the library owns the deadline decision and typed failures.

The Infrai client uses one `INFRAI_API_KEY` for the storage calls and sends the explicit method, Bearer header, JSON envelope check, and an idempotency key on every write. It uses plain REST through `curl`, so there is no SDK to install.

## Run the local decision

```bash
cargo test
cargo run
```

The focused test passes a delivery opening on `2026-10-20` with a due date of `2026-10-19`; the expected result is `ServiceError::InvalidDeadline`. The executable prints a valid `courses/rust-101/learners/learner-7/lesson-01.mp4` key.

## Send one upload

Set the key, then adapt the values in `src/main.rs` for a real course:

```bash
export INFRAI_API_KEY=your-key
cargo run
```

Create the bucket before object work. `InfraiClient::create_bucket` calls `POST /v1/storage/bucket/create` with `{ "name": "course-media" }`. Then call `create_upload` with `key` and `content_type`, call `presign_part` for each numbered part, upload bytes to each returned URL, and call `complete_upload` with the returned part records. A put presign URL receives a `PUT` request.

The client checks the `{ok, data, error, metadata}` envelope before treating a response as successful. The service keeps ordinary API rejections as `ServiceError::UploadRejected`, so an educator-facing handler can return a client error instead of hiding the decision.

## Migration cutover

1. Create `course-media` and confirm the service account can write it.
2. Start new lesson deliveries with multipart create, numbered part presigns, and complete.
3. Record the receipt only after completion, alongside the learner deadline.
4. Compare educator reports for one cohort, then switch the course delivery setting.

Rollback is a short path: stop creating new multipart uploads, finish or abort in-flight uploads, and point new deliveries back to the incumbent multipart flow. Existing receipts remain course records.

## Files

`src/lib.rs` contains the domain decision and its test. `src/infrai_client.rs` is the small REST boundary. `src/main.rs` is the runnable cutover sketch.

## Going to production: Edtech Multipart Cutover

The code stays simple on purpose — here's what to set up before going live: The details below apply to Edtech Multipart Cutover.

**Account & key**

**Edtech Multipart Cutover:** Grab a key at the [Infrai console](https://infrai.cc) — one key and one bill across AI, email, storage and the rest, all plain REST. Billing & account docs: https://docs.infrai.cc.

**Edtech Multipart Cutover: Storage**
- **Edtech Multipart Cutover:** Create the bucket with the right ACL/region up front (`POST /v1/storage/bucket/create`); set CORS for browser uploads (`POST /v1/storage/bucket/set_cors`).
- **Edtech Multipart Cutover:** Presigned URLs expire — set the shortest workable lifetime. Persistent objects bill by GB·month; set a TTL/lifecycle so unused blobs are reclaimed.
