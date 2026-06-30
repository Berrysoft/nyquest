use std::pin::Pin;
use std::task::{Context, Poll};

use nyquest_interface::r#async::futures_io::AsyncRead;
use nyquest_interface::r#async::{AsyncClient, AsyncResponse, Request};
use nyquest_interface::Result;
use nyquest_interface::{client::ClientOptions, r#async::AsyncBackend};

use crate::client::OkHttpClient;
use crate::response::OkHttpResponse;
use crate::OkHttpBackend;

impl AsyncBackend for OkHttpBackend {
    type AsyncClient = OkHttpClient;

    async fn create_async_client(&self, options: ClientOptions) -> Result<Self::AsyncClient> {
        OkHttpClient::new(options)
    }
}

impl AsyncClient for OkHttpClient {
    type Response = OkHttpResponse;

    async fn request(&self, req: Request) -> Result<Self::Response> {
        todo!()
    }
}

impl AsyncResponse for OkHttpResponse {
    fn status(&self) -> u16 {
        todo!()
    }

    fn content_length(&self) -> Option<u64> {
        todo!()
    }

    fn get_header(&self, header: &str) -> Result<Vec<String>> {
        todo!()
    }

    async fn text(self: Pin<&mut Self>) -> Result<String> {
        todo!()
    }

    async fn bytes(self: Pin<&mut Self>) -> Result<Vec<u8>> {
        todo!()
    }
}

impl AsyncRead for OkHttpResponse {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<std::io::Result<usize>> {
        todo!()
    }
}
