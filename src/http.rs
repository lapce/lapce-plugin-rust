use wasi::http::outgoing_handler;
pub use wasi::http::types::*;

#[non_exhaustive]
struct Http {}

impl Http {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get(url: &str, scheme: Scheme) -> Result<FutureIncomingResponse, ErrorCode> {
        let request = OutgoingRequest::new(Fields::new());
        request.set_uri_with_scheme(url, &scheme);
        request.set_method(&Method::Get);
        outgoing_handler::handle(request, None)
    }
}
