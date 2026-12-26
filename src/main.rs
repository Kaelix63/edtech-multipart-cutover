use edtech_multipart_cutover::{object_key, CourseDelivery};
mod infrai_client;
use infrai_client::InfraiClient;

fn main() {
    let delivery = CourseDelivery {
        course_id: "rust-101".into(),
        learner_id: "learner-7".into(),
        opens_on: "2026-10-20".into(),
        due_on: "2026-11-03".into(),
    };
    let key = object_key(&delivery, "lesson-01.mp4");
    let bucket = std::env::var("INFRAI_BUCKET").unwrap_or_else(|_| "course-media".into());
    let client = InfraiClient::from_environment().unwrap_or_else(|error| panic!("{error}"));
    let mut upload_id = None;
    let result = (|| -> Result<(), edtech_multipart_cutover::ServiceError> {
        client.create_bucket(&bucket)?;
        let upload = client.create_upload(&bucket, &key, "video/mp4")?;
        let id = InfraiClient::value(&upload, "upload_id")?;
        upload_id = Some(id.clone());
        let presign = client.presign_part(&id, 1)?;
        let url = InfraiClient::value(&presign, "url")?;
        let upload_response = client.upload_part(&url, b"course media demo part")?;
        let etag = upload_response
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("etag")
                    .then(|| value.trim().to_owned())
            })
            .ok_or_else(|| {
                edtech_multipart_cutover::ServiceError::UploadRejected(
                    "part upload is missing an ETag".into(),
                )
            })?;
        let parts = format!(
            "[{{\"part_number\":1,\"etag\":{}}}]",
            serde_json::to_string(&etag).unwrap()
        );
        client.complete_upload(&id, &parts)?;
        delivery.validate()?;
        Ok(())
    })();
    if let Some(id) = upload_id {
        if result.is_err() {
            let _ = client.abort_upload(&id);
        }
    }
    let cleanup = client
        .delete_object(&bucket, &key)
        .or_else(|_| Ok(String::new()))
        .and_then(|_| client.delete_bucket(&bucket).map(|_| ()));
    let result = result.and(cleanup);
    match result {
        Ok(()) => println!("completed and cleaned multipart delivery: {key}"),
        Err(error) => panic!("{error}"),
    }
}
