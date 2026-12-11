use uuid::Uuid;

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
};

pub fn tenant_id(auth: &AuthUser) -> ApiResult<Uuid> {
    auth.0.company_id.ok_or(ApiError::Unauthorized)
}
