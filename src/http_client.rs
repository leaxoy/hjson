use std::{io, sync::Arc, time::Duration};

use futures::{AsyncReadExt as _, future::BoxFuture};
use gpui_kit::http_client::{
    AsyncBody, HttpClient, Inner, RedirectPolicy, Request, RequestTimeout, Response, Url, http,
};
use ureq::{
    RequestExt as _,
    tls::{RootCerts, TlsConfig},
};

/// HTTP/1.1 transport using GPUI's existing blocking pool, not a Tokio runtime.
pub struct UreqClient {
    agent: ureq::Agent,
    user_agent: http::HeaderValue,
    proxy: Option<Url>,
}

impl UreqClient {
    pub fn user_agent(agent: &str) -> anyhow::Result<Self> {
        let user_agent = http::HeaderValue::from_str(agent)?;
        // Ring avoids AWS-LC's C build. Classical TLS is sufficient for this
        // document-fetching client; ring's provider is deprecated for lacking PQ.
        #[allow(deprecated)]
        let crypto = rustls::crypto::ring::default_provider();
        let config = ureq::Agent::config_builder()
            .user_agent(agent)
            // Let callers inspect non-success statuses, just like GPUI expects.
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(30)))
            .tls_config(
                TlsConfig::builder()
                    .root_certs(RootCerts::PlatformVerifier)
                    .unversioned_rustls_crypto_provider(Arc::new(crypto))
                    .build(),
            )
            .build();
        let proxy = config
            .proxy()
            .and_then(|proxy| proxy.uri().to_string().parse().ok());
        Ok(Self {
            agent: config.new_agent(),
            user_agent,
            proxy,
        })
    }
}

impl HttpClient for UreqClient {
    fn user_agent(&self) -> Option<&http::HeaderValue> {
        Some(&self.user_agent)
    }

    fn proxy(&self) -> Option<&Url> {
        self.proxy.as_ref()
    }

    fn send(
        &self,
        req: Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let agent = self.agent.clone();
        Box::pin(async move {
            blocking::unblock(move || {
                let (mut parts, body) = req.into_parts();
                let redirects = match parts.extensions.remove::<RedirectPolicy>() {
                    None | Some(RedirectPolicy::NoFollow) => 0,
                    Some(RedirectPolicy::FollowLimit(limit)) => limit,
                    // Bound redirect loops even for callers requesting FollowAll.
                    Some(RedirectPolicy::FollowAll) => 20,
                };
                let timeout = parts
                    .extensions
                    .remove::<RequestTimeout>()
                    .map_or(Duration::from_secs(30), |timeout| timeout.0);
                // Preserve absent bodies and cursor offsets; do not buffer uploads.
                let response = match body.0 {
                    Inner::Empty => send_request(&agent, parts, (), redirects, timeout),
                    Inner::Bytes(cursor) => {
                        let offset = (cursor.position() as usize).min(cursor.get_ref().len());
                        send_request(
                            &agent,
                            parts,
                            &cursor.get_ref()[offset..],
                            redirects,
                            timeout,
                        )
                    }
                    Inner::AsyncReader(reader) => {
                        let mut reader = RequestReader(AsyncBody(Inner::AsyncReader(reader)));
                        send_request(
                            &agent,
                            parts,
                            ureq::SendBody::from_reader(&mut reader),
                            redirects,
                            timeout,
                        )
                    }
                }?;
                // The response keeps its deadline while being read. Unblock
                // streams it off-thread with backpressure instead of buffering it.
                Ok(response
                    .map(|body| AsyncBody::from_reader(blocking::Unblock::new(body.into_reader()))))
            })
            .await
        })
    }
}

fn send_request(
    agent: &ureq::Agent,
    parts: http::request::Parts,
    body: impl ureq::AsSendBody,
    redirects: u32,
    timeout: Duration,
) -> Result<Response<ureq::Body>, ureq::Error> {
    Request::from_parts(parts, body)
        .with_agent(agent)
        .configure()
        .max_redirects(redirects)
        .timeout_global(Some(timeout))
        .run()
}

struct RequestReader(AsyncBody);

