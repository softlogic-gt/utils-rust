use laravel::prelude::*;
use laravel::view::View;

/// Guest landing page: the layout gets no `user` and an empty menu.
pub async fn show() -> View {
    view(
        "welcome",
        data! { laravel_version => laravel::VERSION, menu => Vec::<String>::new() },
    )
}
