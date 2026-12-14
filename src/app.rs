mod todos;

use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    font::{Font, fontsource::fontsource_font},
    icon::{icon, iconify::iconify_icon},
    router::{Router, RouterBuilder, RouterBuilderDiscoverExt, Slot, href, layout, page},
    tailwind,
    view::{View, attributes, view},
};

use crate::components::{
    button::{ButtonSize, ButtonVariant, button_variants},
    card::{card, card_content, card_description, card_header, card_title},
};

/// The Geist font family, loaded from Fontsource.
const GEIST: Font = fontsource_font!(GEIST, weight: [400, 700], style: Normal);

/// Builds the application's router.
pub fn router() -> RouterBuilder {
    // Every page and layout in the application, at the paths in their attributes.
    Router::builder()
        .discover()
        .assets(AssetBundle::load().unwrap())
}

#[layout("/")]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"inquiry_htmx"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::font::link(font: GEIST)
                <script
                    src="https://cdn.jsdelivr.net/npm/htmx.org@2.0.10/dist/htmx.min.js"
                ></script>
                <script src="https://unpkg.com/imask"></script>
                <script src=(asset!("assets/js/helper.js"))></script>
                topcoat::dev::script()
            </head>
            <body>(slot)</body>
        </html>
    })
}

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <main class="mx-auto max-w-2xl px-4 py-16">
            card(
                card_header(
                    card_title(
                        icon(
                            data: iconify_icon!("lucide:sparkles"),
                            attrs: attributes! { class="inline-block" }
                        )
                        " "
                        "inquiry_htmx"
                    )
                    card_description(
                        "Edit "
                        <code>"src/app.rs"</code>
                        " and save to see your changes."
                    )
                )
                card_content(
                    // A link styled like a button, with the button component's classes.
                    <a
                        class=(button_variants(ButtonVariant::Primary, ButtonSize::Md))
                        href=(href!(todos::page))
                    >
                        "Todo example"
                    </a>
                )
            )
        </main>
    })
}