impl io::Read for RequestReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        futures::executor::block_on(self.0.read(buf))
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;

    use gpui_kit::http_client::HttpRequestExt as _;

    use super::*;

    fn accept(listener: &TcpListener) -> TcpStream {
        listener.set_nonblocking(true).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            match listener.accept() {
                Ok((stream, _)) => return stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    assert!(std::time::Instant::now() < deadline, "no request received");
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("accept failed: {error}"),
            }
        }
    }

    fn client() -> UreqClient {
        let mut client = UreqClient::user_agent("HJson").unwrap();
        // Loopback tests must not depend on the developer's proxy environment.
        client.agent = ureq::Agent::config_builder()
            .user_agent("HJson")
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(5)))
            .proxy(None)
            .build()
            .new_agent();
        client.proxy = None;
        client
    }

    fn read_request(stream: &TcpStream) -> Vec<String> {
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader = BufReader::new(stream);
        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            assert_ne!(reader.read_line(&mut line).unwrap(), 0);
            if line == "\r\n" {
                return lines;
            }
            lines.push(line.trim_end().to_string());
        }
    }

    #[test]
    fn follows_redirects_only_when_requested_and_reads_response_body() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for path in ["/redirect", "/redirect", "/data"] {
                let mut stream = accept(&listener);
                let request = read_request(&stream);
                assert_eq!(request[0], format!("GET {path} HTTP/1.1"));
                assert!(
                    request
                        .iter()
                        .any(|line| line.eq_ignore_ascii_case("user-agent: HJson"))
                );
                let response = if path == "/redirect" {
                    "HTTP/1.1 302 Found\r\nLocation: /data\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                } else {
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}"
                };
                stream.write_all(response.as_bytes()).unwrap();
            }
        });

        futures::executor::block_on(async {
            let client = client();
            let url = format!("http://{address}/redirect");
            let response = client.get(&url, ().into(), false).await.unwrap();
            assert_eq!(response.status(), http::StatusCode::FOUND);

            let mut response = client.get(&url, ().into(), true).await.unwrap();
            assert_eq!(response.status(), http::StatusCode::OK);
            assert_eq!(
                response.headers()[http::header::CONTENT_TYPE],
                "application/json"
            );
            let mut body = String::new();
            response.body_mut().read_to_string(&mut body).await.unwrap();
            assert_eq!(body, r#"{"ok":true}"#);
        });
        server.join().unwrap();
    }

    #[test]
    fn preserves_error_status_and_body() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let mut stream = accept(&listener);
            read_request(&stream);
            stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 7\r\nConnection: close\r\n\r\nmissing").unwrap();
        });
        futures::executor::block_on(async {
            let mut response = client()
                .get(&format!("http://{address}/missing"), ().into(), true)
                .await
                .unwrap();
            assert_eq!(response.status(), http::StatusCode::NOT_FOUND);
            let mut body = String::new();
            response.body_mut().read_to_string(&mut body).await.unwrap();
            assert_eq!(body, "missing");
        });
        server.join().unwrap();
    }

    #[test]
    fn enforces_redirect_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let mut stream = accept(&listener);
                read_request(&stream);
                stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            }
        });
        futures::executor::block_on(async {
            let request = Request::builder()
                .uri(format!("http://{address}/loop"))
                .follow_redirects(RedirectPolicy::FollowLimit(1))
                .body(AsyncBody::empty())
                .unwrap();
            let error = client()
                .send(request)
                .await
                .err()
                .expect("redirect loop should fail");
            assert!(
                matches!(
                    error.downcast_ref::<ureq::Error>(),
                    Some(ureq::Error::TooManyRedirects)
                ),
                "{error:#}"
            );
        });
        server.join().unwrap();
    }

    #[test]
    fn request_timeout_includes_response_body() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let mut stream = accept(&listener);
            read_request(&stream);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{")
                .unwrap();
            std::thread::sleep(Duration::from_millis(500));
        });
        futures::executor::block_on(async {
            let request = Request::builder()
                .uri(format!("http://{address}/slow-body"))
                .timeout(Duration::from_millis(200))
                .body(AsyncBody::empty())
                .unwrap();
            let mut response = client().send(request).await.unwrap();
            assert_eq!(response.status(), http::StatusCode::OK);
            let mut body = String::new();
            let error = response
                .body_mut()
                .read_to_string(&mut body)
                .await
                .unwrap_err();
            assert!(error.to_string().contains("timeout"), "{error:#}");
        });
        server.join().unwrap();
    }

    #[test]
    fn sends_streamed_body_and_preserves_explicit_headers() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let mut stream = accept(&listener);
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&stream);
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            assert!(headers.starts_with("POST /data HTTP/1.1\r\n"));
            assert!(
                headers
                    .to_ascii_lowercase()
                    .contains("user-agent: Custom\r\n".to_ascii_lowercase().as_str())
            );
            assert!(
                headers
                    .to_ascii_lowercase()
                    .contains("content-type: application/json\r\n")
            );
            let mut body = [0; 11];
            io::Read::read_exact(&mut reader, &mut body).unwrap();
            assert_eq!(&body, b"{\"ok\":true}");
            drop(reader);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
        });
        futures::executor::block_on(async {
            let body = AsyncBody::from_reader(futures::io::Cursor::new(b"{\"ok\":true}".to_vec()));
            let request = Request::builder()
                .method(http::Method::POST)
                .uri(format!("http://{address}/data"))
                .header(http::header::USER_AGENT, "Custom")
                .header(http::header::CONTENT_TYPE, "application/json")
                .header(http::header::CONTENT_LENGTH, "11")
                .body(body)
                .unwrap();
            assert_eq!(
                client().send(request).await.unwrap().status(),
                http::StatusCode::OK
            );
        });
        server.join().unwrap();
    }

    #[test]
    fn rejects_invalid_user_agent() {
        assert!(UreqClient::user_agent("bad\r\nheader").is_err());
    }

    #[test]
    fn applies_request_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let stream = accept(&listener);
            read_request(&stream);
            std::thread::sleep(Duration::from_millis(500));
        });

        futures::executor::block_on(async {
            let client = client();
            let request = Request::builder()
                .uri(format!("http://{address}/slow"))
                .timeout(Duration::from_millis(100))
                .body(AsyncBody::empty())
                .unwrap();
            let error = client
                .send(request)
                .await
                .err()
                .expect("request should time out");
            assert!(
                error.chain().any(|cause| cause
                    .downcast_ref::<ureq::Error>()
                    .is_some_and(|error| matches!(error, ureq::Error::Timeout(_)),)),
                "{error:#}"
            );
        });
        server.join().unwrap();
    }
}
