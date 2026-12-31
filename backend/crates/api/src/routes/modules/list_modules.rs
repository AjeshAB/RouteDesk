//! `GET /api/modules`

use axum::Json;
use domain::access::{Action, Audience, Module, ModuleGroup, catalogue::MODULES};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
};

/// One area of the product.
#[derive(Serialize, ToSchema)]
pub struct ModuleResponse {
    /// Stable identifier.
    key: &'static str,
    /// Name shown to people.
    label: &'static str,
    /// What the module covers.
    description: &'static str,
    /// Heading to list it under.
    group: ModuleGroup,
    /// What can be allowed in it. The first is always "view", which the others
    /// need.
    actions: Vec<ActionResponse>,
}

/// One thing that can be allowed.
#[derive(Serialize, ToSchema)]
pub struct ActionResponse {
    /// Permission key to store in a role.
    permission: &'static str,
    /// Short name shown to people.
    label: &'static str,
    /// What it allows.
    description: &'static str,
    /// The portals whose roles can hold it.
    audience: Audience,
}

impl From<&Action> for ActionResponse {
    fn from(action: &Action) -> Self {
        Self {
            permission: action.permission.key(),
            label: action.label,
            description: action.description,
            audience: action.audience,
        }
    }
}

impl From<&Module> for ModuleResponse {
    fn from(module: &Module) -> Self {
        Self {
            key: module.key,
            label: module.label,
            description: module.description,
            group: module.group,
            actions: module.actions.iter().map(ActionResponse::from).collect(),
        }
    }
}

/// Lists every module with the permissions a role can hold in it.
///
/// Open to everyone who is signed in: it describes the product, not its data.
#[utoipa::path(
    get,
    path = "/modules",
    tag = "roles",
    responses(
        (status = 200, body = Vec<ModuleResponse>),
        (status = "4XX", body = ErrorBody)
    ),
)]
pub async fn list_modules(_: CurrentUser) -> ApiResult<Json<Vec<ModuleResponse>>> {
    Ok(Json(MODULES.iter().map(ModuleResponse::from).collect()))
}
