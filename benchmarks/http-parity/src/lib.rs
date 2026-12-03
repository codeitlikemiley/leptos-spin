mod routes;

use leptos::prelude::provide_context;
use leptos_wasi::{executor::init_wasip3_spawner, prelude::Handler};
use routes::{App, Json, Plain, User, shell, user_route};
use spin_sdk::{
    http::{IntoResponse, Request},
    http_service,
};

#[http_service]
async fn handle_request(mut request: Request) -> anyhow::Result<impl IntoResponse> {
    init_wasip3_spawner().map_err(|error| anyhow::anyhow!("{error:?}"))?;
    let render_root = request.uri().path() == "/";
    let user = user_route(&mut request);
    let handler = Handler::build(request)
        .await?
        .with_server_fn::<Plain>()
        .with_server_fn::<Json>()
        .with_server_fn::<User>();
    let handler = if render_root {
        handler.generate_routes(App)
    } else {
        handler
    };
    let response = handler
        .handle_with_context(shell, move || {
            if let Some(user) = user.clone() {
                provide_context(user);
            }
        })
        .await?;

    wasip3::http_compat::http_from_wasi_response(response)
        .map_err(|error| anyhow::anyhow!("{error:?}"))
}
