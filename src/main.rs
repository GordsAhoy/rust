use hyper::{Body, Method, Request, Response, Server, StatusCode};
use hyper::service::{make_service_fn, service_fn};
use std::convert::Infallible;
use tracing::{info, error};

async fn handle(req: Request<Body>) -> Result<Response<Body>, Infallible> {
    info!(method = ?req.method(), uri = %req.uri(), "incoming request");

    match (req.method(), req.uri().path()) {
        (&Method::POST, "/message") => {
            let bytes = hyper::body::to_bytes(req.into_body()).await;
            match bytes {
                Ok(b) => {
                    if let Ok(s) = std::str::from_utf8(&b) {
                        info!(message = %s, "received message");
                    } else {
                        info!(len = b.len(), "received non-utf8 bytes");
                    }
                    Ok(Response::new(Body::from("ok")))
                }
                Err(e) => {
                    error!(%e, "failed to read body");
                    let mut resp = Response::new(Body::from("failed to read body"));
                    *resp.status_mut() = StatusCode::BAD_REQUEST;
                    Ok(resp)
                }
            }
        }
        _ => {
            let mut resp = Response::new(Body::from("not found"));
            *resp.status_mut() = StatusCode::NOT_FOUND;
            Ok(resp)
        }
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let addr = ([127,0,0,1], 5005).into();

    let make_svc = make_service_fn(|_conn| async { Ok::<_, Infallible>(service_fn(handle)) });

    let server = Server::bind(&addr).serve(make_svc);

    info!(%addr, "listening");

    if let Err(e) = server.await {
        error!(%e, "server error");
    }
}
