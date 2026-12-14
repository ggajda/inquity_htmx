pub mod id;

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    router::{content::Form, href, page, route},
    view::{View, ViewExt, ViewHandle, attributes, component, view},
};

use crate::components::button::{ButtonSize, ButtonVariant, button};
use crate::components::input::input;
use crate::features::todo::Todo;

#[page("/todos")]
pub async fn page(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <main class="mx-auto max-w-2xl px-4 py-16">
            <h1 class="text-3xl font-semibold tracking-tight">"Todos"</h1>
            // htmx posts the form and swaps the returned list into #todos.
            <form
                class="mt-4 flex gap-2"
                hx-post=(href!(create))
                hx-target="#todos"
                hx-swap="outerHTML"
                hx-on:htmx:after-request="if (event.detail.successful) this.reset()"
            >
                input(
                    attrs: attributes! {
                        type="text"
                        name="title"
                        placeholder="+48 000 000 000"
                        data-mask="+{48} 000 000 000"
                        data-send-unmasked="true"
                        required=""
                    }
                )
                button(attrs: attributes! { type="submit" }, "Add")
            </form>
            todo_list()
        </main>
    })
}

/// The todo list. Each route returns it so htmx can replace the list on the page.
#[component]
pub async fn todo_list(cx: &Cx) -> Result<impl View> {
    let todos = Todo::list(cx).await?;

    Ok(view! {
        <div id="todos">
            if todos.is_empty() {
                <p class="mt-4">"Nothing to do."</p>
            } else {
                <ul class="mt-4 space-y-2">
                    for todo in todos {
                        <li class="flex items-center gap-2">
                            button(
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    hx-patch=(href!(id::toggle, id::id: todo.id))
                                    hx-target="#todos"
                                    hx-swap="outerHTML"
                                },
                                if todo.done {
                                    "Undo"
                                } else {
                                    "Done"
                                }
                            )
                            if todo.done {
                                <s>(&todo.title)</s>
                            } else {
                                <span>(&todo.title)</span>
                            }
                            button(
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    hx-delete=(href!(id::delete, id::id: todo.id))
                                    hx-target="#todos"
                                    hx-swap="outerHTML"
                                },
                                "Delete"
                            )
                        </li>
                    }
                </ul>
            }
        </div>
    })
}

/// The fields of the form that adds a todo.
#[derive(Deserialize)]
pub struct NewTodo {
    title: String,
}

#[route(POST "/todos")]
pub async fn create(cx: &Cx, Form(new_todo): Form<NewTodo>) -> Result<ViewHandle> {
    let title = new_todo.title.trim();
    if !title.is_empty() {
        Todo::add(cx, title).await?;
    }
    Ok(view! { todo_list() }.single().await?)
}
