use wasi::http::outgoing_handler::{self};
pub use wasi::http::types::*;

#[non_exhaustive]
pub struct Http {
    _private: (),
}

impl Http {
    pub fn new() -> Self {
        Self { _private: () }
    }

    pub fn get(url: &str) -> Result<FutureIncomingResponse, ErrorCode> {
        let fields = Fields::new();
        let request = OutgoingRequest::new(fields);
        let opts = RequestOptions::new();
        let uri = url.parse::<url::Url>().unwrap();

        let scheme = match uri.scheme() {
            "http" => Scheme::Http,
            "https" => Scheme::Https,
            v => Scheme::Other(v.to_string()),
        };
        request.set_scheme(Some(&scheme));
        request.set_authority(uri.host_str());
        request.set_path_with_query(Some(&format!(
            "{}{}",
            uri.path(),
            uri.query().unwrap_or_default()
        )));
        request.set_method(&Method::Get);
        outgoing_handler::handle(request, Some(opts))
    }
}
