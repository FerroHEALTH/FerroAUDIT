// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The class of each failed delivery attempt, as the forwarder reports it to
//! the caller's store. No specification governs the report: our own design.

use std::sync::Arc;
use std::time::Duration;

use ihe_atna::atna::forwarder::{Failure, Forwarder};

use super::outbox::Table;
use crate::timing;

/// The longest wait between two attempts: long enough that a test sees the
/// first attempt's report alone.
const BETWEEN: Duration = Duration::from_secs(30);

/// What the forwarder over `table` reports of its first failed attempt.
async fn first_failure(table: &Arc<Table>, forwarder: Arc<Forwarder<Arc<Table>>>) -> Failure {
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let deadline = timing::deadline(Duration::from_secs(5));
    while table.failures().is_empty() && std::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    forwarder.stop();
    tokio::time::timeout(timing::SLACK, running)
        .await
        .expect("the forwarder stops")
        .expect("it ends cleanly");
    let failures = table.failures();
    assert_eq!(failures.len(), 1, "one attempt, one report: {failures:?}");
    assert!(table.removed().is_empty(), "nothing was delivered");
    assert_eq!(
        forwarder.status().depth.messages,
        1,
        "the message stays stored"
    );
    failures[0]
}

#[cfg(feature = "atna")]
mod syslog {
    use ihe_atna::atna::repository::{Repository, Timeouts};
    use tokio::io::AsyncReadExt as _;
    use tokio::net::TcpListener;
    use url::Url;

    use super::*;
    use crate::atna::closing::acceptor;
    use crate::atna::repository::{client, pki};

    const TIMEOUTS: Timeouts = Timeouts {
        connect: Duration::from_secs(5),
        send: Duration::from_secs(5),
    };

    /// The first failure of delivering `frame` to `repository`.
    async fn failure_of(repository: Repository, frame: &[u8]) -> Failure {
        let table = Table::holding(&[frame]);
        let forwarder = Forwarder::syslog_from(Arc::clone(&table), repository, BETWEEN);
        first_failure(&table, forwarder).await
    }

    async fn listener() -> (TcpListener, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a listener");
        let port = listener.local_addr().expect("an address").port();
        (listener, port)
    }

    /// The TLS repository at `port` that trusts a CA of its own making.
    fn tls(port: u16, trusted: &crate::atna::repository::Pki, timeouts: Timeouts) -> Repository {
        Repository::tls(
            &Url::parse(&format!("tls://localhost:{port}")).expect("address"),
            client(trusted),
            timeouts,
        )
        .expect("repository")
    }

    fn plain(port: u16) -> Repository {
        Repository::unencrypted_for_development(
            &Url::parse(&format!("tcp://127.0.0.1:{port}")).expect("address"),
            TIMEOUTS,
        )
        .expect("repository")
    }

    #[tokio::test]
    async fn a_host_that_is_down_is_a_failed_connection() {
        let (listener, port) = listener().await;
        drop(listener);
        let trusted = pki();
        assert_eq!(
            failure_of(tls(port, &trusted, TIMEOUTS), b"5 frame").await,
            Failure::Connect
        );
    }

    /// The same address, up and with a certificate the caller does not
    /// trust, is another class than a host that is down.
    #[tokio::test]
    async fn a_certificate_that_is_not_trusted_is_a_failed_handshake() {
        let (listener, port) = listener().await;
        let presented = pki();
        let acceptor = acceptor(&presented);
        let serving = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                assert!(
                    acceptor.accept(stream).await.is_err(),
                    "the sender refuses the certificate"
                );
            }
        });
        let trusted = pki();
        assert_eq!(
            failure_of(tls(port, &trusted, TIMEOUTS), b"5 frame").await,
            Failure::Handshake
        );
        serving.abort();
    }

    #[tokio::test]
    async fn a_repository_that_never_answers_the_handshake_is_a_timeout() {
        let (listener, port) = listener().await;
        let silent = tokio::spawn(async move {
            let mut held = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                held.push(stream);
            }
        });
        let trusted = pki();
        let timeouts = Timeouts {
            send: Duration::from_millis(200),
            ..TIMEOUTS
        };
        assert_eq!(
            failure_of(tls(port, &trusted, timeouts), b"5 frame").await,
            Failure::Timeout
        );
        silent.abort();
    }

    /// The frame is larger than the sockets hold, so its write is still going
    /// on when the repository resets the connection.
    #[tokio::test]
    async fn a_connection_reset_while_a_frame_is_written_is_a_failed_write() {
        let (listener, port) = listener().await;
        let resetting = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut first = [0_u8; 1];
                stream
                    .read_exact(&mut first)
                    .await
                    .expect("the frame starts");
            }
        });
        let frame = vec![b'x'; 32 << 20];
        assert_eq!(failure_of(plain(port), &frame).await, Failure::Write);
        resetting.abort();
    }
}

#[cfg(feature = "feed")]
mod feed {
    use http::{HeaderMap, StatusCode};
    use ihe_atna::atna::feed::{FeedAnswer, FeedClient, FeedRepository, FeedSendError};
    use url::Url;

    use super::*;

    /// What the client's every request comes to.
    #[derive(Debug, Clone, Copy)]
    enum Outcome {
        Answered(StatusCode),
        NotSent,
        NoCredential,
    }

    struct Client(Outcome);

    #[async_trait::async_trait]
    impl FeedClient for Client {
        fn authorizes(&self) -> bool {
            true
        }

        async fn post(
            &self,
            _url: &Url,
            _content_type: &'static str,
            _body: &[u8],
        ) -> Result<FeedAnswer, FeedSendError> {
            match self.0 {
                Outcome::Answered(status) => {
                    Ok(FeedAnswer::new(status, &HeaderMap::new(), Vec::new()))
                }
                Outcome::NotSent => Err(FeedSendError::Transport("not sent".into())),
                Outcome::NoCredential => Err(FeedSendError::Credentials("no token".into())),
            }
        }
    }

    #[tokio::test]
    async fn each_failed_send_is_reported_as_its_class() {
        for (outcome, expected) in [
            (Outcome::NotSent, Failure::Transport),
            (Outcome::NoCredential, Failure::Credentials),
            (
                Outcome::Answered(StatusCode::UNAUTHORIZED),
                Failure::Credentials,
            ),
            (
                Outcome::Answered(StatusCode::SERVICE_UNAVAILABLE),
                Failure::Status(503),
            ),
        ] {
            let feed = FeedRepository::new(
                &Url::parse("https://arr.example/fhir").expect("a URL"),
                Arc::new(Client(outcome)),
                BETWEEN,
            )
            .expect("a repository");
            let table = Table::holding(&[br#"{"resourceType":"AuditEvent"}"#]);
            let forwarder = Forwarder::fhir_feed_from(Arc::clone(&table), feed);
            assert_eq!(
                first_failure(&table, forwarder).await,
                expected,
                "{outcome:?}"
            );
        }
    }
}
