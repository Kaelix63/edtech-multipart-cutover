use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    InvalidDeadline,
    UploadRejected(String),
    Transport(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDeadline => write!(f, "deadline must be after the course opens"),
            Self::UploadRejected(message) => write!(f, "upload rejected: {message}"),
            Self::Transport(message) => write!(f, "transport error: {message}"),
        }
    }
}

impl std::error::Error for ServiceError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseDelivery {
    pub course_id: String,
    pub learner_id: String,
    pub opens_on: String,
    pub due_on: String,
}

impl CourseDelivery {
    pub fn validate(&self) -> Result<(), ServiceError> {
        if self.opens_on >= self.due_on {
            return Err(ServiceError::InvalidDeadline);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadReceipt {
    pub course_id: String,
    pub learner_id: String,
    pub object_key: String,
    pub parts: usize,
    pub status: &'static str,
}

pub fn object_key(delivery: &CourseDelivery, filename: &str) -> String {
    format!("courses/{}/learners/{}/{}", delivery.course_id, delivery.learner_id, filename)
}

pub async fn report_delivery(delivery: &CourseDelivery, object_key: String, parts: usize) -> Result<UploadReceipt, ServiceError> {
    delivery.validate()?;
    if parts == 0 {
        return Err(ServiceError::UploadRejected("at least one part is required".into()));
    }
    Ok(UploadReceipt { course_id: delivery.course_id.clone(), learner_id: delivery.learner_id.clone(), object_key, parts, status: "submitted" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_deadline_before_course_opens() {
        let delivery = CourseDelivery { course_id: "rust-101".into(), learner_id: "learner-7".into(), opens_on: "2026-10-20".into(), due_on: "2026-10-19".into() };
        assert_eq!(delivery.validate(), Err(ServiceError::InvalidDeadline));
    }
}
