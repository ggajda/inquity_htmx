use topcoat::{
    Result,
    context::Cx,
    router::{path_param, route},
    view::{ViewExt, ViewHandle, view},
};

use super::todo_list;
use crate::features::todo::Todo;

path_param!(pub id: u64 else bad_request);

#[route(PATCH "/todos/{id}")]
pub async fn toggle(cx: &Cx) -> Result<ViewHandle> {
    Todo::toggle(cx, *id(cx)?).await?;
    Ok(view! { todo_list() }.single().await?)
}

#[route(DELETE "/todos/{id}")]
pub async fn delete(cx: &Cx) -> Result<ViewHandle> {
    Todo::remove(cx, *id(cx)?).await?;
    Ok(view! { todo_list() }.single().await?)
}
